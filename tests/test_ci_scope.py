"""CI scopes a pull request by the gate's own classifier (ADR 0047).

The `scope` job asks `gate.py scope` whether a pull request's changed paths are all docs, and
whether Cargo.toml's MSRV floor differs from mise.toml's rust pin. The required checks keep their
names, every dependent except the coverage jobs runs unless cancelled or `scope` succeeded and
its answer skips it (`windows-smoke` also skips manual runs), and no workflow-level path filter
can leave a required check pending. The workflow is read as text, as `tests/test_prek_hooks.py`
reads it: no YAML parser is a dependency.
"""

from __future__ import annotations

import re
from pathlib import Path

import pytest

REPO_ROOT = Path(__file__).resolve().parent.parent

CI = (REPO_ROOT / ".github" / "workflows" / "ci.yml").read_text(encoding="utf-8")

#: The skip condition, exactly: `scope` succeeded and said docs_only=true. Matching the whole
#: text, not its two halves, fails a condition that joins them with `||` or negates one alone.
_SKIP_CONDITION = "needs.scope.result == 'success' && needs.scope.outputs.docs_only == 'true'"

#: The `msrv` job's own skip: a docs-only change, or an MSRV floor mise's pin already names.
_MSRV_SKIP_CONDITION = (
    "needs.scope.result == 'success' && "
    "(needs.scope.outputs.docs_only == 'true' || needs.scope.outputs.msrv_differs == 'false')"
)


def _job(name: str) -> str:
    """The block of job `name`: its key line through the line before the next job's key."""
    jobs = CI[CI.index("\njobs:\n") :]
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


def test_the_required_check_names_are_unchanged() -> None:
    """The `main` ruleset matches required checks by display name."""
    for name in ("Quality gate (ubuntu)", "Windows smoke", "MSRV check", "Dependency policy"):
        assert len(re.findall(rf"^    name: {re.escape(name)}$", CI, re.MULTILINE)) == 1, name


def test_scope_job_reads_the_pull_request_diff() -> None:
    scope = _job("scope")
    assert _job_if(scope) == "github.event_name == 'pull_request'"
    for needle in (
        "fetch-depth: 0",
        'git merge-base HEAD "origin/$BASE_REF"',
        "git diff --name-only --no-renames -z",
        "--changed-paths-file",
        "--cargo-toml",
        "--mise-toml",
        "$GITHUB_OUTPUT",
        "docs_only: ${{ steps.scope.outputs.docs_only }}",
        "msrv_differs: ${{ steps.scope.outputs.msrv_differs }}",
    ):
        assert needle in scope, needle


def test_scope_runs_the_base_classifiers_copy_not_the_pull_requests() -> None:
    """#2656: the classifier is loaded from the immutable base revision, and the pull request
    supplies only data (changed paths and manifests), never the code that classifies them."""
    scope = _job("scope")
    assert "ref: ${{ github.event.pull_request.base.sha }}" in scope
    assert "path: .trusted-base" in scope
    assert "python3 .trusted-base/python/scripts/gate.py scope" in scope
    assert "out=$(python3 python/scripts/gate.py" not in scope
    # The data step precedes the trusted checkout, so .trusted-base is never a changed path.
    assert scope.index("Compute the changed paths as data") < scope.index("path: .trusted-base")
    # A tracked .trusted-base from the head checkout is cleared before the trusted
    # checkout, so nothing the pull request planted survives into the trusted tree.
    assert scope.index("rm -rf .trusted-base") < scope.index("path: .trusted-base")
    assert scope.count("persist-credentials: false") == 2


def test_scope_calls_only_the_base_data_interface() -> None:
    """#2749: the base copy carries the data flags since #2656, so no interface probe or
    older-CLI fallback remains."""
    scope = _job("scope")
    assert "scope --help" not in scope
    assert "scope --base" not in scope
    assert "info/exclude" not in scope
    assert "help=$(" not in scope
    assert (
        scope.count("python3 .trusted-base/python/scripts/gate.py scope --changed-paths-file") == 1
    )


