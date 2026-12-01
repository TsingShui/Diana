"""Compare the authored route and recovered method using a recording model."""

from pathlib import Path

from corpus_models import fixture_method_probe


FIXTURE = Path(__file__).resolve().parent


def probe(binary, artifact, timeout):
    return fixture_method_probe(
        FIXTURE, FIXTURE / "SharedPredicateLifetimes.java", binary, artifact, timeout
    )
