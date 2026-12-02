"""Check the original DEX, selected Java binding, and ordered effects."""

import json
from pathlib import Path
import re
from tempfile import TemporaryDirectory
from zipfile import ZipFile

from corpus_models import attach_raw_controls, fixture_method_probe
from dex_witness import Fault, Raised, Scenario, Unavailable, evaluate
from evidence import file_digest
from judge import check


FIXTURE = Path(__file__).resolve().parent
SOURCE = FIXTURE / "PathGuardFallback.java"
OWNER = "LPathGuardFallback;"
FAILURE = Fault("recording-failure", "Ljava/lang/IllegalStateException;", (
    "Ljava/lang/RuntimeException;", "Ljava/lang/Exception;",
    "Ljava/lang/Throwable;", "Ljava/lang/Object;",
))
SOURCE_DIAGNOSTIC = re.compile(rf"(?m)^<model>/{re.escape(SOURCE.name)}:\d+: ")


class Recording:
    def __init__(self, fail_at):
        self.fail_at = fail_at
        self.marks = []
        self.events = []

    def call(self, member, receiver, arguments):
        if member != (OWNER, "mark", "(I)V") or receiver is not None:
            raise Unavailable(f"unexpected recording call {member}")
        event, = arguments
        self.marks.append(str(event))
        if event == self.fail_at:
            raise Raised(FAILURE)

    def finish(self, value, fault):
        if fault is None:
            outcome = str(value)
        else:
            outcome = "same-fault" if fault is FAILURE else "different-fault"
        self.events = [outcome, "/".join(self.marks)]


def raw_controls(artifact, cases, at, member):
    scenarios = []
    for case in cases:
        value, selector, fail_at = map(int, case["arguments"])
        scenarios.append(Scenario(case["id"], (value, selector), lambda fail_at=fail_at: Recording(fail_at),
                                  tuple(case["expected"])))
    with TemporaryDirectory(prefix="decbench-path-guard-") as directory:
        wrapped = Path(directory) / "input.apk"
        with ZipFile(wrapped, "w") as archive:
            archive.write(artifact, "classes.dex")
        receipts = evaluate(wrapped, input_sha256=file_digest(wrapped), at=at, member=member, scenarios=scenarios)
    return {receipt["id"]: receipt for receipt in receipts}


def compilability(rows):
    if any(row["status"] in {"PASS", "FAIL"} for row in rows):
        return check("java-compilability", "behavior", "PASS", True, True)
    setup = next((row for row in rows if row["status"] == "SETUP_ERROR"), None)
    if setup is not None:
        return check("java-compilability", "behavior", "SETUP_ERROR", True, None, setup.get("detail"))
    detail = next((row["detail"] for row in rows if row.get("detail")), None)
    if detail and SOURCE_DIAGNOSTIC.search(detail):
        return check("java-compilability", "behavior", "FAIL", True, False, detail)
    return check("java-compilability", "behavior", "UNCHECKED", True, None, detail)


def probe(binary, artifact, timeout):
    manifest = json.loads((FIXTURE / "decbench.json").read_bytes())
    case, = manifest["methods"]
    at, member = case["at"], case["member"]
    scenarios = json.loads((FIXTURE / "scenarios.json").read_bytes())["evaluate"]
    results = fixture_method_probe(FIXTURE, SOURCE, binary, artifact, timeout)
    rows = results[at]
    compilation = compilability(rows)
    attach_raw_controls(rows, raw_controls(artifact, scenarios, at, member))
    return {at: [compilation, *rows]}
