"""Bounded, feedback-driven DEX generation, differential checks and reduction."""

from collections import Counter, defaultdict
from dataclasses import dataclass
import json
from random import Random
import subprocess

import dex_evaluation as evaluation
from dex_programs import MAX_EDITS, MAX_SEED, Recipe
from evidence import file_digest, write_json

FORMAT = "diana.dex-recipes.v1"
MAX_ARCHIVE = 512


def load_recipes(path):
    with path.open("rb") as stream:
        data = stream.read((1 << 20) + 1)
    if len(data) > 1 << 20:
        raise ValueError("DEX archive exceeds 1 MiB")
    try:
        archive = json.loads(data)
    except RecursionError as error:
        raise ValueError("excessively nested DEX archive") from error
    if (not isinstance(archive, dict) or archive.get("format") != FORMAT
            or not isinstance(archive.get("recipes"), list) or not 1 <= len(archive["recipes"]) <= MAX_ARCHIVE):
        raise ValueError("expected a nonempty, bounded DEX recipe archive")
    return [Recipe.unpack(row) for row in archive["recipes"]]


def difference(expected, actual):
    """Locate the first event discrepancy, including a different terminal outcome."""
    for index, (left, right) in enumerate(zip(expected.split(","), actual.split(","))):
        if left == right:
            continue
        if "=" in left and "=" in right:
            kind = "argument" if left.partition("=")[0] == right.partition("=")[0] else "call-order"
        elif "=" in left or "=" in right:
            kind = "call-count"
        else:
            kind = "exception" if "fault" in (left, right) else "return"
        return {"kind": kind, "index": index, "expected": expected, "observed": actual}
    raise ValueError("missing or invalid divergence")


def check(subject, observed, error):
    if error is not None:
        return {"status": "UNCHECKED", "reason": error, "failed": 0}, set()
    if observed is None or len(observed) != len(subject.cases):
        raise ValueError(f"incomplete observations for {subject.member}")
    failures = {i for i, (a, b) in enumerate(zip(subject.expected, observed)) if a != b}
    if not failures:
        return {"status": "PASS", "failed": 0}, failures
    first = min(failures)
    inputs = subject.cases[first]
    mismatch = difference(subject.expected[first], observed[first])
    _, trace = evaluation.replay(subject.program, inputs)
    return {"status": "FAIL", "failed": len(failures), "first": {
        "inputs": inputs, **mismatch, "dex_trace": trace,
    }}, failures


@dataclass
class Trial:
    recipe: Recipe
    origin: str
    parent: str | None = None
    witness: tuple | None = None


def prioritize(records):
    """Interleave failure families and then favor programs exercising new paths."""
    groups = defaultdict(list)
    for record in records:
        result = record["baseline"]
        groups[result["status"], result.get("first", {}).get("kind"), record["family"]].append(record)
    rank = {"FAIL": 0, "UNCHECKED": 1, "PASS": 2}
    ranked = []
    for (state, _, _), group in groups.items():
        group.sort(key=lambda row: (-row["novel"], -row["paths"], row["id"]))
        ranked.extend(((rank[state], index, -row["novel"], row["id"]), row)
                      for index, row in enumerate(group))
    return [row for _, row in sorted(ranked, key=lambda entry: entry[0])]


