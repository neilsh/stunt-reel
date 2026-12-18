# Python dependencies are audited and licence-checked

## Status

accepted 2026-12-18, on the owner's decisions D1 ([fail only on high-severity advisories](https://github.com/neilsh/stunt-reel/issues/2599#issuecomment-7849696614)) and D2 ([allow 0BSD, MIT-CMU and PSF-2.0 outright](https://github.com/neilsh/stunt-reel/issues/2599#issuecomment-7849934399)) in [#2599](https://github.com/neilsh/stunt-reel/issues/2599).
Amends [ADR 0010](0010-python-scripts-may-take-well-established-dependencies.md)'s Consequences: Python licences and advisories are now checked by the test suite and by CI, not only in review.
ADR 0010's two tiers stay the admission bar.

## Context

[ADR 0010](0010-python-scripts-may-take-well-established-dependencies.md) left the Python dependency bar to review: `cargo deny` checked Rust's licences and advisories, and nothing checked `uv.lock`.
The lock resolves 43 external packages, across the dev group and every platform marker.
Before this record, `deny.toml`'s `[licenses].allow` held eleven identifiers.

Dry runs in a cloud session at the pinned uv 0.13.1, with `--service-url` pointed at a local stub OSV server because the session's proxy refuses `api.osv.dev`, established:

1. `uv audit` runs at uv 0.13.1 without a preview flag; `--preview-features audit-command,json-output` silences its experimental warnings.
2. It queried all 43 external packages in `uv.lock` (Windows-only `colorama` included), and its JSON `summary.audited_packages` was `43`.
3. Neither output format carries a severity.
   A stub record with `database_specific.severity = "HIGH"` and a CVSS v3 vector came back in `--output-format json` with only `dependency`, `id`, `display_id`, `aliases`, `summary`, `description`, `link`, `fix_versions`, `published` and `modified`, under `"schema": {"version": "preview"}`.
   `--output-format sarif` gives `level: "error"` for every result and no `security-severity`, and `uv audit --help` has no severity filter.
4. It exits 0 when clean, 1 with any vulnerability, and 2 when the lookup fails.
5. After its `POST /v1/querybatch`, uv fetches each reported record with `GET /v1/vulns/<id>` from the same service, so a wrapper can fetch the same records with no new host.
6. A stub index serving a PEP 792 `quarantined` project status produced an `adverse_statuses` entry with exit code 0, so the exit code alone misses it.
7. GitHub's hosted runners reach the OSV service, as the `deny` job's `bun audit` and `npm audit` already rely on; a cloud session does not.

OSV's PyPI export, fetched 2026-12-18, holds 27,327 records: 648 withdrawn, 12,189 `MAL-` malicious-package records with no severity, and 14,490 others.
Of those 14,490, a `database_specific.severity` label (the record's own or an alias's) rates 96.5%, a CVSS v3 vector rates a further 2.0%, and 218 (1.5%) carry neither, 60 of them only a CVSS v4 vector.
Of the records published since 2024, 124 of 9,073 (1.4%) carry neither.
Labels and vectors disagree: of 2,280 GHSA records labelled MODERATE that carry their own v3 vector, 146 score 7.0 or more.

A licence census of the 43 packages, read from each one's metadata or shipped licence file, found 40 within the eleven allowed identifiers.
The other three were numpy (`BSD-3-Clause AND 0BSD AND MIT AND Zlib AND CC0-1.0`, for `0BSD`), Pillow (`MIT-CMU`) and typing-extensions (`PSF-2.0`), all permissive.
`hatchling`, the `[build-system]` requirement, is not in the lock and is MIT.

## Decision

* **(a) Licences are checked offline, against the Rust allow-list.**
  [`python-deps.toml`](../../python-deps.toml) holds one `[package]` entry per locked external package, keyed by name: version, SPDX expression, and where the expression was read (`License-Expression`, `License`, `classifier` or `licence-file`).
  [`python/scripts/python_deps.py`](../../python/scripts/python_deps.py) judges each expression (`AND`, `OR`, `WITH`, parentheses) against `deny.toml`'s `[licenses].allow`, read from that file rather than copied.
  D2 adds `0BSD`, `MIT-CMU` and `PSF-2.0` to that list, so every row passes on the list alone.
  A per-package `[[exception]]` (`name`, `licences`, `approval`) may allow a licence its row uses; there are none.
  The docs-marked test [`tests/test_python_deps.py`](../../tests/test_python_deps.py) runs the check over the live tree, so `check-docs` and every scoped `check` reach it, and `mise run py-licences` runs it alone.