def test_the_scope_job_runs_without_a_toolchain_install() -> None:
    """`scope` reads git and the classifier, so the runner's own python3 runs it (ADR 0047)."""
    scope = _job("scope")
    for absent in ("jdx/mise-action@", "install_args:", "MISE_AUTO_INSTALL", "mise exec"):
        assert absent not in scope, absent
    assert "python3 .trusted-base/python/scripts/gate.py scope" in scope


def test_scope_accepts_only_its_two_lines_and_fails_the_job() -> None:
    """Only `docs_only` and `msrv_differs` lines reach the output; anything else fails `scope`,
    which runs every dependent."""
    scope = _job("scope")
    assert "docs_only=true | docs_only=false | msrv_differs=true | msrv_differs=false)" in scope
    assert "::error::gate.py scope printed an unexpected line" in scope
    assert "docs_only=*msrv_differs=*" in scope
    assert "fail=1" in scope
    assert "exit 1" in scope
    assert scope.count("$GITHUB_OUTPUT") == 1, "the output is written only inside the guard"


def test_every_dependent_runs_unless_scope_succeeded_and_skips_it() -> None:
    for name in ("quality", "msrv", "deny", "windows-smoke", "lint-workflows"):
        block = _job(name)
        condition = _job_if(block)
        assert re.search(r"^    needs: scope$", block, re.MULTILINE), name
        assert "!cancelled()" in condition, name
        assert "always()" not in block, name
        if name == "quality":
            assert condition in {"${{ !cancelled() }}", "!cancelled()"}, name
            continue
        if name == "msrv":
            assert condition == f"${{{{ !cancelled() && !({_MSRV_SKIP_CONDITION}) }}}}", name
            continue
        event = "github.event_name != 'workflow_dispatch' && " if name == "windows-smoke" else ""
        assert condition == f"${{{{ !cancelled() && {event}!({_SKIP_CONDITION}) }}}}", name
    assert "needs:" not in _job("windows")


def test_dependency_review_runs_only_on_pull_requests_with_pinned_action() -> None:
    """Issue #2598: dependency review runs on every pull request, with its action pinned."""
    review = _job("dependency-review")
    assert re.search(r"^    name: Dependency review$", review, re.MULTILINE), "display name"
    assert _job_if(review) == "github.event_name == 'pull_request'", "pull_request only"
    assert re.search(r"^    permissions:\n      contents: read$", review, re.MULTILINE), "perms"
    assert not re.search(r"^    needs:", review, re.MULTILINE), "no docs-only scope dependency"
    assert re.search(
        r"uses: actions/dependency-review-action@[0-9a-f]{40}(?: # v[\w.]+)?\n", review
    ), "the dependency review action is pinned to a 40-character commit SHA"
    action = _step(review, "actions/dependency-review-action@")
    assert re.search(r"^        with:\n          fail-on-severity: high$", action, re.MULTILINE), (
        "fail on high severity in the action's with block"
    )


def test_lint_workflows_job_installs_actionlint_and_runs_the_task() -> None:
    """Issue #2602: actionlint runs on pull requests and pushes, not as a required check."""
    job = _job("lint-workflows")
    assert re.search(r"^    name: Lint workflows$", job, re.MULTILINE), "display name"
    assert re.search(r"^    needs: scope$", job, re.MULTILINE), "scope dependency"
    assert re.search(r"^    timeout-minutes: \d+$", job, re.MULTILINE), "timeout"
    assert re.search(r"^    permissions:\n      contents: read$", job, re.MULTILINE), "perms"
    assert re.search(r'^      MISE_AUTO_INSTALL: "false"$', job, re.MULTILINE), "no auto install"
    mise = _step(job, "jdx/mise-action@")
    assert re.search(r"^          install_args: github:rhysd/actionlint$", mise, re.MULTILINE)
    assert "run: mise run lint-workflows" in job


def test_lint_secrets_job_runs_on_docs_only_pull_requests_too() -> None:
    """Issue #2614: the secret scan has no skip condition, and installs gitleaks alone."""
    job = _job("lint-secrets")
    assert re.search(r"^    name: Secret scan$", job, re.MULTILINE), "display name"
    assert not _job_if(job), "it runs on every event"
    assert not re.search(r"^    needs:", job, re.MULTILINE), "no docs-only scope dependency"
    assert re.search(r"^    permissions:\n      contents: read$", job, re.MULTILINE), "perms"
    assert re.search(r'^      MISE_AUTO_INSTALL: "false"$', job, re.MULTILINE), "no auto install"
    mise = _step(job, "jdx/mise-action@")
    assert re.search(r"^          install_args: github:gitleaks/gitleaks$", mise, re.MULTILINE)
    assert "run: mise run lint-secrets" in job


