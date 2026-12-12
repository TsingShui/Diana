"""Run a closed batch of generated Android methods against two independent controls."""

from dataclasses import dataclass
import json
import os
from pathlib import Path
import re
import subprocess
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

from corpus_oracles import Unavailable, View
from dex_calls import LOCATOR
from dex_truth import Dex
import dex_witness as raw
import tool_capture


DRIVER = Path(__file__).with_name("Evolution.java")
PAIRS = (
    (0, 0), (-1, 1), (1, -1), (-3, 4), (4, 3), (9, 2), (1, 1), (-1, -1),
    (7, 0), (0, 4), (-42, 5), (2, 7), (2**31 - 1, 1), (-(2**31), -3),
    (4, -5), (2, 2), (-2, -7),
)
FAULT = raw.Fault("selected", "Ljava/lang/IllegalArgumentException;", (
    "Ljava/lang/RuntimeException;", "Ljava/lang/Exception;", "Ljava/lang/Throwable;", "Ljava/lang/Object;",
))
JAVA = ["java", "-XX:-UsePerfData", "-Xmx128m", "-Duser.language=en", "-Duser.country=US"]
JAVAC = [*JAVA, "-m", "jdk.compiler/com.sun.tools.javac.Main", "-proc:none", "-g:none",
         "--release", "11", "-encoding", "UTF-8", "-XDrawDiagnostics", "-Xmaxerrs", "512"]


class Recorder:
    def __init__(self, selected):
        self.selected = selected
        self.events = []

    def call(self, member, receiver, arguments):
        if member != ("LTap;", "at", "(II)I") or receiver is not None:
            raise raw.Unavailable(f"unmodeled call {member}")
        tag, value = arguments
        self.events.append(f"{tag}={value}")
        if tag == self.selected:
            raise raw.Raised(FAULT)
        return raw.signed((value * 3 + tag) & 0xffffffff, 32)


def replay(program, arguments):
    x, y, fault = arguments
    execution = raw.Execution(program, raw.Scenario("trial", (x, y), lambda: Recorder(fault), ()))
    trace = execution.run()
    value, escaped = execution.outcome
    if escaped is not None and escaped is not FAULT:
        raise raw.Unavailable("different exception identity")
    return ",".join([*execution.model.events, "fault" if escaped else f"r{value}"]), trace


def scenarios(source):
    tags = sorted({int(tag) for tag in re.findall(r"Tap\.at\((\d+),", source)})
    if len(tags) > 32 or 0 in tags:
        raise ValueError("invalid number of recording sites")
    return [(x, y, fault) for x, y in PAIRS for fault in [0, *tags]]


def command(argv, cwd, timeout, *, check=True):
    environment = {key: value for key, value in os.environ.items() if key not in (
        "CLASSPATH", "JDK_JAVA_OPTIONS", "JAVA_TOOL_OPTIONS", "_JAVA_OPTIONS", "JDK_JAVAC_OPTIONS",
    )}
    result = tool_capture.run(list(map(str, argv)), cwd=cwd, timeout=timeout, env=environment,
                              output_limit=8 << 20, diagnostic_limit=512 << 10)
    if check and result.returncode:
        detail = result.stderr.decode("utf-8", "replace")[:800]
        raise ValueError(f"{argv[0]} exited {result.returncode}: {detail}")
    return result


def compile_java(source, classes, support, timeout, *, check=True):
    classes.mkdir(exist_ok=True)
    return command([*JAVAC, "-classpath", support, "-d", classes, source], source.parent, timeout, check=check)


def execute(directory, support, cases, timeout, *, progress=None):
    plan = directory / "scenarios.txt"
    keys = [f"{name}:{x}:{y}:{fault}" for name, arguments in cases.items() for x, y, fault in arguments]
    plan.write_text("".join(key + "\n" for key in keys), encoding="ascii")
    classpath = os.pathsep.join((str(directory), str(support)))
    argv = [*JAVA, "-classpath", classpath, "Evolution", plan]
    if progress is not None:
        argv.append(progress)
    result = command(argv, directory, timeout)
    lines = result.stdout.decode("ascii").splitlines()
    if len(lines) != len(keys):
        raise ValueError("the recorder did not finish every requested scenario")
    observed = {name: [] for name in cases}
    for key, line in zip(keys, lines):
        actual, _, events = line.partition(" ")
        if key != actual or not re.fullmatch(r"(?:\d+=-?\d+,)*(?:r-?\d+|fault|limit)", events):
            raise ValueError(f"unexpected recorder output for {key}")
        if events.endswith("limit") and progress is None:
            raise ValueError(f"reference exceeds recording limit for {key}")
        observed[key.partition(":")[0]].append(events)
    return observed


def run_recovered(directory, support, cases, timeout, errors):
    """A stalled recovered loop must not hide evidence from independent members."""
    active = dict(cases)
    for attempt in range(4):
        if not active:
            return {}
        marker = directory / f"active-{attempt}.txt"
        try:
            return execute(directory, support, active, timeout, progress=marker)
        except subprocess.TimeoutExpired:
            current = marker.read_text(encoding="ascii") if marker.is_file() else None
            if current not in active:
                raise
            errors[current] = "recorder timed out while evaluating this member"
            del active[current]
    errors.update(dict.fromkeys(active, "recovered recorder retry limit"))
    return {}


@dataclass
class Subject:
    member: str
    at: str
    cases: list
    expected: list
    program: raw.Program
    paths: set