* **(b) Advisories are audited online in CI and fail at high severity.**
  [`python/scripts/py_deps_audit.py`](../../python/scripts/py_deps_audit.py) runs `uv audit --locked` at the pinned uv with JSON output, over every group and marker.
  It rates each advisory itself, taking the first rating this order yields:
  a `MAL-` id or alias is CRITICAL, with no fetch;
  the advisory's own OSV record's `database_specific.severity` label (`MEDIUM` read as MODERATE);
  the highest label among its aliases' records, a missing alias record skipped;
  the highest CVSS v3 base score among its own record's `CVSS_V3` vectors, then among its aliases', bucketed on the CVSS v3.1 scale;
  otherwise UNRATED.
  CVSS v2 and v4 vectors are not scored.
  The audit fails on a CRITICAL, HIGH or UNRATED advisory and on a quarantined project, and reports MODERATE, LOW and NONE advisories and archived or deprecated projects without failing.
  It fails only at high severity per D1.
  Two defaults follow earlier recorded decisions, not D1, and await the owner's confirmation ([D2 comment](https://github.com/neilsh/stunt-reel/issues/2599#issuecomment-7849934399)): an advisory with no usable severity fails closed, as the [2026-12-17 plan](https://github.com/neilsh/stunt-reel/issues/2599#issuecomment-7796434283) recorded, and a `MAL-` record or a quarantined project counts as CRITICAL.
  Each fetch goes to the OSV service uv used (`https://api.osv.dev` by default); a 404 for the advisory's own record, a network error or bad JSON exits 2.
  `mise run audit-py` runs it as a step of CI's `deny` job; the task passes no `--service-url`, which exists only for proving the wrapper against a stub.
* **Ignores carry a reason and an issue.**
  An `[advisories].ignore` row in `python-deps.toml` is `{ id, reason, issue }`, all non-empty, `issue` a `neilsh/stunt-reel` issue URL.
  It matches an advisory's `id`, `display_id` or any alias; the wrapper applies it rather than uv's `--ignore`, so the ignored advisory is still printed with its rating, reason and issue.
  A row that matched nothing prints a warning and does not fail.
  A malformed row exits 2 in the audit and fails the offline licence test too.
* **(c) Coverage is checked, not assumed.**
  The audit exits 2 unless `summary.audited_packages` equals the number of non-editable, non-virtual packages in `uv.lock`, and unless the output's `schema.version` is `"preview"`.
  The census must name exactly the locked external packages at their locked versions: an unrecorded package and a stale row each fail.
* **(d) `hatchling` is outside the audit and inside the census.**
  It is a build-time requirement installed in an isolated build environment, not a locked package, so `uv audit` does not see it.
  Its licence is still recorded as the single `[[excluded]]` row, which must match `pyproject.toml`'s `[build-system].requires` and pass the allow-list.
* **(e) A lock change extends the census, and an exception needs the owner's approval.**
  A change that adds or bumps a locked package fails the licence test until its row is added.
  An `[[exception]]` row's `approval` must be a `neilsh/stunt-reel` issue URL; review holds it to the owner's recorded approval, which the checker cannot tell apart from any other comment.

## Considered Options

* **`pip-audit`.** Rejected: `uv audit` at the pinned uv already covers the whole resolved graph, so it would add a dependency for nothing.
* **Fail on any advisory.** Rejected by D1.
* **uv's SARIF output.** Rejected: it carries no severity either.
* **The higher of label and vector.** Rejected: 146 of 2,280 MODERATE-labelled GHSA records with their own v3 vector would fail, against a reviewed label.
* **CVSS v4 scoring.** Rejected for now: it needs FIRST's macro-vector table and interpolation, for the 60 v4-only records.
* **Report unrated advisories without failing.** Rejected: an unrated advisory is not a low one, and PYSEC records copied from older CVEs often carry no severity whatever their impact.
* **Per-package exceptions for 0BSD, MIT-CMU and PSF-2.0.** The plan's recommendation, kept Rust's list unchanged; D2 allowed the three outright instead.
* **A Python-only allow-list.** Rejected: a copied list drifts from `deny.toml`.
* **A gate step for the licence check.** Rejected: a docs-marked test needs no change to `gate.py`'s steps or lanes.

## Consequences

* ADR 0010's Consequences now read as this record amends them: `cargo deny` governs Rust, this record checks Python licences and advisories against `uv.lock`, and the admission bar itself is still checked in review.
* The Rust allow-list widened too: a crate under `0BSD`, `MIT-CMU` or `PSF-2.0` now passes `cargo deny` with no change to `deny.toml`.
  cargo-deny warns about an allowed licence no crate uses, and does not fail.
* The advisory check runs only in CI.
  A local run or a cloud session that cannot reach the OSV service exits 2, never 0.
  It had not yet run in CI when this record was written.
* A uv bump that changes the preview JSON schema fails the audit with exit 2 until the wrapper is updated.
* About 1.5% of advisories arrive unrated, by the 2026-12-18 export; each needs a person to read it and add an ignore row, or a fix.
* A lock change must extend the census in the same change, or the test suite fails naming the package.
* The census is keyed by package name, so a lock holding one package at two versions cannot be recorded; the checker would need a list form then.
* `python_deps.py` and `py_deps_audit.py` share the lock reading and ignore-row validation in [`stunt_reel.lock_policy`](../../python/stunt_reel/lock_policy.py), so a change to either rule changes one file.
* No scheduled run exists: an advisory published against an unchanged lock is reported only when a later run of the `deny` job meets it.