@pytest.mark.parametrize("name", ["quality", "windows", "deny"])
def test_every_job_running_the_deny_task_installs_cargo_deny(name: str) -> None:
    """Issue #2615: `deny` is a gate step, and these jobs set MISE_AUTO_INSTALL=false."""
    job = _job(name)
    [args] = re.findall(r"^          install_args: (.+)$", job, re.MULTILINE)
    # The docs-only branch of quality's expression runs no Rust step.
    full = args.split("||")[-1]
    assert "github:EmbarkStudios/cargo-deny" in full


def test_the_full_windows_gate_runs_only_on_manual_runs() -> None:
    """A push to main and a non-docs pull request run smoke; manual runs get the full gate."""
    assert _job_if(_job("windows")) == "github.event_name == 'workflow_dispatch'"


def test_the_required_quality_check_passes_only_when_both_halves_pass() -> None:
    """The split gate reports through one job that keeps the required check's name."""
    result = _job("quality-result")
    assert re.search(r"^    name: Quality gate \(ubuntu\)$", result, re.MULTILINE)
    assert re.search(r"^    needs: quality$", result, re.MULTILINE)
    assert _job_if(result) == "${{ !cancelled() }}"
    assert '[ "$RESULT" = success ]' in result
    lanes = re.findall(r"lane: ([\w-]+), half: (\w+)", _job("quality"))
    assert {half for _, half in lanes} == {"rust", "py"}


def test_msrv_skips_only_when_scope_succeeded_and_the_pins_agree_or_docs_only() -> None:
    """A failed or skipped `scope` leaves the output empty, so `main`'s push run still checks."""
    condition = _job_if(_job("msrv"))

    assert "needs.scope.outputs.msrv_differs == 'false'" in condition
    assert "needs.scope.outputs.docs_only == 'true'" in condition
    assert condition.startswith("${{ !cancelled() && !(needs.scope.result == 'success'")


def test_a_docs_only_quality_run_runs_check_docs_and_skips_the_full_gate() -> None:
    quality = _job("quality")
    docs_only = re.search(r"^      DOCS_ONLY: (.+)$", quality, re.MULTILINE)
    assert docs_only is not None, "quality sets DOCS_ONLY at job level"
    assert docs_only.group(1) == f"${{{{ {_SKIP_CONDITION} }}}}"
    on_docs = "if: env.DOCS_ONLY == 'true'"
    off_docs = "if: env.DOCS_ONLY != 'true'"
    assert on_docs in _step(quality, "run: mise run check-docs")
    assert off_docs in _step(quality, "run: mise run ${{ matrix.task }}\n")
    assert off_docs in _step(quality, "mesa-vulkan-drivers")
    assert off_docs in _step(quality, "actions/cache@")
    install = re.search(r"install_args: (.+)", quality)
    assert install is not None
    assert "env.DOCS_ONLY == 'true'" in install.group(1)
    docs_branch = re.search(r"env\.DOCS_ONLY == 'true' && '([^']*)'", install.group(1))
    assert docs_branch is not None
    assert "rust" not in docs_branch.group(1).split()
    assert "python" in docs_branch.group(1).split()


def test_ci_has_no_workflow_level_path_filters() -> None:
    """A workflow that never starts leaves its required checks pending, so none filters."""
    head = CI[: CI.index("\njobs:\n")]
    assert "paths:" not in head
    assert "paths-ignore:" not in head


def test_each_push_to_main_has_its_own_concurrency_group() -> None:
    """Issue #3268: GitHub cancels a group's pending run, so main runs must not share one."""
    block = CI.split("\nconcurrency:\n", 1)[1].split("\n\n", 1)[0]
    assert (
        "group: ${{ github.workflow }}-"
        "${{ github.ref == 'refs/heads/main' && github.run_id || github.ref }}" in block
    )
    assert "cancel-in-progress: ${{ github.ref != 'refs/heads/main' }}" in block
