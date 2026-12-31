"""Run the Rust tests, with stunt-render's ``gpu`` binary split across child processes.

``GPU_TEST_LOCK`` runs one GPU test at a time per process, so a single ``gpu`` process leaves
most of a CI runner's cores idle. This script builds the binary once, lists its tests, deals them
round-robin into ``STUNT_GPU_SHARDS`` disjoint ``--exact`` sets (default 3, or 1 for a whole run
on Linux under 24 GB of memory or on Windows outside CI), and runs those as child processes beside
``cargo test --workspace``, which skips ``gpu`` (``test = false`` in
``crates/stunt-render/Cargo.toml``). Dealing from the listed names puts every test, a new
module's included, in exactly one shard. See issue #1775 and ADR 0016.

``STUNT_GPU_PART=k/n`` splits the run across *n* machines (CI jobs, issue #1898): the sorted
names are first dealt into *n* parts, and only part *k* is sharded here, without
``cargo test --workspace``; ``0/n`` runs only ``cargo test --workspace``. Unset, it runs both
in full.

With arguments (``mise run test-rust -- -p stunt-core``) it runs one ``cargo test --all-features``
with them instead, ``--workspace`` added unless they name a package; ``gpu`` then runs only
when they name it (``--test gpu``).

Usage: ``python python/scripts/test_rust.py [cargo test arguments]`` (run by ``mise run test-rust``).
"""

from __future__ import annotations

import json
import os
import subprocess
import sys
import time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Mapping, Sequence

SHARDS_ENV = "STUNT_GPU_SHARDS"
PART_ENV = "STUNT_GPU_PART"
DEFAULT_SHARDS = 3
# The gpu binary's memory grew as it ran: all its tests in one process peaked at 9 GiB on lavapipe
# before #3096 keyed the pipeline sets on what they depend on, and at about 3 GiB since. Three
# processes beside the gate's other lanes ran a 16 GB machine out of memory, so one shard stays
# the default under this limit until three are measured again beside those lanes.
SHARDING_MIN_KIB = 24 * 1024 * 1024
CARGO = ["cargo", "test", "--locked", "--workspace", "--all-features"]
PACKAGE_DIR = Path("crates") / "stunt-render"


def default_shards(
    meminfo: Path = Path("/proc/meminfo"),
    env: Mapping[str, str] = os.environ,
    platform: str | None = None,
) -> int:
    """The ``gpu`` process count of a whole run that ``STUNT_GPU_SHARDS`` leaves unset.

    1 on ``win32`` with ``CI`` unset, ``false`` or ``0``, or where *meminfo* reports under
    ``SHARDING_MIN_KIB`` in all; else ``DEFAULT_SHARDS``.
    """
    if (platform or sys.platform) == "win32" and env.get("CI", "").strip().lower() in {
        "",
        "false",
        "0",
    }:
        return 1
    try:
        text = meminfo.read_text(encoding="ascii")
    except OSError:
        return DEFAULT_SHARDS
    total = next(
        (line.split()[1] for line in text.splitlines() if line.startswith("MemTotal:")), ""
    )
    return 1 if total.isdigit() and int(total) < SHARDING_MIN_KIB else DEFAULT_SHARDS


def shard_count(env: dict[str, str] | os._Environ[str], default: int = DEFAULT_SHARDS) -> int:
    """The number of ``gpu`` processes ``STUNT_GPU_SHARDS`` asks for, else *default*; at least 1."""
    raw = env.get(SHARDS_ENV, "").strip()
    if not raw:
        return default
    try:
        return max(1, int(raw))
    except ValueError:
        raise SystemExit(f"{SHARDS_ENV}={raw!r} is not a whole number") from None


def gpu_part(env: dict[str, str] | os._Environ[str]) -> tuple[int, int] | None:
    """The ``(k, n)`` that ``STUNT_GPU_PART=k/n`` names, ``0 <= k <= n``; ``None`` when unset."""
    raw = env.get(PART_ENV, "").strip()
    if not raw:
        return None
    k, sep, n = raw.partition("/")
    try:
        part, parts = int(k), int(n)
    except ValueError:
        part = parts = -1
    if not sep or parts < 1 or not 0 <= part <= parts:
        raise SystemExit(f"{PART_ENV}={raw!r} is not k/n with 0 <= k <= n and n >= 1")
    return part, parts


def deal(names: Sequence[str], shards: int) -> list[list[str]]:
    """Deal the sorted *names* round-robin into *shards* lists, dropping empty ones.

    Sorting groups a module's tests, so dealing spreads each module, slow ``modern`` included,
    across every shard.
    """
    hands: list[list[str]] = [[] for _ in range(shards)]
    for index, name in enumerate(sorted(names)):
        hands[index % shards].append(name)
    return [hand for hand in hands if hand]


def parse_list(output: str) -> list[str]:
    """The test names in a libtest ``--list --format terse`` output."""
    return [line.removesuffix(": test") for line in output.splitlines() if line.endswith(": test")]


def gpu_executable() -> Path:
    """Build the ``gpu`` test binary and return its path."""
    proc = subprocess.run(  # noqa: S603 - fixed cargo arguments
        [*CARGO, "--test", "gpu", "--no-run", "--message-format=json-render-diagnostics"],
        stdout=subprocess.PIPE,
        text=True,
        check=False,
    )
    if proc.returncode != 0:
        raise SystemExit(proc.returncode)
    for line in proc.stdout.splitlines():
        message = json.loads(line) if line.startswith("{") else {}
        target = message.get("target", {})
        if message.get("executable") and target.get("name") == "gpu":
            return Path(message["executable"])
    raise SystemExit("cargo built no `gpu` test executable")


