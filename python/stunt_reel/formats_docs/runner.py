"""Run every catalog verification pass and return the results; the CLI is verify_formats_docs.py."""

from __future__ import annotations

from pathlib import Path
lazy from collections.abc import Callable

from stunt_reel.formats_docs.fixtures import verify_synthetic_fixtures_consistency
from stunt_reel.formats_docs.isolation import verify_asset_isolation
from stunt_reel.formats_docs.links import verify_link_integrity
from stunt_reel.formats_docs.presence import verify_file_presence
from stunt_reel.formats_docs.provenance import verify_provenance_and_attribution
from stunt_reel.formats_docs.schema import verify_schema_conformance
from stunt_reel.formats_docs.tiers import verify_tier_vocabulary
lazy from stunt_reel.formats_docs.catalog import VerificationResult


def _default_repo_root() -> Path:
    """The checkout, three directories above ``python/stunt_reel/formats_docs/``."""
    return Path(__file__).resolve().parents[3]


def _isolated(verify: Callable[[Path], VerificationResult], repo_root: Path) -> VerificationResult:
    """*verify*'s result, or a failed one naming the exception that escaped it."""
    try:
        return verify(repo_root)
    except Exception as exc:  # noqa: BLE001 - one suite's failure is a result, not an abort
        label = (verify.__doc__ or verify.__name__).splitlines()[0]
        return VerificationResult(
            category=label,
            passed=False,
            errors=[f"{verify.__name__} raised {type(exc).__name__}: {exc}"],
            details=[],
        )


def run_all_verifications(
    repo_root: Path | None = None,
) -> tuple[bool, list[VerificationResult]]:
    """Execute all catalog verifications and return overall pass/fail status and results."""
    if repo_root is None:
        repo_root = _default_repo_root()

    verifications: list[Callable[[Path], VerificationResult]] = [
        verify_file_presence,
        verify_schema_conformance,
        verify_tier_vocabulary,
        verify_provenance_and_attribution,
        verify_asset_isolation,
        verify_link_integrity,
        verify_synthetic_fixtures_consistency,
    ]
    results = [_isolated(verify, repo_root) for verify in verifications]

    all_passed = all(r.passed for r in results)
    return all_passed, results
