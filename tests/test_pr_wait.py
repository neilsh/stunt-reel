"""`pr_wait` polls pull requests through a fake reader and clock; nothing here calls gh or sleeps."""

from __future__ import annotations

import sys
from pathlib import Path
from typing import Any

import pytest

from stunt_reel import merge_bar, pr_threads

SCRIPTS_DIR = Path(__file__).resolve().parent.parent / "python" / "scripts"
if str(SCRIPTS_DIR) not in sys.path:
    sys.path.insert(0, str(SCRIPTS_DIR))

import pr_wait as cli  # noqa: E402

HEAD = "8fe16b8c9d9208416e2a964b7a74ac167bc6ad5d"
HEAD2 = "1234567c9d9208416e2a964b7a74ac167bc6ad5d"


def _pull(
    *,
    head: str = HEAD,
    draft: bool = False,
    state: str = "OPEN",
    checks: list[tuple[str, str]] | None = None,
) -> merge_bar.Pull:
    return merge_bar.Pull(
        head=head,
        base="main",
        draft=draft,
        state=state,
        body="",
        checks=[("Scope", "ok")] if checks is None else checks,
    )


class _Clock:
    """A monotonic clock a fake sleep advances; the sleeps are recorded."""

    def __init__(self) -> None:
        self.t = 0.0
        self.sleeps: list[float] = []

    def now(self) -> float:
        return self.t

    def sleep(self, seconds: float) -> None:
        self.sleeps.append(seconds)
        self.t += seconds


class _Reader:
    """Scripted outcomes per pull request; the last outcome repeats."""

    def __init__(self, script: dict[int, list[Any]]) -> None:
        self.script = {number: list(outcomes) for number, outcomes in script.items()}
        self.calls: list[int] = []

    def __call__(self, number: int) -> merge_bar.Pull | None:
        self.calls.append(number)
        outcomes = self.script[number]
        outcome = outcomes.pop(0) if len(outcomes) > 1 else outcomes[0]
        if isinstance(outcome, BaseException):
            raise outcome
        assert isinstance(outcome, (merge_bar.Pull, type(None)))
        return outcome


def _wait(
    capsys: pytest.CaptureFixture[str],
    script: dict[int, list[Any]],
    argv: list[str],
    clock: _Clock | None = None,
) -> tuple[int, str, str, _Reader, _Clock]:
    reader = _Reader(script)
    clock = clock or _Clock()
    code = cli.main(argv, read=reader, now=clock.now, sleep=clock.sleep)
    captured = capsys.readouterr()
    return code, captured.out, captured.err, reader, clock


PENDING = _pull(checks=[("Scope", "pending")])
OK = _pull(checks=[("Scope", "ok")])


def test_two_prs_pending_to_success_prints_only_transitions(
    capsys: pytest.CaptureFixture[str],
) -> None:
    code, out, _err, reader, _clock = _wait(
        capsys,
        {1: [PENDING, PENDING, OK], 2: [PENDING, OK]},
        ["1", "2"],
    )
    assert code == 0
    lines = out.splitlines()
    # One initial line per PR, one transition per change (the unchanged poll prints
    # nothing), one final line per PR, then the result.
    assert lines[-1] == "PASS"
    assert len(lines) == 7
    assert sum(" open pending:" in line for line in lines if line.startswith("#1 ")) == 1
    # A settled PR is never polled again.
    assert reader.calls.count(2) == 2
    assert reader.calls.count(1) == 3


def test_a_failed_check_exits_1_and_names_the_failed_checks(
    capsys: pytest.CaptureFixture[str],
) -> None:
    failed = _pull(checks=[("Scope", "ok"), ("Quality gate", "failed")])
    code, out, _err, _reader, _clock = _wait(capsys, {9: [failed]}, ["9"])
    assert code == 1
    assert "1 failed (Quality gate)" in out
    assert out.splitlines()[-1] == "FAIL"


def test_an_empty_rollup_is_pending_then_can_succeed(capsys: pytest.CaptureFixture[str]) -> None:
    empty = _pull(checks=[])
    code, out, _err, _reader, _clock = _wait(capsys, {9: [empty, OK]}, ["9"])
    assert code == 0
    assert "no checks yet" in out
    assert out.splitlines()[-1] == "PASS"


def test_an_empty_rollup_at_the_deadline_times_out_naming_no_checks_yet(
    capsys: pytest.CaptureFixture[str],
) -> None:
    code, out, _err, _reader, clock = _wait(
        capsys, {9: [_pull(checks=[])]}, ["9", "--interval", "10", "--timeout", "15"]
    )
    assert code == 1
    assert "no checks yet" in out
    assert out.splitlines()[-1] == "TIMEOUT"
    assert clock.t == 15


