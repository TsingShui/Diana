"""Prepare and replay observable local resets after exceptional exits."""

import argparse
import json
import os
from pathlib import Path
import subprocess
import tempfile
from zipfile import BadZipFile, ZipFile, ZipInfo


FIXTURE = Path(__file__).resolve().parent
JAVA = ["java", "-XX:-UsePerfData"]
JAVAC = [
    *JAVA, "-m", "jdk.compiler/com.sun.tools.javac.Main", "-source", "17", "-target", "17",
    "-Xlint:-options", "-proc:none", "-g",
]
ENVIRONMENT = {key: value for key, value in os.environ.items() if key not in (
    "CLASSPATH", "JDK_JAVA_OPTIONS", "JAVA_TOOL_OPTIONS", "_JAVA_OPTIONS",
)}

# Inputs are (input, delta, state fault event, argument fault event).
CASES = {
    "j0:m1": ("ProtectedReset", "protected", (
        ("normal", (1, 0, -1, -1), "return:1|1:1,2:1,3:1,5:1"),
        ("failed-write", (1, 0, 1, -1), "return:0|1:1,4:0,5:0"),
        ("fault-after-write", (1, 0, 2, -1), "return:0|1:1,2:1,4:1,5:0"),
        ("fault-at-local-read", (0, 0, 3, -1), "return:0|1:1,2:0,3:1,4:1,5:0"),
        ("handler-fault-escapes", (1, 0, 2, 4), "throw:IllegalArgumentException:argument-4|1:1,2:1,4:1"),
        ("post-try-fault-escapes", (1, 0, 5, -1), "throw:IllegalStateException:state-5|1:1,2:1,3:1,5:1"),
    )),
    "j1:m1": ("SiblingReset", "sibling", (
        ("normal", (5, 3, -1, -1), "return:5|1:5,2:5,5:5"),
        ("failed-write", (5, 3, 1, -1), "return:0|1:5,3:0,5:0"),
        ("fault-after-write", (5, 3, 2, -1), "return:0|1:5,2:5,3:5,5:0"),
        ("sibling-after-write", (-2, 7, -1, -1), "return:5|1:-2,2:-2,4:5,5:5"),
        ("sibling-before-write", (5, 7, -1, 1), "return:7|1:5,4:7,5:7"),
        ("handler-fault-skips-sibling", (5, 3, 2, 3), "throw:IllegalArgumentException:argument-3|1:5,2:5,3:5"),
        ("sibling-fault-skips-handler", (-2, 7, 4, -1), "throw:IllegalStateException:state-4|1:-2,2:-2,4:5"),
    )),
}


def run(arguments, timeout):
    completed = subprocess.run(arguments, text=True, capture_output=True, timeout=timeout, env=ENVIRONMENT)
    if completed.returncode:
        raise ValueError(f"{arguments[0]} exited with {completed.returncode}\n{completed.stdout}{completed.stderr}")
    return completed.stdout


def compile_classes(output, sources, timeout, *dependencies):
    output.mkdir()
    classpath = ["-cp", os.pathsep.join(map(str, dependencies))] if dependencies else []
    run([*JAVAC, *classpath, "-d", str(output), *map(str, sources)], timeout)


def original_classes(directory, timeout):
    subjects = directory / "original"
    support = directory / "support"
    compile_classes(support, [FIXTURE / "ResetEffects.java"], timeout)
    compile_classes(subjects, [FIXTURE / f"{name}.java" for name, _, _ in CASES.values()], timeout, support)
    return subjects, support


def jar_entries():
    return [f"{name}.class" for name, _, _ in CASES.values()]


def prepare(destination, timeout):
    destination.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="diana-protected-local-prepare-") as directory:
        subjects, _ = original_classes(Path(directory), timeout)
        with ZipFile(destination / "reset.jar", "x") as archive:
            for entry in jar_entries():
                archive.writestr(ZipInfo(entry), (subjects / entry).read_bytes())


def verify_artifact(artifact, subjects):
    try:
        with ZipFile(artifact) as archive:
            if archive.namelist() != jar_entries():
                raise ValueError("prepared reset classes are not in fixture order")
            for entry in archive.infolist():
                original = (subjects / entry.filename).read_bytes()
                with archive.open(entry) as prepared:
                    if entry.file_size != len(original) or prepared.read(len(original) + 1) != original:
                        raise ValueError(f"prepared {entry.filename} differs from the authored compilation")
    except BadZipFile as error:
        raise ValueError(f"invalid prepared reset JAR: {error}") from error


def observe(subject, support, witness, method, arguments, timeout):
    classpath = os.pathsep.join(map(str, (subject, support, witness)))
    return run([*JAVA, "-cp", classpath, "CheckReset", method, *map(str, arguments)], timeout).strip()


def recover(binary, artifact, at, name, directory, support, timeout):
    class_at = at.split(":", 1)[0]
    report = json.loads(run([str(binary), "get-class", str(artifact), class_at, "--format", "json"], timeout))
    if report["selection"]["class"] != f"L{name};" or report["selection"]["class_at"] != class_at:
        raise ValueError(f"incorrectly selected class {name}")
    source_text = report["result"]["text"]
    if not isinstance(source_text, str):
        raise ValueError(f"missing recovered class text for {name}")
    source = directory / f"{name}.java"
    source.write_text(source_text, encoding="utf-8")
    recovered = directory / name
    compile_classes(recovered, [source], timeout, support)
    return recovered


def probe(binary, artifact, timeout):
    with tempfile.TemporaryDirectory(prefix="diana-protected-local-check-") as scratch:
        directory = Path(scratch)
        original, support = original_classes(directory, timeout)
        verify_artifact(artifact, original)
        witness = directory / "witness"
        compile_classes(witness, [FIXTURE / "CheckReset.java"], timeout, original, support)
        checks = {}
        for at, (name, method, scenarios) in CASES.items():
            for scenario, arguments, expected in scenarios:
                reference = observe(original, support, witness, method, arguments, timeout)
                if reference != expected:
                    raise ValueError(f"{name}/{scenario}: expected original {expected!r}, observed {reference!r}")
            try:
                recovered = recover(binary, artifact, at, name, directory, support, timeout)
            except (KeyError, OSError, ValueError, subprocess.SubprocessError) as error:
                checks[at] = [
                    {"id": scenario, "status": "UNCHECKED", "expected": expected, "observed": None, "detail": str(error)}
                    for scenario, _, expected in scenarios
                ]
                continue
            rows = []
            for scenario, arguments, expected in scenarios:
                row = {"id": scenario, "expected": expected}
                try:
                    observed = observe(recovered, support, witness, method, arguments, timeout)
                    row.update(observed=observed, status="PASS" if observed == expected else "FAIL")
                except (OSError, ValueError, subprocess.SubprocessError) as error:
                    row.update(observed=None, status="UNCHECKED", detail=str(error))
                rows.append(row)
            checks[at] = rows
        return checks


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--prepare", required=True, type=Path)
    prepare(parser.parse_args().prepare, 20)
