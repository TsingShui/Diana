"""Check the selected method's return and ordered effects against the authored model."""

from pathlib import Path

from corpus_models import fixture_method_probe


FIXTURE = Path(__file__).resolve().parent


def probe(binary, artifact, timeout):
    return fixture_method_probe(FIXTURE, FIXTURE / "LiveBranchEffectJoin.java", binary, artifact, timeout)