def test_a_head_change_resets_the_pr_and_discards_the_old_failure(
    capsys: pytest.CaptureFixture[str],
) -> None:
    old = _pull(checks=[("Scope", "failed"), ("Windows smoke", "pending")])
    new = _pull(head=HEAD2, checks=[("Scope", "ok")])
    code, out, _err, _reader, _clock = _wait(capsys, {9: [old, new]}, ["9"])
    assert code == 0
    assert f"#{9} {HEAD2[:7]}" in out
    assert out.splitlines()[-2].startswith(f"#9 {HEAD2[:7]}")
    assert " 0 failed" in out.splitlines()[-2]
    assert out.splitlines()[-1] == "PASS"


def test_a_draft_pr_is_watched_and_draft_plus_all_ok_passes(
    capsys: pytest.CaptureFixture[str],
) -> None:
    draft_pending = _pull(draft=True, checks=[("Scope", "pending")])
    draft_ok = _pull(draft=True)
    code, out, _err, _reader, _clock = _wait(capsys, {9: [draft_pending, draft_ok]}, ["9"])
    assert code == 0
    assert "draft" in out
    assert out.splitlines()[-1] == "PASS"


def test_a_closed_unmerged_pr_exits_1(capsys: pytest.CaptureFixture[str]) -> None:
    closed = _pull(state="CLOSED")
    code, out, _err, _reader, _clock = _wait(capsys, {9: [closed]}, ["9"])
    assert code == 1
    assert "closed" in out
    assert out.splitlines()[-1] == "FAIL"


def test_a_merged_pr_is_terminal_and_not_repolled_while_a_sibling_is_waited_on(
    capsys: pytest.CaptureFixture[str],
) -> None:
    merged = _pull(state="MERGED")
    code, out, _err, reader, _clock = _wait(capsys, {1: [merged], 2: [PENDING, OK]}, ["1", "2"])
    assert code == 0
    assert reader.calls.count(1) == 1
    assert "merged" in out
    assert out.splitlines()[-1] == "PASS"


def test_failed_with_pending_still_pending_and_empty_is_pending() -> None:
    assert cli.summarize(_pull(checks=[("a", "failed"), ("b", "pending")])) == "pending"
    assert cli.summarize(_pull(checks=[("a", "failed")])) == "fail"
    assert cli.summarize(_pull(checks=[])) == "pending"
    assert cli.summarize(_pull(checks=[("a", "ok")])) == "pass"


def _graphql_pull(monkeypatch: pytest.MonkeyPatch, rollup: list[dict[str, Any]]) -> merge_bar.Pull:
    view = {
        "headRefOid": HEAD,
        "baseRefName": "main",
        "isDraft": False,
        "state": "OPEN",
        "body": "",
        "comments": [],
        "statusCheckRollup": rollup,
    }
    monkeypatch.setattr(pr_threads, "_gh", lambda *_a, **_k: view)
    pull = merge_bar.graphql_pull(9)
    assert pull is not None
    return pull


