"""Which files are evergreen docs and the byte budget each may reach.

`mise run doc-health` reports a file over its budget and `mise run pr-lint` notes a branch that
grows one, so the two agree on which files count and what their budgets are.
"""

from __future__ import annotations

from pathlib import PurePosixPath

__all__ = ["EVERGREEN", "EXEMPT", "SIZE_BUDGETS", "is_evergreen", "size_budget"]

#: Byte budget of an evergreen file, by its repo-relative prefix, longest first: a research
#: note may reach 32 KiB, a docs page and everything else 20 KiB.
SIZE_BUDGETS: tuple[tuple[str, int], ...] = (
    ("research/", 32_768),
    ("docs/", 20_480),
    ("", 20_480),
)
EVERGREEN = ("research/**/*.md", "docs/*.md", "docs/agents/*.md", "docs/howto/*.md", "AGENTS.md")
EXEMPT = ("research/MAP.md", "research/formats/sod-opcode-coverage.md", "docs/adr/**")


def size_budget(relative: str) -> int:
    """The byte budget for the evergreen file at repo path *relative*."""
    return next(budget for prefix, budget in SIZE_BUDGETS if relative.startswith(prefix))


def is_evergreen(relative: str) -> bool:
    """Whether the repo path *relative*, ``/``-separated, is an evergreen file with a budget."""
    path = PurePosixPath(relative)
    return any(path.full_match(pattern) for pattern in EVERGREEN) and not any(
        path.full_match(pattern) for pattern in EXEMPT
    )
