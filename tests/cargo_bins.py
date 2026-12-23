"""The workspace's binaries for tests that run one."""

from __future__ import annotations

import functools
import json
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


@functools.cache
def cargo_test_binary(name: str) -> Path:
    """Build the binary *name* as ``mise run test-rust`` does and return its path.

    ``--test it`` turns on the dev-dependencies' features, so cargo reuses the gate's test
    build; a release build of the same crates costs minutes of CPU beside the other lanes.
    """
    done = subprocess.run(  # noqa: S603 - fixed cargo arguments and a binary name
        [  # noqa: S607 - cargo from PATH, as the gate's tasks use it
            "cargo",
            "build",
            "--profile",
            "test",
            "--locked",
            "--workspace",
            "--all-features",
            "--bin",
            name,
            "--test",
            "it",
            "--message-format=json-render-diagnostics",
        ],
        cwd=ROOT,
        stdout=subprocess.PIPE,
        text=True,
        check=True,
    )
    for line in done.stdout.splitlines():
        message = json.loads(line) if line.startswith("{") else {}
        target = message.get("target", {})
        executable = message.get("executable")
        if executable and target.get("name") == name and target.get("kind") == ["bin"]:
            return Path(executable)
    msg = f"cargo built no binary named {name}"
    raise RuntimeError(msg)