def test_skipped_and_neutral_checks_count_ok_through_merge_bar_mapping(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    pull = _graphql_pull(
        monkeypatch,
        [
            {"__typename": "CheckRun", "name": "a", "status": "COMPLETED", "conclusion": "SKIPPED"},
            {"__typename": "CheckRun", "name": "b", "status": "COMPLETED", "conclusion": "NEUTRAL"},
        ],
    )
    assert pull.checks == [("a", "ok"), ("b", "ok")]
    assert cli.summarize(pull) == "pass"
    assert "2 ok" in cli.format_line(9, pull)


def test_a_cancelled_run_superseded_by_a_newer_passing_rerun_counts_ok(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    runs = [
        {
            "__typename": "CheckRun",
            "name": "PR title",
            "status": "COMPLETED",
            "conclusion": "CANCELLED",
            "startedAt": "2026-11-20T20:52:55Z",
        },
        {
            "__typename": "CheckRun",
            "name": "PR title",
            "status": "COMPLETED",
            "conclusion": "SUCCESS",
            "startedAt": "2026-11-20T20:52:57Z",
        },
    ]
    pull = _graphql_pull(monkeypatch, runs)
    assert pull.checks == [("PR title", "ok")]
    assert cli.summarize(pull) == "pass"


def test_a_newer_failure_still_fails(monkeypatch: pytest.MonkeyPatch) -> None:
    runs = [
        {
            "__typename": "CheckRun",
            "name": "PR title",
            "status": "COMPLETED",
            "conclusion": "SUCCESS",
            "startedAt": "2026-11-20T20:52:55Z",
        },
        {
            "__typename": "CheckRun",
            "name": "PR title",
            "status": "COMPLETED",
            "conclusion": "FAILURE",
            "startedAt": "2026-11-20T20:52:57Z",
        },
    ]
    pull = _graphql_pull(monkeypatch, runs)
    assert pull.checks == [("PR title", "failed")]
    assert cli.summarize(pull) == "fail"


def test_transient_errors_then_success_reset_the_counter(
    capsys: pytest.CaptureFixture[str],
) -> None:
    err = pr_threads.GhError("no network")
    script = {9: [err, err, PENDING, err, err, OK]}
    code, out, _err, _reader, _clock = _wait(capsys, script, ["9"])
    assert code == 0
    assert out.splitlines()[-1] == "PASS"


def test_three_consecutive_read_errors_exit_2(
    capsys: pytest.CaptureFixture[str],
) -> None:
    err = pr_threads.GhError("no network")
    code, out, _err, _reader, _clock = _wait(capsys, {9: [err, err, err, OK]}, ["9"])
    assert code == 2
    assert "pr-wait: #9: no network" in _err
    assert "PASS" not in out


def test_an_absent_pr_exits_2(capsys: pytest.CaptureFixture[str]) -> None:
    code, _out, _err, _reader, _clock = _wait(capsys, {9: [None]}, ["9"])
    assert code == 2
    assert "pr-wait:" in _err
    assert "9" in _err


def test_os_errors_count_towards_the_transient_error_bound(
    capsys: pytest.CaptureFixture[str],
) -> None:
    err = OSError("gh not found")
    code, _out, _err, _reader, _clock = _wait(capsys, {9: [err, err, err]}, ["9"])
    assert code == 2
    assert "pr-wait: #9: gh not found" in _err


def test_the_sleep_sees_the_default_and_an_overridden_interval(
    capsys: pytest.CaptureFixture[str],
) -> None:
    _code, _out, _err, _reader, clock = _wait(capsys, {9: [PENDING, OK]}, ["9"])
    assert clock.sleeps == [10]
    _code, _out, _err, _reader, clock = _wait(capsys, {9: [PENDING, OK]}, ["9", "--interval", "3"])
    assert clock.sleeps == [3]


@pytest.mark.parametrize(
    "argv",
    [
        ["9", "--interval", "0"],
        ["9", "--timeout", "0"],
        ["9", "--timeout", "-1"],
        ["9", "--interval", "nan"],
        ["9", "--interval", "inf"],
        ["9", "--timeout", "nan"],
        ["9", "--timeout", "inf"],
    ],
)
def test_non_positive_or_nonfinite_interval_or_timeout_is_rejected(argv: list[str]) -> None:
    with pytest.raises(SystemExit) as exc:
        cli.main(argv, read=_Reader({9: [OK]}), now=_Clock().now, sleep=lambda _s: None)
    assert exc.value.code == 2


def test_a_repo_resolution_failure_exits_2_before_polling(
    monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    def gh(*_a: str, **_k: Any) -> Any:
        raise pr_threads.GhError("no network")

    monkeypatch.setattr(pr_threads, "_gh", gh)
    assert cli.main(["9"], now=_Clock().now, sleep=lambda _s: None) == 2
    assert "pr-wait: no network" in capsys.readouterr().err


def test_main_uses_graphql_locally_and_rest_in_a_cloud_session(
    monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    monkeypatch.setattr(pr_threads, "_gh", lambda *_a, **_k: {"full_name": "o/r"})
    seen: list[tuple[str, int]] = []

    def graphql(number: int) -> merge_bar.Pull:
        seen.append(("graphql", number))
        return OK

    def rest(owner: str, name: str, number: int) -> merge_bar.Pull:
        seen.append(("rest", number))
        assert (owner, name) == ("o", "r")
        return OK

    monkeypatch.setattr(cli, "graphql_pull", graphql)
    monkeypatch.setattr(cli, "rest_pull", rest)
    monkeypatch.delenv("CLAUDE_CODE_REMOTE", raising=False)
    assert cli.main(["9"], now=_Clock().now, sleep=lambda _s: None) == 0
    monkeypatch.setenv("CLAUDE_CODE_REMOTE", "true")
    assert cli.main(["9"], now=_Clock().now, sleep=lambda _s: None) == 0
    assert seen == [("graphql", 9), ("rest", 9)]
    capsys.readouterr()
