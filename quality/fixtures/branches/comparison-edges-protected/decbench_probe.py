"""Check original member results, ordered helper arguments and fault identity."""

from pathlib import Path

from corpus_models import fixture_method_probe


FIXTURE = Path(__file__).resolve().parent


def probe(binary, artifact, timeout):
    return fixture_method_probe(FIXTURE, FIXTURE / "ComparisonEdgesProtected.java", binary, artifact, timeout)
