"""Technical Reference Catalog Verification Script for Stunt Island.

Programmatically validates:
1. File Presence: Every required core, concept, and auxiliary format document exists.
2. Schema Conformance: 5-section uniform structure across specs and concepts (invariants,
   Seam contracts and fixtures are linked from section 1, not restated), links to the .ksy
   schema that owns each byte layout,
   sequential header ordering, evidentiary tier tagging (see EVIDENTIARY_TIERS in
   stunt_reel/formats_docs/catalog.py),
   and Mermaid asset graphs.
3. Provenance & Attribution: Direct citations to corpus/siarchive/, .agents/teamwork/,
   and explicit credit to community researchers.
4. Asset isolation: ZERO binary files in research/formats/, valid UTF-8 encoding,
   no null bytes, and offline synthetic test fixture alignment [I7].
5. Link Integrity: Zero broken relative markdown links or anchor targets across
   the catalog and the routing tables (docs/ARCHITECTURE.md, docs/architecture-python.md).
6. Synthetic Fixture Consistency: Documented headers, offsets, and opcodes align
   byte-for-byte with synthetic test fixtures in tests/fixtures/.

Each pass lives in ``stunt_reel/formats_docs/``; they are re-exported here so the
catalog tests can keep calling them from this module.
"""

from __future__ import annotations

import argparse
import sys
from pathlib import Path

from stunt_reel.formats_docs.catalog import TIER_LIKE_REGEX, VerificationResult
from stunt_reel.formats_docs.fixtures import verify_synthetic_fixtures_consistency
from stunt_reel.formats_docs.isolation import verify_asset_isolation
from stunt_reel.formats_docs.links import verify_link_integrity
from stunt_reel.formats_docs.presence import verify_file_presence
from stunt_reel.formats_docs.provenance import verify_provenance_and_attribution
from stunt_reel.formats_docs.runner import run_all_verifications
from stunt_reel.formats_docs.schema import verify_schema_conformance
from stunt_reel.formats_docs.tiers import verify_tier_vocabulary

__all__ = [
    "TIER_LIKE_REGEX",
    "VerificationResult",
    "run_all_verifications",
    "verify_asset_isolation",
    "verify_file_presence",
    "verify_link_integrity",
    "verify_provenance_and_attribution",
    "verify_schema_conformance",
    "verify_synthetic_fixtures_consistency",
    "verify_tier_vocabulary",
]


def main() -> int:
    """CLI entry point for verification script."""
    parser = argparse.ArgumentParser(
        description="Verify Stunt Island Technical Reference Catalog & Format Specifications"
    )
    parser.add_argument(
        "--root",
        type=Path,
        default=None,
        help="Path to repository root (defaults to parent of python/scripts/)",
    )
    parser.add_argument(
        "-v",
        "--verbose",
        action="store_true",
        help="Print detailed check output for passing items",
    )
    args = parser.parse_args()

    repo_root = args.root
    if repo_root is None:
        repo_root = Path(__file__).resolve().parents[2]

    print("=" * 80)
    print("STUNT ISLAND TECHNICAL REFERENCE CATALOG: PROGRAMMATIC VERIFICATION")
    print(f"Repository Root: {repo_root.resolve()}")
    print("=" * 80)

    all_passed, results = run_all_verifications(repo_root=repo_root)

    for result in results:
        status_tag = "[PASS]" if result.passed else "[FAIL]"
        print(f"\n{status_tag} {result.category}")

        if args.verbose:
            for detail in result.details:
                print(f"  + {detail}")

        if result.errors:
            for err in result.errors:
                print(f"  ! ERROR: {err}")

    print("\n" + "=" * 80)
    if all_passed:
        print("RESULT: ALL 7 VERIFICATION SUITES PASSED (100% SPEC & ASSET-ISOLATED)")
        print("=" * 80)
        return 0

    print("RESULT: VERIFICATION SUITE FAILED — REVIEW DIAGNOSTIC ERRORS ABOVE")
    print("=" * 80)
    return 1


if __name__ == "__main__":
    sys.exit(main())