def prepare(directory, support, d8, sources, timeout):
    """Create one APK and verify its code against the authored methods before reading Diana output."""
    directory.mkdir()
    java = directory / "Sample.java"
    java.write_text("public final class Sample {\n" + "".join(
        f"    public static int {name}(int x, int y) {{ {source} }}\n" for name, source in sources.items()
    ) + "}\n", encoding="ascii")
    original = directory / "reference"
    compile_java(java, original, support, timeout)
    command([d8, "--min-api", "24", "--output", directory, original / "Sample.class"], directory, timeout)
    with (directory / "classes.dex").open("rb") as stream:
        data = stream.read((2 << 20) + 1)
    if len(data) > 2 << 20:
        raise ValueError("generated DEX exceeds 2 MiB")
    dex = Dex(data)
    index = {member: at for at, member in dex.methods()}
    apk = directory / "input.apk"
    with ZipFile(apk, "x") as archive:
        archive.writestr(ZipInfo("classes.dex"), data, compress_type=ZIP_DEFLATED)
    arguments = {name: scenarios(source) for name, source in sources.items()}
    reference = execute(original, support, arguments, timeout)
    subjects = {}
    for name, cases in arguments.items():
        member = f"LSample;->{name}(II)I"
        at = index.get(member)
        location = LOCATOR.fullmatch(at or "")
        if not location or location.group(1, 2) != ("0", "0"):
            raise ValueError(f"missing or ambiguous original DEX method {member}")
        program = raw.dex_program(dex, 0, int(location[3]), member)
        paths = set()
        for inputs, expected in zip(cases, reference[name]):
            actual, trace = replay(program, inputs)
            if actual != expected:
                raise ValueError(f"raw DEX and source controls disagree at {member} {inputs}: {actual} vs {expected}")
            paths.add(tuple((op["op"], op.get("target", op["pc"])) for op in trace))
        subjects[name] = Subject(member, at, cases, reference[name], program, paths)
    return apk, subjects


def published_method(view, text, subject):
    start, end = view.method_body(subject.member)
    declaration = text.rfind("\n", 0, view.offsets[start][0]) + 1
    source = text[declaration:view.offsets[end][1]]
    name = subject.member.split("->")[1].split("(")[0]
    if not re.fullmatch(
        r"\s*public static (?:<\$dex\$Thrown extends Throwable> )?int " + name +
        r"\(int \w+, int \w+\)(?: throws \$dex\$Thrown)?\s*\{", text[declaration:view.offsets[start][1]]
    ):
        raise Unavailable("outside the generated declaration grammar")
    if not re.fullmatch(r"[A-Za-z0-9_$\s.(){};:+*^&|=!?~<>,%-]+", source):
        raise Unavailable("outside the generated operation grammar")
    # Only closed local arithmetic, control flow and the recording stub can
    # run in the scratch JVM. Exclude imports, allocations and arbitrary calls.
    for i in range(start, end):
        word = view.words[i]
        if word == "." and view.words[i-1:i+3] != ("Tap", ".", "at", "("):
            raise Unavailable("unmodeled member reference")
        if word in ("new", "class", "interface", "enum", "record", "synchronized"):
            raise Unavailable("unmodeled declaration or allocation")
        if view.words[i+1] == "(" and re.fullmatch(r"[A-Za-z_$][\w$]*", word):
            if word not in {"if", "switch", "catch", "for", "while", "return", "throw"} and (
                    word != "at" or view.words[i-2:i] != ("Tap", ".")):
                raise Unavailable("unmodeled method call")
    return source


def compile_recovered(directory, support, sources, timeout):
    """Quarantine diagnostics by member so one unexpressible body cannot hide its siblings."""
    errors = {}
    for _ in range(8):
        active = {name: value for name, value in sources.items() if name not in errors}
        if not active:
            return errors
        lines = ["public final class Sample {"]
        owners = {}
        for name, source in active.items():
            first = len(lines) + 1
            lines.extend(source.splitlines())
            owners.update(dict.fromkeys(range(first, len(lines) + 1), name))
        java = directory / "Sample.java"
        java.write_text("\n".join([*lines, "}", ""]), encoding="utf-8")
        result = compile_java(java, directory, support, timeout, check=False)
        if not result.returncode:
            return errors
        previous = len(errors)
        for line, diagnostic in re.findall(r"(?m)^Sample.java:(\d+):\d+: (compiler.err.*)$",
                                           result.stderr.decode("utf-8", "replace")):
            if owner := owners.get(int(line)):
                errors.setdefault(owner, diagnostic[:300])
        if len(errors) == previous:
            raise ValueError("cannot attribute compiler diagnostics to an original method")
    raise ValueError("method isolation exceeded eight compiler attempts")


def evaluate(binary, apk, subjects, directory, support, timeout):
    directory.mkdir()
    process = command([binary, "get-class", apk, "e0:l0:c0", "--format", "json"], directory, timeout, check=False)
    report = json.loads(process.stdout)
    if (not isinstance(report, dict) or report.get("command") != "get-class"
            or report.get("schema_version") != 5 or not isinstance(report.get("issues"), list)
            or process.returncode != int(bool(report["issues"]))
            or not isinstance(report.get("selection"), dict)
            or report["selection"].get("class_at") not in ("e0:l0:c0", "e0:l0:c0::LSample;")
            or not isinstance(report.get("result"), dict) or not isinstance(report["result"].get("text"), str)):
        raise ValueError("unavailable or unexpected Diana publication")
    (directory / "publication.json").write_bytes(process.stdout)
    text = report["result"]["text"]
    view = View(text, locate_tokens=True)
    sources, errors = {}, {}
    for name, subject in subjects.items():
        try:
            sources[name] = published_method(view, text, subject)
        except Unavailable as error:
            errors[name] = str(error)
    errors.update(compile_recovered(directory, support, sources, timeout))
    cases = {name: subject.cases for name, subject in subjects.items() if name not in errors}
    observed = run_recovered(directory, support, cases, timeout, errors)
    return observed, errors, report["issues"]
