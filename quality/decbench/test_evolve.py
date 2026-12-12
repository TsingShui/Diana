"""Independent controls for the synthetic APK experiment. No SDK required."""

import json
import os
import subprocess
from pathlib import Path
from random import Random
from tempfile import TemporaryDirectory
from types import SimpleNamespace
import unittest
from unittest.mock import patch

from corpus_oracles import Unavailable, View
import dex_evaluation as evaluation
from dex_programs import FAMILIES, MAX_EDITS, MAX_SEED, STRESS_FAMILIES, Recipe
import evolve


def record(seed, state="PASS", *, novel=0, kind="return"):
    recipe = Recipe(seed)
    result = {"status": state, "failed": int(state == "FAIL")}
    if state == "FAIL":
        result["first"] = {"kind": kind, "inputs": (4, 3, 0)}
    return {"recipe": recipe.pack(), "id": f"r/{seed}", "family": recipe.family,
            "paths": 3, "novel": novel, "baseline": result}


class Programs(unittest.TestCase):
    def test_seed_round_trip_and_strict_reductions(self):
        self.assertEqual([Recipe(i).family for i in range(8)], list(FAMILIES))
        for seed in range(8):
            recipe = Recipe(seed).mutate(Random(40))
            with self.subTest(seed=seed):
                body = recipe.build().text()
                self.assertEqual(Recipe.unpack(json.loads(json.dumps(recipe.pack()))).build().text(), body)
                self.assertIn("return ", body)
                self.assertNotIn("z = z", body.split(";")[0])
                reductions = list(recipe.reductions())
                self.assertTrue(reductions)
                for reduced in reductions:
                    self.assertLess(len(reduced.build().text()), len(body))
                    self.assertEqual(Recipe.unpack(reduced.pack()), reduced)

    def test_stress_profile_keeps_its_grammar_on_reduction_mutation_and_replay(self):
        fresh = evolve.Search(0, 8, "stress").generation([])
        self.assertEqual([trial.recipe.family for trial in fresh], list(STRESS_FAMILIES))
        self.assertIn("continue;", fresh[1].recipe.build().text())
        self.assertIn("finally", fresh[7].recipe.build().text())
        for trial in fresh:
            parent = trial.recipe
            for child in [parent, parent.mutate(Random(53)), next(parent.reductions())]:
                restored = Recipe.unpack(json.loads(json.dumps(child.pack())))
                self.assertTrue(restored.stress)
                self.assertEqual(restored.build().text(), child.build().text())
                self.assertEqual(restored.family, parent.family)

    def test_all_challenges_survive_archive_rotation_and_regressions_lead(self):
        examples = [record(i, "FAIL") for i in range(evolve.MAX_ARCHIVE + 2)]
        examples[-1].update(candidate={"status": "FAIL"}, regressions=1)
        examples[-2].update(reproduced=True, characters=36)
        examples.append(record(9328, "UNCHECKED"))
        parts = list(evolve.archives(examples))
        self.assertEqual([name for name, _ in parts], ["cases.json", "cases-2.json"])
        with TemporaryDirectory() as tmp:
            restored = []
            for name, data in parts:
                path = Path(tmp) / name
                path.write_text(json.dumps(data))
                restored.extend(item.seed for item in evolve.load_recipes(path))
        self.assertEqual(restored[:2], [evolve.MAX_ARCHIVE + 1, evolve.MAX_ARCHIVE])
        self.assertEqual(sorted(restored), [*range(evolve.MAX_ARCHIVE + 2), 9328])

    def test_archive_accepts_only_bounded_integer_recipes(self):
        with TemporaryDirectory() as tmp:
            path = Path(tmp) / "cases.json"
            original = Recipe(18).mutate(Random(91))
            archive = {"format": evolve.FORMAT, "recipes": [original.pack()]}
            path.write_text(json.dumps(archive))
            self.assertEqual(evolve.load_recipes(path), [original])
            for recipes in ([], [[True, []]], [[1, [], True]], [[1, [], -1]], [[1, [], "stress"]], [["x", []]], [[1, "text"]], [[-1, []]], [[MAX_SEED + 1, []]],
                            [[2, [[0, 5]]]], [[1, [[1, "return 5;"]]]], [[0, [[999, 0]]]],
                            [[2, [[1, -99]]]], [[1, [[1, 1]] * (MAX_EDITS + 1)]],
                            [[3, []]] * (evolve.MAX_ARCHIVE + 1)):
                with self.subTest(recipes=str(recipes)[:80]):
                    path.write_text(json.dumps({**archive, "recipes": recipes}))
                    with self.assertRaises(ValueError):
                        evolve.load_recipes(path)
            path.write_bytes(b" " * ((1 << 20) + 1))
            with self.assertRaisesRegex(ValueError, "1 MiB"):
                evolve.load_recipes(path)

    def test_replay_reserves_source_and_keeps_independent_fresh_methods(self):
        def select(candidate):
            search = evolve.Search(80, 12)
            self.assertTrue(search.reserve(Recipe(80)))
            parents = [{**record(80, "FAIL"), "candidate": {"status": candidate}}, record(81, "UNCHECKED")]
            return search.generation(parents)

        first = select("PASS")
        self.assertEqual(select("FAIL"), first)
        self.assertEqual(len(first), 12)
        self.assertEqual(first[0].parent, "r/80")
        self.assertEqual(sum(trial.origin == "fresh" for trial in first), 3)
        sources = {trial.recipe.build().text() for trial in first}
        self.assertEqual(len(sources), 12)
        self.assertNotIn(Recipe(80).build().text(), sources)

    def test_priority_interleaves_families_and_failure_signatures(self):
        ordered = evolve.prioritize([
            record(2, novel=90), record(3, "FAIL", novel=3), record(11, "FAIL", novel=6),
            record(19, "FAIL", kind="exception"), record(4, "FAIL", novel=2), record(8, "UNCHECKED"),
        ])
        self.assertEqual([item["recipe"][0] for item in ordered], [11, 4, 19, 3, 8, 2])

    def test_reducer_preserves_original_target_across_rounds(self):
        parent = record(18, "FAIL")
        parent["target"] = {"inputs": (-1, 1, 8), "kind": "call-order"}
        children = evolve.Search(130, 12).reductions([parent])
        self.assertTrue(children)
        for trial in children:
            self.assertEqual(trial.witness, ((-1, 1, 8), "call-order"))
            body = trial.recipe.build().text()
            self.assertIn("Tap.at(8,", body)
            self.assertLess(len(body), len(Recipe(18).build().text()))


