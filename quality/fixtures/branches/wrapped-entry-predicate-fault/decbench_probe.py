"""Check modeled integer results, ordered effects, and fault identity."""

from pathlib import Path

from corpus_models import fixture_method_probe


FIXTURE = Path(__file__).resolve().parent
SOURCE = FIXTURE / "WrappedEntryPredicateFault.java"


def probe(binary, artifact, timeout):
    return fixture_method_probe(FIXTURE, SOURCE, binary, artifact, timeout)