class Search:
    def __init__(self, seed, population, profile="core"):
        self.stress = profile == "stress"
        self.next_seed = seed
        self.population = population
        self.rng = Random(seed)
        self.seen = set()
        self.paths = set()

    def reserve(self, recipe):
        source = recipe.build().text()
        if source in self.seen:
            return False
        self.seen.add(source)
        return True

    def generation(self, parents):
        # Control-only selection keeps every proposed binary on the same exam.
        trials = []
        if parents:
            selected = prioritize(parents)[:max(2, self.population // 4)]
            for attempt in range(self.population * 8):
                if len(trials) >= self.population * 3 // 4:
                    break
                parent = selected[attempt % len(selected)]
                recipe = Recipe.unpack(parent["recipe"])
                if len(recipe.edits) >= MAX_EDITS:
                    continue
                mutant = recipe.mutate(self.rng)
                try:
                    if self.reserve(mutant):
                        trials.append(Trial(mutant, "mutation", parent["id"]))
                except ValueError:  # A replacement can exceed the program size bound.
                    continue
        while len(trials) < self.population:
            recipe = Recipe(self.next_seed, stress=self.stress)
            self.next_seed = (self.next_seed + 1) & MAX_SEED
            if self.reserve(recipe):
                trials.append(Trial(recipe, "fresh"))
        return trials

    def reductions(self, parents):
        trials = []
        for parent in parents:
            first = parent.get("target", parent["baseline"]["first"])
            recipe = Recipe.unpack(parent["recipe"])
            count = 0
            for smaller in sorted(recipe.reductions(), key=lambda r: len(r.build().text())):
                text = smaller.build().text()
                if tuple(first["inputs"]) not in evaluation.scenarios(text) or not self.reserve(smaller):
                    continue
                trials.append(Trial(smaller, "reduction", parent["id"], (tuple(first["inputs"]), first["kind"])))
                count += 1
                if count >= self.population // len(parents):
                    break
        return trials

    def novelty(self, subject):
        fresh = subject.paths - self.paths
        self.paths.update(fresh)
        return len(fresh)


def batch(args, search, directory, trials):
    support = args.output / "support"
    population = {f"case{i}": trial for i, trial in enumerate(trials)}
    sources = {name: trial.recipe.build().text() for name, trial in population.items()}
    apk, subjects = evaluation.prepare(directory, support, args.d8, sources, args.timeout)
    digest = file_digest(apk)
    records = {}
    for name, trial in population.items():
        subject = subjects[name]
        records[name] = {
            "id": f"{directory.name}/{name}", "origin": trial.origin, "parent": trial.parent,
            "recipe": trial.recipe.pack(), "family": trial.recipe.family,
            "at": subject.at, "member": subject.member, "scenarios": len(subject.cases),
            "paths": len(subject.paths), "novel": search.novelty(subject), "characters": len(sources[name]),
        }
    baseline_failures = {}
    publications = {}
    for arm, binary in (("baseline", args.binary), ("candidate", args.candidate)):
        if binary is None:
            continue
        observed, errors, issues = evaluation.evaluate(binary, apk, subjects, directory / arm, support, args.timeout)
        if file_digest(apk) != digest:
            raise ValueError("generated APK changed during evaluation")
        publications[arm] = issues
        for name, row in records.items():
            subject = subjects[name]
            result, failures = check(subject, observed.get(name), errors.get(name))
            row[arm] = result
            if arm == "baseline":
                baseline_failures[name] = failures
                if witness := population[name].witness:
                    inputs, kind = witness
                    index = subject.cases.index(inputs)
                    row["target"] = {"inputs": inputs, "kind": kind}
                    row["reproduced"] = index in failures and difference(
                        subject.expected[index], observed[name][index])["kind"] == kind
            elif result["status"] == "UNCHECKED":
                row["lost"] = 0 if row["baseline"]["status"] == "UNCHECKED" else row["scenarios"]
            elif row["baseline"]["status"] != "UNCHECKED":
                row["regressions"] = len(failures - baseline_failures[name])
                row["fixed"] = len(baseline_failures[name] - failures)
    return {"directory": directory.name, "apk_sha256": digest, "issues": publications, "methods": list(records.values())}


def totals(batches, arm):
    counts = Counter()
    for batch_result in batches:
        counts["issues"] += len(batch_result["issues"][arm])
        for row in batch_result["methods"]:
            result = row[arm]
            counts["methods"] += 1
            counts[result["status"]] += 1
            counts["scenarios"] += row["scenarios"]
            counts["failed"] += result["failed"]
            if result["status"] == "UNCHECKED":
                counts["unchecked"] += row["scenarios"]
            if arm == "candidate":
                for key in ("regressions", "fixed", "lost"):
                    counts[key] += row.get(key, 0)
    return dict(counts)


def status(counts):
    if not counts.get("methods") or counts.get("unchecked") or counts.get("issues"):
        return 2
    return int(bool(counts.get("failed")))


def archives(records):
    """Keep every failure and unchecked program, including their original parents."""
    ordered = prioritize(records)
    failed = [row for row in ordered if any(row[key]["status"] != "PASS"
              for key in ("baseline", "candidate") if key in row)]
    # Start replay with regressions, followed by successful reductions. This
    # order has no influence on generation or the paired scenario verdict.
    failed.sort(key=lambda row: (not (row.get("regressions") or row.get("lost")),
                                  not row.get("reproduced"), row["characters"] if row.get("reproduced") else 0))
    chosen = failed or ordered[:8]
    for index in range(0, len(chosen), MAX_ARCHIVE):
        name = f"cases-{index // MAX_ARCHIVE + 1}.json" if index else "cases.json"
        yield name, {"format": FORMAT, "recipes": [row["recipe"] for row in chosen[index:index + MAX_ARCHIVE]]}


def run(args):
    if not 0 <= args.seed <= MAX_SEED or not 1 <= args.population <= 128 or not 0 <= args.rounds <= 64:
        raise ValueError("expected a nonnegative 63-bit seed, 1..128 methods, and 0..64 rounds")
    if args.fresh_only and (args.parents or args.shrink):
        raise ValueError("--fresh-only excludes parent replay and reduction")
    if not args.rounds and not args.parents:
        raise ValueError("zero search rounds require --parents to replay")
    if not 0 <= args.shrink <= 8:
        raise ValueError("expected 0..8 reduction rounds")
    replay = [Trial(item, "replay") for item in load_recipes(args.parents)] if args.parents else []
    search = Search(args.seed, args.population, args.profile)
    args.output.mkdir(parents=True, exist_ok=False)
    report_path = args.output / "report.json"
    batches = []
    arms = {"baseline": args.binary}
    if args.candidate:
        arms["candidate"] = args.candidate
    report = {"format": "diana.dex-evolution.v1", "seed": args.seed, "rounds": args.rounds,
              "population": args.population, "profile": args.profile, "fresh_only": args.fresh_only,
              "shrink": args.shrink, "batches": batches, "status": "INCOMPLETE"}
    records = []

    def perform(name, trials):
        result = batch(args, search, args.output / name, trials)
        batches.append(result)
        records.extend(result["methods"])
        report["totals"] = {key: totals(batches, key) for key in arms}
        write_json(report_path, report)
        print(name, json.dumps(report["totals"], sort_keys=True), flush=True)
        return result["methods"]

    try:
        report["executables"] = {key: file_digest(path) for key, path in arms.items()}
        report["java"] = evaluation.command(["java", "-version"], args.output, args.timeout).stderr.decode().strip()
        report["d8"] = evaluation.command([args.d8, "--version"], args.output, args.timeout).stdout.decode().strip()
        support = args.output / "support"
        evaluation.compile_java(evaluation.DRIVER, support, support, args.timeout)
        for start in range(0, len(replay), args.population):
            chunk = replay[start:start + args.population]
            for trial in chunk:
                search.reserve(trial.recipe)
            perform(f"replay-{start}", chunk)
        parents = records.copy()
        for index in range(args.rounds):
            parents = perform(f"round-{index}", search.generation([] if args.fresh_only else parents))
        failures = [item for item in records if item["baseline"]["status"] == "FAIL"]
        parents = prioritize(failures)[:min(4, args.population)]
        for step in range(args.shrink):
            if not parents or not (trials := search.reductions(parents)):
                break
            results = perform(f"shrink-{step}", trials)
            reduced = {}
            for row in sorted(results, key=lambda item: item["characters"]):
                if row["reproduced"]:
                    reduced.setdefault(row["parent"], row)
            parents = list(reduced.values())
        if any(file_digest(path) != report["executables"][key] for key, path in arms.items()):
            raise ValueError("Diana executable changed during the experiment")
        report["archives"] = {}
        for name, archive in archives(records):
            write_json(args.output / name, archive)
            report["archives"][name] = len(archive["recipes"])
        exit_code = status(report["totals"]["candidate" if args.candidate else "baseline"])
        report["status"] = ("PASS", "FAIL", "UNCHECKED")[exit_code]
    except (OSError, ValueError, subprocess.SubprocessError) as error:
        report.update(status="SETUP_ERROR", detail=str(error))
        raise
    finally:
        write_json(report_path, report)
    print(report["status"], report_path)
    return exit_code
