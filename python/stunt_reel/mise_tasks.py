"""The repository's mise tasks, as mise reports them."""

from __future__ import annotations

import functools
import json
import os
import shutil
import subprocess
from pathlib import Path
from typing import TYPE_CHECKING, Any

from stunt_reel.dataroot import REPO_ROOT

if TYPE_CHECKING:
    from collections.abc import Mapping

#: The settings of a task a ``[tasks]`` table would hold, as ``mise tasks ls --json`` names them.
_KEYS = ("aliases", "description", "tags", "depends", "hide", "quiet", "run", "env")


def _table(task: Mapping[str, Any]) -> dict[str, Any]:
    """*task* shaped like its TOML table: empty settings absent, ``env`` a dict."""
    table = {key: task[key] for key in _KEYS if task.get(key)}
    if "env" in table:
        table["env"] = dict(entry.split("=", 1) for entry in table["env"])
    if len(table.get("run", ())) == 1:
        table["run"] = table["run"][0]
    return table


@functools.cache
def load(root: Path = REPO_ROOT) -> dict[str, dict[str, Any]]:
    """Every task *root*'s own files define, hidden ones included, by name.

    Each is shaped like its TOML table, with a one-item ``run`` as a string; mise reports no
    ``run_windows`` or ``dir`` template, so neither is here.
    Templates stay unrendered. Cached: callers must not change the result.
    """
    mise = shutil.which("mise")
    if mise is None:
        msg = "mise is not on PATH; the task list comes from `mise tasks ls`"
        raise RuntimeError(msg)
    # The ceiling keeps a worktree nested in the primary checkout from listing the primary's tasks.
    env = dict(
        os.environ,
        MISE_CEILING_PATHS=str(root.parent),
        MISE_TRUSTED_CONFIG_PATHS=str(root),
    )
    listed = subprocess.run(  # noqa: S603 - the resolved mise, with fixed arguments
        [mise, "tasks", "ls", "--hidden", "--json"],
        cwd=root,
        env=env,
        check=True,
        capture_output=True,
        encoding="utf-8",
    )
    # A task from the user's global config is not the repository's.
    return {
        task["name"]: _table(task)
        for task in json.loads(listed.stdout)
        if Path(task["source"]).resolve().is_relative_to(root.resolve())
    }
