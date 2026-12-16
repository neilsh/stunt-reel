"""Every GitHub Actions workflow pins each `uses:` reference to a full commit SHA (#2602).

Renovate keeps the pins and their release comments current, but an added or hand-edited tag
like `@v4` would otherwise pass the gate. The workflow files are read as text, as
`tests/test_ci_scope.py` reads them: no YAML parser is a dependency.
"""

from __future__ import annotations

import re
from pathlib import Path

import pytest

REPO_ROOT = Path(__file__).resolve().parent.parent
WORKFLOWS_DIR = REPO_ROOT / ".github" / "workflows"

#: A `uses:` key after the start of a block line or a flow delimiter (`{`, `,` or `[`),
#: quoted or bare, with the reference in the `value` group and stopped by `}`, `,` or `]`.
_USES = re.compile(
    r"(?:^|[{,\[])\s*(?:-\s+)?(?:[\"']uses[\"']|uses)\s*:\s*(?P<value>[^}\],]+?)\s*(?=[}\],]|$)"
)

#: An action reference ending at `@` in exactly 40 lowercase hexadecimal characters.
_PINNED = re.compile(r"^[^@\s]+@[0-9a-f]{40}$")


def _unpinned_uses(relative: str, text: str) -> list[str]:
    """Each active `uses:` line of *text* not pinned to a SHA, as `relative:line` findings."""
    findings: list[str] = []
    for number, line in enumerate(text.splitlines(), start=1):
        if line.lstrip().startswith("#"):
            continue
        # Drop a trailing YAML comment (`# v4.2.0`) before checking references themselves.
        code = re.split(r"\s+#", line, maxsplit=1)[0]
        for match in _USES.finditer(code):
            value = match.group("value").strip()
            if len(value) >= 2 and value[0] == value[-1] and value[0] in "\"'":
                value = value[1:-1]
            if not _PINNED.fullmatch(value):
                findings.append(
                    f"{relative}:{number}: action reference {value!r} is not pinned to a "
                    "40-character lowercase commit SHA"
                )
    return findings


def _workflow_files() -> list[Path]:
    """Every YAML workflow file under `.github/workflows/`."""
    return sorted(
        path
        for path in WORKFLOWS_DIR.rglob("*")
        if path.is_file() and path.suffix in {".yml", ".yaml"}
    )


def test_every_workflow_action_is_pinned_to_a_commit_sha() -> None:
    files = _workflow_files()
    assert files, "no workflow files found under .github/workflows"
    findings = [
        finding
        for path in files
        for finding in _unpinned_uses(
            path.relative_to(REPO_ROOT).as_posix(), path.read_text(encoding="utf-8")
        )
    ]
    assert not findings, "unpinned action references:\n" + "\n".join(findings)


def test_the_pin_check_reports_an_unpinned_fixture_with_file_and_line(tmp_path: Path) -> None:
    fixture = tmp_path / "fixture.yml"
    fixture.write_text(
        "name: Fixture\non: push\njobs:\n  build:\n    steps:\n      - uses: some/action@v1\n",
        encoding="utf-8",
    )
    findings = _unpinned_uses(fixture.name, fixture.read_text(encoding="utf-8"))
    expected = (
        f"{fixture.name}:6: action reference 'some/action@v1' is not pinned to a "
        "40-character lowercase commit SHA"
    )
    assert findings == [expected]


@pytest.mark.parametrize(
    "reference",
    [
        "some/action@v1",
        "some/action@main",
        "some/action@3D3C42E5AAC5BA805825DA76410C181273BA90B1",
        "some/action@3d3c42e5aac5ba805825da76410c181273ba90b",
        "some/action@3d3c42e5aac5ba805825da76410c181273ba90b10",
        "some/action",
    ],
)
@pytest.mark.parametrize(
    "template",
    [
        "      - uses: {reference}",
        '      "uses": {reference}',
        "      'uses': {reference}",
        "      steps: [{uses: {reference}}]",
    ],
)
def test_a_reference_without_a_full_lowercase_sha_is_rejected(
    reference: str, template: str
) -> None:
    findings = _unpinned_uses("fixture.yml", template.replace("{reference}", reference) + "\n")
    assert len(findings) == 1
    assert f"fixture.yml:1: action reference {reference!r}" in findings[0]


def test_commented_lines_and_trailing_comments_are_ignored() -> None:
    text = (
        "jobs:\n"
        "  build:\n"
        "    steps:\n"
        "      # uses: actions/setup-example@v1\n"
        "      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1\n"
        '      - uses: "actions/cache@55cc8345863c7cc4c66a329aec7e433d2d1c52a9"\n'
        '      - "uses": actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # quoted\n'
        "      - 'uses': actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # single\n"
        "      steps: [{uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1}] # flow\n"
    )
    assert _unpinned_uses("workflow.yml", text) == []
