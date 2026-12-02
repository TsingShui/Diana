"""Check the fixture's original DEX, Java binding, and observable behavior."""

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
OWNER = "LConstantGuardLocal;"
FAILURE = Fault("recording-failure", "Ljava/lang/IllegalStateException;", (
    "Ljava/lang/RuntimeException;", "Ljava/lang/Exception;",
    "Ljava/lang/Throwable;", "Ljava/lang/Object;",
))
# corpus_models.diagnostics replaces the compiler's temporary source directory.
SOURCE_DIAGNOSTIC = re.compile(r"(?m)^<model>/ConstantGuardLocal\.java:\d+: ")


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


def controls(artifact, cases, at, member):
    scenarios = []
    for case in cases:
        value, carry, fail_at = map(int, case["arguments"])
        scenarios.append(Scenario(case["id"], (value, carry), lambda fail_at=fail_at: Recording(fail_at),
                                  tuple(case["expected"])))
    with TemporaryDirectory(prefix="decbench-constant-guard-") as directory:
        wrapped = Path(directory) / "input.apk"
        with ZipFile(wrapped, "w") as archive:
            archive.write(artifact, "classes.dex")
        receipts = evaluate(wrapped, input_sha256=file_digest(wrapped), at=at, member=member, scenarios=scenarios)
    return {receipt["id"]: receipt for receipt in receipts}


def compilability(rows):
    """A reached source diagnostic establishes failure for this Java-compatible fixture."""
    if any(row["status"] in {"PASS", "FAIL"} for row in rows):
        return check("java-compilability", "behavior", "PASS", True, True)
    setup = next((row for row in rows if row["status"] == "SETUP_ERROR"), None)
    if setup:
        return check("java-compilability", "behavior", "SETUP_ERROR", True, None, setup.get("detail"))
    detail = rows[0].get("detail")
    if detail and SOURCE_DIAGNOSTIC.search(detail):
        return check("java-compilability", "behavior", "FAIL", True, False, detail)
    return check("java-compilability", "behavior", "UNCHECKED", True, None, detail)


def probe(binary, artifact, timeout):
    manifest = json.loads((FIXTURE / "decbench.json").read_bytes())
    case, = manifest["methods"]
    at, member = case["at"], case["member"]
    scenarios = json.loads((FIXTURE / "scenarios.json").read_bytes())["evaluate"]
    if file_digest(artifact) != manifest["input_sha256"]:
        raise ValueError("prepared input differs from the authored fixture digest")
    result = fixture_method_probe(FIXTURE, FIXTURE / "ConstantGuardLocal.java", binary, artifact, timeout)
    rows = result[at]
    compilation = compilability(rows)
    attach_raw_controls(rows, controls(artifact, scenarios, at, member))
    return {at: [compilation, *rows]}
