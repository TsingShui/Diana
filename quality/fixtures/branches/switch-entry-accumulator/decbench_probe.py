"""Compare the authored and recovered switch paths in a recording model."""

from pathlib import Path

from corpus_models import fixture_method_probe


FIXTURE = Path(__file__).resolve().parent


def probe(binary, artifact, timeout):
    return fixture_method_probe(
        FIXTURE, FIXTURE / "SwitchEntryAccumulator.java", binary, artifact, timeout
    )
