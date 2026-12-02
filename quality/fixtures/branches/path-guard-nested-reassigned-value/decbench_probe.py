"""Run the ordered effect and exception model for the selected method."""

from pathlib import Path

from corpus_models import fixture_method_probe


FIXTURE = Path(__file__).resolve().parent
SOURCE = FIXTURE / "PathGuardNestedReassignedValue.java"


def probe(binary, artifact, timeout):
    return fixture_method_probe(FIXTURE, SOURCE, binary, artifact, timeout)
