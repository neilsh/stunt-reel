"""Secret-bearing workflows keep their secrets to `main` (defense-in-depth).

`workflow_dispatch` can select a branch, and a run on a branch checks out that branch's code.
The R2 staging steps, the pace token, the `check-films` job and the project-sync PAT job
therefore require `github.ref == 'refs/heads/main'`. This is defense-in-depth only: a branch
that can edit a workflow could remove the guard, so the protected environment / deployment
branch restriction is the hard boundary (#2596, #2612). The workflows are read as text, like
`tests/test_ci_scope.py`; no YAML parser is a dependency.
"""

from __future__ import annotations

import re
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parent.parent

PAGES = (REPO_ROOT / ".github" / "workflows" / "pages.yml").read_text(encoding="utf-8")
PROJECT_SYNC = (REPO_ROOT / ".github" / "workflows" / "project-sync.yml").read_text(
    encoding="utf-8"
)

_MAIN = "github.ref == 'refs/heads/main'"


def _job(workflow: str, name: str) -> str:
    """The block of job `name`: its key line through the line before the next job's key."""
    jobs = workflow[workflow.index("\njobs:\n") :]
    start = re.search(rf"^  {re.escape(name)}:\n", jobs, re.MULTILINE)
    assert start is not None, f"no job {name!r}"
    following = re.search(r"^  [\w-]+:\n", jobs[start.end() :], re.MULTILINE)
    end = start.end() + following.start() if following else len(jobs)
    return jobs[start.start() : end]


def _job_if(block: str) -> str:
    """The job-level `if:` of a job block (indented four spaces), or an empty string."""
    found = re.search(r"^    if: (.+)$", block, re.MULTILINE)
    return found.group(1) if found else ""


def _step(block: str, marker: str) -> str:
    """The step of `block` that contains `marker`, from its `- ` line to the next step's."""
    at = block.index(marker)
    start = block.rindex("\n      - ", 0, at)
    following = block.find("\n      - ", at)
    return block[start : following if following != -1 else len(block)]


def _step_if(step: str) -> str:
    """The step-level `if:` (indented eight spaces), or an empty string."""
    found = re.search(r"^        if: (.+)$", step, re.MULTILINE)
    return found.group(1) if found else ""


def test_project_sync_secret_job_runs_only_on_main() -> None:
    sync = _job(PROJECT_SYNC, "sync")
    assert _job_if(sync) == _MAIN, "project-sync's secret job is guarded to main"
    assert "GH_TOKEN: ${{ secrets.PROJECT_TOKEN }}" in sync


def test_pages_r2_staging_steps_run_only_on_main() -> None:
    build = _job(PAGES, "build")
    for name in ("Stage the PLAYONE kit", "Stage the community film scripts"):
        step = _step(build, name)
        condition = _step_if(step)
        assert "github.event_name != 'pull_request'" in condition, name
        assert _MAIN in condition, name
        assert "secrets.R2_ACCOUNT_ID" in step, name


def test_pages_pace_token_is_main_only() -> None:
    build = _job(PAGES, "build")
    line = re.search(r"^\s*SITE_PACE_TOKEN: (.+)$", build, re.MULTILINE)
    assert line is not None, "build sets SITE_PACE_TOKEN"
    assert "github.event_name != 'pull_request'" in line.group(1)
    assert _MAIN in line.group(1)


def test_pages_check_films_job_runs_only_on_main() -> None:
    check = _job(PAGES, "check-films")
    assert _job_if(check) == _MAIN, "check-films's R2 job is guarded to main"
    assert "secrets.R2_ACCOUNT_ID" in check