class Controls(unittest.TestCase):
    def test_scenarios_include_unreached_faults_and_boundaries(self):
        cases = evaluation.scenarios("Tap.at(7, 0) + Tap.at(2, 0) + Tap.at(7, 0)")
        self.assertEqual(len(cases), len(evaluation.PAIRS) * 3)
        self.assertIn((-(2**31), -3, 2), cases)
        self.assertIn((2**31 - 1, 1, 7), cases)
        self.assertIn((0, 0, 0), cases)

    def test_first_changed_event_wins_even_with_an_equal_return(self):
        for left, right, kind, index in (
            ("7=1,8=2,r0", "8=2,7=1,r0", "call-order", 0),
            ("7=1,8=2,r0", "7=1,8=3,r0", "argument", 1),
            ("7=1,r0", "7=1,7=1,r0", "call-count", 1),
            ("7=1,r0", "7=1,fault", "exception", 1),
            ("7=1,r0", "7=1,r1", "return", 1),
        ):
            self.assertEqual(evolve.difference(left, right), {
                "kind": kind, "index": index, "expected": left, "observed": right,
            })

    def test_member_extraction_rejects_external_calls_and_preserves_names(self):
        subject = SimpleNamespace(member="LSample;->case42(II)I")

        def select(statement):
            text = ("public final class Sample {\n    public static <$dex$Thrown extends Throwable> "
                    "int case42(int a, int b) throws $dex$Thrown {\n        " + statement + "\n    }\n}")
            return evaluation.published_method(View(text, locate_tokens=True), text, subject)

        self.assertIn("return Tap.at(3, b);", select("return Tap.at(3, b);"))
        for statement in ("return other(a, b);", "return Tap.selected;", "return Math.abs(b);",
                          "throw new IllegalArgumentException();", "return case42(a, b);"):
            with self.subTest(statement=statement), self.assertRaises(Unavailable):
                select(statement)

    def test_same_bytes_and_scenario_level_gate(self):
        with TemporaryDirectory() as tmp:
            directory = Path(tmp) / "evaluation"
            args = SimpleNamespace(output=Path(tmp), binary="base", candidate="new", timeout=4, d8="compiler")
            apk = Path(tmp) / "input.apk"
            apk.write_bytes(b"original test bytes")
            subject = SimpleNamespace(at="e0:l0:c0:m0", member="LSample;->case0(II)I", paths={("p",)},
                                      program=None, cases=[(0, 0, 0), (1, 1, 0)], expected=["r1", "r2"])
            publications = [({"case0": ["r0", "r2"]}, {}, []), ({"case0": ["r1", "r0"]}, {}, [])]
            with (patch.object(evaluation, "prepare", return_value=(apk, {"case0": subject})),
                  patch.object(evaluation, "evaluate", side_effect=publications) as command,
                  patch.object(evaluation, "replay", return_value=("r1", [{"pc": 2}]))):
                result = evolve.batch(args, evolve.Search(0, 1), directory, [evolve.Trial(Recipe(0), "fresh")])
            self.assertEqual([call.args[1] for call in command.call_args_list], [apk, apk])
            totals = evolve.totals([result], "candidate")
            self.assertEqual((totals["fixed"], totals["regressions"]), (1, 1))
            self.assertEqual(evolve.status(totals), 1)
            self.assertEqual(result["methods"][0]["candidate"]["first"]["inputs"], (1, 1, 0))

    def test_unchecked_publication_never_counts_as_a_repair(self):
        subject = SimpleNamespace(member="case0", cases=[(0, 0, 0)], expected=["r1"])
        with self.assertRaisesRegex(ValueError, "incomplete"):
            evolve.check(subject, [], None)
        result, _ = evolve.check(subject, None, "unsupported expression")
        self.assertEqual(result["status"], "UNCHECKED")
        batches = [{"issues": {"candidate": []}, "methods": [
            {**record(8, "FAIL"), "candidate": result, "scenarios": 1, "lost": 1},
        ]}]
        counts = evolve.totals(batches, "candidate")
        self.assertEqual((counts["fixed"], counts["lost"], counts["unchecked"]), (0, 1, 1))
        self.assertEqual(evolve.status(counts), 2)
        self.assertEqual(evolve.status({"methods": 1, "issues": 1}), 2)
        self.assertEqual(evolve.status({}), 2)
        self.assertEqual(evolve.status({"methods": 1, "failed": 0}), 0)

    def test_stalled_member_does_not_consume_its_siblings(self):
        attempts = []

        def run(_directory, _support, active, timeout, *, progress):
            attempts.append(list(active))
            if "case2" in active:
                progress.write_text("case2", encoding="ascii")
                raise subprocess.TimeoutExpired(["recorder"], timeout)
            return {"case1": ["r0"], "case3": ["r1"]}

        with TemporaryDirectory() as tmp, patch.object(evaluation, "execute", side_effect=run):
            errors = {}
            results = evaluation.run_recovered(Path(tmp), None, dict.fromkeys(("case1", "case2", "case3")), 3, errors)
            self.assertEqual(attempts, [["case1", "case2", "case3"], ["case1", "case3"]])
            self.assertEqual(set(errors), {"case2"})
            self.assertEqual(results, {"case1": ["r0"], "case3": ["r1"]})

    def test_recording_limit_cannot_score_a_pass_or_a_valid_control(self):
        with TemporaryDirectory() as tmp, patch.object(evaluation, "command") as command:
            base = Path(tmp)
            command.return_value.stdout = b"case4:2:3:0 1=3,1=3,limit\n"
            plan = {"case4": [(2, 3, 0)]}
            with self.assertRaisesRegex(ValueError, "reference exceeds recording limit"):
                evaluation.execute(base, base, plan, 3)
            trace = evaluation.execute(base, base, plan, 3, progress=base / "member")
            self.assertEqual(evolve.difference("1=3,r1", trace["case4"][0])["kind"], "call-count")

    @unittest.skipUnless(os.getenv("DECBENCH_D8") and os.getenv("DECBENCH_DIANA"),
                         "set DECBENCH_D8 and DECBENCH_DIANA for a generated Android run")
    def test_paired_generated_apk_and_replay_receipt(self):
        with TemporaryDirectory() as tmp:
            binary = Path(os.environ["DECBENCH_DIANA"]).resolve()
            output = Path(tmp).resolve() / "first"
            args = SimpleNamespace(output=output, binary=binary, candidate=binary, timeout=45,
                                   d8=Path(os.environ["DECBENCH_D8"]).resolve(), profile="stress", fresh_only=False,
                                   seed=61000, population=8, rounds=1, shrink=0, parents=None)
            self.assertEqual(evolve.run(args), 0)
            first = json.loads((output / "report.json").read_bytes())
            self.assertEqual(first["archives"], {"cases.json": 8})
            self.assertEqual(first["totals"]["candidate"]["PASS"], 8)
            self.assertEqual(first["totals"]["candidate"]["regressions"], 0)
            args.rounds = 0
            args.parents = output / "cases.json"
            args.output = output.parent / "again"
            self.assertEqual(evolve.run(args), 0)
            second = json.loads((args.output / "report.json").read_bytes())
            self.assertEqual(second["totals"], first["totals"])
            self.assertEqual({m["origin"] for m in second["batches"][0]["methods"]}, {"replay"})

    def test_fresh_evaluation_excludes_replays_and_reductions(self):
        for parents, shrink in [(Path("cases.json"), 0), (None, 1)]:
            args = SimpleNamespace(seed=12, population=5, rounds=2, parents=parents, shrink=shrink, fresh_only=True)
            with self.assertRaisesRegex(ValueError, "fresh-only"):
                evolve.run(args)

    def test_setup_error_leaves_an_explicit_incomplete_receipt(self):
        with TemporaryDirectory() as tmp:
            root = Path(tmp)
            args = SimpleNamespace(output=root / "evidence", binary=root / "missing", candidate=None,
                                   seed=0, population=8, rounds=1, shrink=0, parents=None, profile="core", fresh_only=False)
            with self.assertRaises(ValueError):
                evolve.run(args)
            receipt = json.loads((args.output / "report.json").read_text())
            self.assertEqual(receipt["status"], "SETUP_ERROR")
            with self.assertRaises(FileExistsError):
                evolve.run(args)


if __name__ == "__main__":
    unittest.main()