def _phase(name: str, origin: float, started: float, ended: float) -> str:
    """One timing line: *name*'s start and end, in seconds after *origin*."""
    return (
        f"[test-rust] phase {name}: start {started - origin:.1f}s end {ended - origin:.1f}s "
        f"({ended - started:.1f}s)"
    )


def _run(
    argv: Sequence[str], cwd: Path | None, env: dict[str, str]
) -> tuple[int, str, float, float]:
    """Run one job; return its exit code, output, and ``time.monotonic`` start and end."""
    started = time.monotonic()
    proc = subprocess.run(  # noqa: S603 - cargo or the built test binary
        list(argv),
        cwd=cwd,
        env=env,
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
        text=True,
        errors="replace",
        check=False,
    )
    return proc.returncode, proc.stdout, started, time.monotonic()


def passthrough(args: Sequence[str]) -> list[str]:
    """The single ``cargo test`` command that runs with the caller's *args*."""
    names_package = any(a in {"-p", "--package"} or a.startswith("--package=") for a in args)
    scope = [] if names_package else ["--workspace"]
    return ["cargo", "test", "--locked", *scope, "--all-features", *args]


def main(argv: Sequence[str] | None = None) -> int:
    args = list(sys.argv[1:] if argv is None else argv)
    if args:
        return subprocess.run(passthrough(args), check=False).returncode  # noqa: S603
    split = gpu_part(os.environ)
    # A part of a split run has its machine to itself, as CI's GPU lanes do.
    shards = shard_count(os.environ, default_shards() if split is None else DEFAULT_SHARDS)
    run_workspace = split is None or split[0] == 0
    origin = time.monotonic()
    # Build both halves before running either, so no test runs beside a compile.
    executable = None
    if split is None or split[0]:
        executable = gpu_executable()
        print(_phase("gpu prebuild", origin, origin, time.monotonic()), flush=True)
    if run_workspace:
        started = time.monotonic()
        built = subprocess.run([*CARGO, "--no-run"], check=False)  # noqa: S603 - fixed arguments
        print(_phase("workspace prebuild", origin, started, time.monotonic()), flush=True)
        if built.returncode != 0:
            return built.returncode
    hands: list[list[str]] = []
    if executable is not None:
        started = time.monotonic()
        listed = subprocess.run(  # noqa: S603 - the binary cargo just built
            [str(executable), "--list", "--format", "terse"],
            capture_output=True,
            text=True,
            check=True,
        )
        print(_phase("gpu test listing", origin, started, time.monotonic()), flush=True)
        names = parse_list(listed.stdout)
        if not names:
            print("[test-rust] the gpu binary listed no tests", flush=True)
            return 1
        if split is not None:
            part, parts = split
            dealt = deal(names, parts)
            names = dealt[part - 1] if part <= len(dealt) else []
        hands = deal(names, shards)
    where = "" if split is None else f"part {split[0]}/{split[1]} "
    # cargo runs an integration test from its package directory with this variable set.
    package = PACKAGE_DIR.resolve()
    gpu_env = {**os.environ, "CARGO_MANIFEST_DIR": str(package)}
    jobs: list[tuple[str, list[str], Path | None, dict[str, str]]] = []
    if run_workspace:
        jobs.append(("cargo test --workspace (gpu excluded)", CARGO, None, dict(os.environ)))
    jobs += [
        (
            f"gpu {where}shard {i + 1}/{len(hands)} ({len(hand)} tests)",
            [str(executable), "--exact", *hand],  # hands is empty without an executable
            package,
            gpu_env,
        )
        for i, hand in enumerate(hands)
    ]
    with ThreadPoolExecutor(max_workers=max(1, len(jobs))) as pool:
        results = list(pool.map(lambda job: _run(job[1], job[2], job[3]), jobs))
    summary = [
        f"[test-rust] {label:<48} {'ok' if code == 0 else 'FAIL'} ({ended - started:.0f}s)"
        for (label, *_), (code, _, started, ended) in zip(jobs, results, strict=True)
    ]
    summary += [
        _phase(label, origin, started, ended)
        for (label, *_), (_, _, started, ended) in zip(jobs, results, strict=True)
    ]
    if results:
        first = min(started for _, _, started, _ in results)
        last = max(ended for _, _, _, ended in results)
        summary.append(_phase("concurrent tests", origin, first, last))
    summary.append(_phase("total", origin, origin, time.monotonic()))
    print("\n".join(summary), flush=True)
    # The gate shows a passing step's output only in target/check.log; CI's summary keeps the times.
    if step_summary := os.environ.get("GITHUB_STEP_SUMMARY"):
        with Path(step_summary).open("a", encoding="utf-8") as out:
            out.write("```\n" + "\n".join(summary) + "\n```\n")
    # Failing jobs print last, so the gate's tail of this step shows a failure.
    ordered = sorted(zip(jobs, results, strict=True), key=lambda pair: pair[1][0] != 0)
    for (label, *_), (code, output, started, ended) in ordered:
        print(f"\n===== {label}: exit {code} in {ended - started:.0f}s =====", flush=True)
        print(output, end="", flush=True)
    failed = any(code != 0 for code, *_ in results)
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
