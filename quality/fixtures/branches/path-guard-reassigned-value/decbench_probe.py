"""Check fixture-local Java bindings and execute the ordered recording model."""

from pathlib import Path
import re

from corpus_models import fixture_method_probe
from judge import check


FIXTURE = Path(__file__).resolve().parent
SOURCE = FIXTURE / "PathGuardReassignedValue.java"
# The shared model replaces its temporary source directory in diagnostics.
SOURCE_DIAGNOSTIC = re.compile(rf"(?m)^<model>/{re.escape(SOURCE.name)}:\d+: ")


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
    results = fixture_method_probe(FIXTURE, SOURCE, binary, artifact, timeout)
    return {at: [compilability(rows), *rows] for at, rows in results.items()}
