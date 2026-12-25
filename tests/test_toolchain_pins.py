"""One owner per tool pin: mise installs, rustup resolves, the floors stay policy.

`mise.toml` and `rust-toolchain.toml` name the Rust channel twice, and one Python
version appears as a pin (`mise.toml`), a floor (`requires-python`), two targets
(`[tool.ruff]`, `[tool.mypy]`) and the interpreter uv is told to run
(`[tool.uv] python-preference`).  The "Dependency updates" section of
[docs/toolchain.md](../docs/toolchain.md) splits those into pins a bot may move, floors
it may not, and targets that follow the pin (mypy's equals it; ruff's may trail it by one minor
until the apply-ruff PR); this is what makes the split enforceable instead of aspirational.

CI reads the cargo tool and wasm-bindgen versions from `mise.toml` and `Cargo.toml`. The copies
that remain (the MSRV job, the mise release, lavapipe and LLVM, the uv floor, the Kaitai
compiler's three files) are asserted equal to the file that owns them.
"""

from __future__ import annotations

import json
import re
import shutil
import subprocess
import sys
import tomllib
from pathlib import Path
from typing import Any

import pytest

from stunt_reel import mise_tasks

REPO_ROOT = Path(__file__).resolve().parent.parent

#: Rustup spells the component `llvm-tools-preview`; mise accepts `llvm-tools`.
_LLVM_TOOLS = frozenset({"llvm-tools", "llvm-tools-preview"})


def _toml(name: str) -> dict[str, Any]:
    with (REPO_ROOT / name).open("rb") as handle:
        return tomllib.load(handle)


def _numbers(text: str) -> tuple[int, int, int]:
    """The first three integers in *text*, zero-filled: `3.11` -> `(3, 11, 0)`."""
    parts = [int(part) for part in re.findall(r"\d+", text)[:3]]
    major, minor, patch = [*parts, 0, 0, 0][:3]
    return (major, minor, patch)


def _mise_tools() -> dict[str, Any]:
    tools: dict[str, Any] = _toml("mise.toml")["tools"]
    return tools


def _pin(tool: Any) -> str:
    """A mise pin is a version string or an inline table carrying `version`."""
    value: str = str(tool["version"]) if isinstance(tool, dict) else str(tool)
    return value


def _python_pin() -> tuple[int, int, int]:
    """The Python version `mise.toml` installs."""
    return _numbers(_pin(_mise_tools()["python"]))


def _dotted(version: tuple[int, ...]) -> str:
    """A version tuple as dotted text: `(3, 12, 16)` -> `3.12.16`."""
    return ".".join(str(part) for part in version)


def _components(value: Any) -> set[str]:
    """Component names from mise's comma-separated string or rustup's list."""
    raw = value.split(",") if isinstance(value, str) else list(value)
    return {name.strip() for name in raw}


def _ruff_target(text: str) -> tuple[int, int]:
    """`py311` -> `(3, 11)`."""
    digits = text.removeprefix("py")
    return (int(digits[:-2]), int(digits[-2:]))


def _ruff_target_allowed(target: tuple[int, int], pin: tuple[int, int]) -> bool:
    """Ruff's target equals the pin, or trails it by one minor.

    An upgrade PR moves the interpreter; the PR above it moves ruff's target and fixes what
    the new target arms, so between the two ruff may sit one minor behind.  Two behind, or
    ahead of the pin, is drift.
    """
    return target[0] == pin[0] and pin[1] - 1 <= target[1] <= pin[1]


#: A JSONC string literal, a `//` comment, or a `/* */` comment: group 1 keeps strings.
_JSONC_TOKENS = re.compile(r'("(?:\\.|[^"\\])*")|//[^\n]*|/\*.*?\*/', re.DOTALL)


def _jsonc_as_json(text: str) -> str:
    """*text* as JSON: comments dropped and trailing commas removed, strings left whole.

    A `//` inside a string must survive, which matters here: the schema URL contains one.
    """
    without_comments = _JSONC_TOKENS.sub(lambda match: match.group(1) or "", text)
    return re.sub(r",(\s*[}\]])", r"\1", without_comments)


def _renovate_config() -> dict[str, Any]:
    text = (REPO_ROOT / ".github" / "renovate.jsonc").read_text(encoding="utf-8")
    raw: dict[str, Any] = json.loads(_jsonc_as_json(text))
    return raw


def test_the_rust_compiler_is_declared_once_per_role() -> None:
    mise = _mise_tools()["rust"]
    toolchain: dict[str, Any] = _toml("rust-toolchain.toml")["toolchain"]
    assert _pin(mise) == toolchain["channel"], (
        "mise.toml installs one Rust and rust-toolchain.toml resolves another; "
        "rustup would download a second toolchain on the next cargo call"
    )


def test_both_rust_declarations_provide_the_llvm_tools() -> None:
    mise = _mise_tools()["rust"]
    toolchain: dict[str, Any] = _toml("rust-toolchain.toml")["toolchain"]
    assert _components(mise["components"]) & _LLVM_TOOLS, "mise.toml's rust lost the LLVM tools"
    assert _components(toolchain["components"]) & _LLVM_TOOLS, (
        "rustup resolves the toolchain from rust-toolchain.toml, so that file must name the "
        "LLVM tools or `mise run cov-rust` breaks on a machine mise did not install"
    )


@pytest.mark.parametrize(
    ("target", "pin", "allowed"),
    [
        ((3, 14), (3, 14), True),
        ((3, 13), (3, 14), True),
        ((3, 12), (3, 14), False),
        ((3, 15), (3, 14), False),
    ],
)
def test_ruff_may_trail_the_pin_by_one_minor(
    target: tuple[int, int], pin: tuple[int, int], *, allowed: bool
) -> None:
    assert _ruff_target_allowed(target, pin) is allowed


def test_the_python_pin_satisfies_the_floor() -> None:
    pin = _python_pin()[:2]
    floor = _numbers(_toml("pyproject.toml")["project"]["requires-python"])[:2]
    assert pin >= floor, f"mise.toml pins Python {pin} below the requires-python floor {floor}"


def test_the_python_targets_follow_the_pin() -> None:
    pin = _python_pin()[:2]
    pyproject = _toml("pyproject.toml")
    ruff_target = _ruff_target(str(pyproject["tool"]["ruff"]["target-version"]))
    assert _ruff_target_allowed(ruff_target, pin), (
        f"ruff targets Python {_dotted(ruff_target)} but mise installs {_dotted(pin)}; "
        "Renovate cannot move the target, so the pin has outrun it (one minor behind is "
        "allowed between an upgrade PR and its apply-ruff PR)"
    )
    mypy_target = _numbers(str(pyproject["tool"]["mypy"]["python_version"]))[:2]
    assert mypy_target == pin, "mypy's python_version no longer matches the interpreter"


def test_the_environment_runs_the_python_pin() -> None:
    """A floor lets uv install a newer Python; the gate must run the pin exactly."""
    pin = _python_pin()
    assert sys.version_info[:3] == pin, (
        f"pytest is running on Python {_dotted(sys.version_info[:3])}, but mise.toml pins "
        f"{_dotted(pin)}. uv used an interpreter the pin does not name: run the gate through "
        "mise, then delete this checkout's environment (`.venv`, or the "
        "`venvs/<checkout>-<digest>` a worktree links to) and rerun `mise run init`"
    )


def test_there_is_no_second_python_pin() -> None:
    assert not (REPO_ROOT / ".python-version").exists(), (
        "a .python-version file is a second Python pin: mise ignores it and uv acts on it, "
        "so a bump can leave uv downloading an interpreter nobody runs"
    )


def test_the_jsonc_reader_keeps_strings_whole() -> None:
    text = '{ "url": "https://example.test/x", // a comment\n "count": 1 }'
    stripped = _jsonc_as_json(text)
    assert json.loads(stripped) == {"url": "https://example.test/x", "count": 1}


def test_every_renovate_rule_states_its_reason() -> None:
    rules: list[dict[str, Any]] = _renovate_config()["packageRules"]
    assert rules, "the config groups nothing, which is the behaviour the docs reject"
    for rule in rules:
        assert rule.get("description"), f"a packageRules entry states no reason: {rule}"


@pytest.mark.parametrize(
    ("group", "files"), [("research site", ["site/**"]), ("dsh", ["tools/dsh/**"])]
)
def test_renovate_groups_each_npm_project_apart(group: str, files: list[str]) -> None:
    """A group with no file filter would pull dsh into the research site's PR."""
    rules: list[dict[str, Any]] = _renovate_config()["packageRules"]
    [rule] = [rule for rule in rules if rule.get("groupName") == group]
    assert rule.get("matchFileNames") == files


def test_renovate_moves_the_uv_floor_with_the_mise_pin() -> None:
    """A uv bump that leaves `required-version` behind fails the floor test below."""
    [manager] = _renovate_config()["customManagers"]
    [pattern] = manager["matchStrings"]
    python_pattern = pattern.replace("(?<", "(?P<")
    pyproject = (REPO_ROOT / "pyproject.toml").read_text(encoding="utf-8")
    [current] = re.findall(python_pattern, pyproject)
    assert current == _pin(_mise_tools()["uv"])


def test_nothing_auto_merges() -> None:
    assert '"automerge":' not in json.dumps(_renovate_config()), (
        "the repository leaves merging to a human; no rule may enable automerge"
    )


#: The tools the cloud setup (`.claude/cloud-setup.sh`) installs from `mise.lock`. Rust is
#: absent: rustup installs it from static.rust-lang.org, so its entry carries no URL.
_CLOUD_DOWNLOADS = (
    "python",
    "uv",
    "prek",
    "github:gitleaks/gitleaks",
    "github:EmbarkStudios/cargo-deny",
    "lychee",
    "github:kaitai-io/kaitai_struct_compiler",
    "http:dosbox-automation",
)


def test_the_cloud_setup_installs_the_checked_tools() -> None:
    """The lockfile checks below cover exactly what the cloud setup installs."""
    script = (REPO_ROOT / ".claude" / "cloud-setup.sh").read_text(encoding="utf-8")
    [line] = re.findall(r'^"\$MISE_BIN" install (.+)$', script, re.MULTILINE)
    assert sorted(line.split()) == sorted(["rust", *_CLOUD_DOWNLOADS])


#: The cloud setup's kache pin (#814): the release, its musl asset and the asset's sha256 from
#: the release page. kache changes its cache keys between versions, so a bump re-measures.
_KACHE_VERSION = "2.5.1"
_KACHE_SHA256 = "af8c4f205bde66cf650efd35d9d912f9d631e3a19cbe410850600186cb9d00f1"


def _cloud_setup_block() -> str:
    """The setup script's `--cloud` branch, which holds the kache work (#814)."""
    script = (REPO_ROOT / ".claude" / "cloud-setup.sh").read_text(encoding="utf-8")
    [cloud] = re.findall(
        r'^if \[ "\$MODE" = --cloud \]; then\n(.*?)^fi$', script, re.DOTALL | re.MULTILINE
    )
    return str(cloud)


def test_the_cloud_setup_pins_kache_to_a_checked_release() -> None:
    """kache serves cloud builds only (#814); the gate and local worktrees keep none."""
    script = (REPO_ROOT / ".claude" / "cloud-setup.sh").read_text(encoding="utf-8")
    assert f"KACHE_VERSION={_KACHE_VERSION}" in script
    assert f"KACHE_SHA256={_KACHE_SHA256}" in script
    assert "releases/download/v${KACHE_VERSION}/kache-x86_64-unknown-linux-musl.tar.gz" in script
    cloud = _cloud_setup_block()
    assert "sha256sum -c -" in cloud
    assert '"$KACHE_BIN" daemon stop || true' in cloud
    assert 'RUSTC_WRAPPER="$KACHE_BIN"' in cloud


def test_the_cloud_setup_skips_an_installed_kache_by_its_stamp() -> None:
    """`kache --version` prints an unverified format; the stamp of a verified install decides."""
    cloud = _cloud_setup_block()
    assert "KACHE_STAMP=/opt/kache/bin/.install-stamp" in cloud
    assert '[ -f "$KACHE_STAMP" ] || return 1' in cloud
    assert 'read -r version sha kache_sha engine_sha <"$KACHE_STAMP"' in cloud
    assert '[ "$version" = "$KACHE_VERSION" ] && [ "$sha" = "$KACHE_SHA256" ]' in cloud
    for binary in ("$KACHE_BIN", "$KACHE_ENGINE"):
        assert f'sha256sum "{binary}"' in cloud
    assert '"$KACHE_BIN" --version' not in cloud
    install = cloud.index('install -m 0755 "$kache_tmp/kache" "$kache_tmp/kache-engine"')
    assert install < cloud.index('>"$KACHE_STAMP"'), "the stamp follows the verified install"
    assert "trap 'rm -rf" in cloud, "a failed install must leave no download directory"


def test_the_cloud_setup_clears_an_old_store_when_the_pin_changes() -> None:
    """Cache keys change between versions, so the old store and its warm marker must go."""
    cloud = _cloud_setup_block()
    [reinstall] = re.findall(
        r"^    if ! kache_installed; then\n(.*?)^    fi$",
        cloud,
        re.DOTALL | re.MULTILINE,
    )
    clear = '\n        rm -rf "$KACHE_STORE"\n'
    assert clear in reinstall
    stop = reinstall.index('"$KACHE_BIN" daemon stop || true')
    install = reinstall.index('install -m 0755 "$kache_tmp/kache"')
    stamp = reinstall.index('>"$KACHE_STAMP"')
    assert stop < install < reinstall.index(clear) < stamp, (
        "an old daemon stops and the store clears before the new stamp commits"
    )


def test_the_cloud_setup_warms_an_unwarmed_store_once() -> None:
    """The hook's rerun skips a warm the snapshot kept, and retries one that failed (#814)."""
    cloud = _cloud_setup_block()
    [warm] = re.findall(
        r'^    if \[ ! -e "\$KACHE_STORE/\.warmed" \]; then\n(.*?)^    fi$',
        cloud,
        re.DOTALL | re.MULTILINE,
    )
    warm_step = 'timeout 200 "$MISE_BIN" exec -- cargo build --locked >>/opt/kache/warm.log 2>&1'
    assert warm_step in warm
    assert cloud.count("cargo build --locked") == 1
    # Only a finished warm (exit 0, or timeout's 124) leaves the marker.
    assert '"$warm_rc" -eq 0' in warm
    assert '"$warm_rc" -eq 124' in warm
    # The setup run's CLAUDE_CODE_REMOTE is unverified, so the warm must not depend on it.
    assert 'CLAUDE_CODE_REMOTE:-}" != true' not in warm
    # The exports run before the warm.
    assert cloud.index('RUSTC_WRAPPER="$KACHE_BIN"') < cloud.index(warm_step)


def test_the_cloud_setup_exports_kache_to_every_login_shell() -> None:
    """A project thread runs no SessionStart hook, so /etc/profile.d carries the exports (#814)."""
    cloud = _cloud_setup_block()
    [profile] = re.findall(
        r"^    printf '%s\\n' \\\n(.*?)>/etc/profile\.d/stunt-reel-kache\.sh$",
        cloud,
        re.DOTALL | re.MULTILINE,
    )
    assert "'if [ -x /opt/kache/bin/kache ]; then'" in profile
    for setting in (
        "RUSTC_WRAPPER=/opt/kache/bin/kache",
        "CARGO_INCREMENTAL=0",
        "KACHE_CACHE_DIR=/opt/kache/store",
        "KACHE_CONFIG=/etc/kache/config.toml",
    ):
        assert setting in profile


def test_the_cloud_session_exports_kache_inside_the_wrapper_guard() -> None:
    """A setup that failed leaves cargo uncached, rather than pointing it at no wrapper."""
    task = _cloud_session_start_run()
    [guarded] = re.findall(
        r'^if \[ -x /opt/kache/bin/kache \] && \[ -n "\$\{CLAUDE_ENV_FILE:-\}" \]; then\n(.*?)^fi$',
        task,
        re.DOTALL | re.MULTILINE,
    )
    for setting in (
        "export RUSTC_WRAPPER=/opt/kache/bin/kache",
        "export CARGO_INCREMENTAL=0",
        "export KACHE_CACHE_DIR=/opt/kache/store",
        "export KACHE_CONFIG=/etc/kache/config.toml",
    ):
        assert setting in guarded


def _lock() -> dict[str, list[dict[str, Any]]]:
    tools: dict[str, list[dict[str, Any]]] = _toml("mise.lock")["tools"]
    return tools


def test_the_lockfile_holds_every_pin() -> None:
    """A pin moved without `mise lock` sends mise back to the GitHub API, which cloud sessions
    cannot reach once the shared anonymous quota is spent."""
    lock = _lock()
    for name, tool in _mise_tools().items():
        specifiers = [s for entry in lock.get(name, []) for s in entry["specifiers"]]
        assert _pin(tool) in specifiers, (
            f"mise.lock has no {name}@{_pin(tool)}; run "
            "the `mise lock` that the mise.toml [settings] comment gives"
        )


@pytest.mark.parametrize("name", _CLOUD_DOWNLOADS)
def test_the_lockfile_gives_the_cloud_a_download(name: str) -> None:
    [entry] = _lock()[name]
    linux = entry["platforms.linux-x64"]
    assert linux["url"].startswith("https://github.com/")
    assert linux["checksum"].startswith("sha256:")


def test_the_actionlint_pin_locks_linux_and_windows_downloads() -> None:
    """Issue #2602: the workflow linter installs on Linux CI and Windows worktrees from the lock."""
    [entry] = _lock()["github:rhysd/actionlint"]
    version = _pin(_mise_tools()["github:rhysd/actionlint"])
    expected = {
        "linux-x64": f"actionlint_{version}_linux_amd64.tar.gz",
        "windows-x64": f"actionlint_{version}_windows_amd64.zip",
    }
    for platform, asset in expected.items():
        locked = entry[f"platforms.{platform}"]
        assert locked["url"].endswith(f"/{asset}")
        assert locked["checksum"].startswith("sha256:")


def test_the_gitleaks_pin_locks_linux_and_windows_downloads() -> None:
    """Issue #2614: the secret scanner installs on Linux and Windows from the lock."""
    [entry] = _lock()["github:gitleaks/gitleaks"]
    version = _pin(_mise_tools()["github:gitleaks/gitleaks"])
    expected = {
        "linux-x64": f"gitleaks_{version}_linux_x64.tar.gz",
        "windows-x64": f"gitleaks_{version}_windows_x64.zip",
    }
    for platform, asset in expected.items():
        locked = entry[f"platforms.{platform}"]
        assert locked["url"].endswith(f"/{asset}")
        assert locked["checksum"].startswith("sha256:")


#: The workflow and setup files whose pins are checked below.
_CI = Path(".github") / "workflows" / "ci.yml"
_PAGES = Path(".github") / "workflows" / "pages.yml"
_CLOUD_SETUP = Path(".claude") / "cloud-setup.sh"


def _cloud_session_start_run() -> str:
    """The Linux `run` of cloud-session-start, from its file: `mise tasks ls` reports
    `run_windows` as `run` on Windows, so the task list cannot give the body the tests read."""
    return str(_toml("mise-tasks/session.toml")["cloud-session-start"]["run"]).replace("\r\n", "\n")


def _repo_text(relative: Path) -> str:
    return (REPO_ROOT / relative).read_text(encoding="utf-8")


def test_the_cargo_deny_pin_locks_linux_and_windows_prebuilts() -> None:
    """Issue #2615: `deny` is a gate step, so Linux and Windows install its prebuilt from the lock."""
    [entry] = _lock()["github:EmbarkStudios/cargo-deny"]
    version = _pin(_mise_tools()["github:EmbarkStudios/cargo-deny"])
    expected = {
        "linux-x64": f"cargo-deny-{version}-x86_64-unknown-linux-musl.tar.gz",
        "windows-x64": f"cargo-deny-{version}-x86_64-pc-windows-msvc.tar.gz",
    }
    for platform, asset in expected.items():
        locked = entry[f"platforms.{platform}"]
        assert locked["url"].endswith(f"/{asset}")
        assert locked["checksum"].startswith("sha256:")


@pytest.mark.parametrize("tool", ["cargo-llvm-cov"])
def test_the_ci_cargo_tool_reads_the_mise_pin(tool: str) -> None:
    """CI hands taiki-e/install-action the version mise.toml pins, never its own copy.

    The action's whole `tool:` string comes from the step, since Renovate reads
    `name@${{` as a version.
    """
    ci = _repo_text(_CI)
    assert not re.search(rf"\btool:.*\b{tool}@", ci), f"ci.yml spells out a {tool} version"
    reads = re.findall(
        rf"^\s*id: {tool}\n\s*run: \|\n"
        rf"\s*version=\$\(mise config get -f mise\.toml 'tools\.cargo:{tool}'\)\n"
        rf'\s*echo "tool={tool}@\$version" >> "\$GITHUB_OUTPUT"$',
        ci,
        re.MULTILINE,
    )
    uses = re.findall(rf"^\s*tool: \$\{{\{{ steps\.{tool}\.outputs\.tool \}}\}}$", ci, re.MULTILINE)
    assert uses, f"ci.yml no longer installs {tool} with taiki-e/install-action"
    assert len(reads) == len(uses), (
        f"each ci.yml job installing {tool} needs a step `id: {tool}` that reads mise.toml"
    )


def test_the_msrv_job_runs_the_manifest_floor() -> None:
    """`rust-version` is the claim; the msrv job installs and runs that toolchain."""
    floor = str(_toml("Cargo.toml")["workspace"]["package"]["rust-version"])
    ci = _repo_text(_CI)
    installed = re.findall(r"^.*rustup toolchain install (\d+(?:\.\d+)*)\b", ci, re.MULTILINE)
    ran = re.findall(r"^.*cargo \+(\d+(?:\.\d+)*)\b", ci, re.MULTILINE)
    assert installed, "ci.yml no longer installs the MSRV toolchain with rustup"
    assert ran, "ci.yml no longer runs `cargo +<MSRV> check`"
    for version in (*installed, *ran):
        assert _numbers(version) == _numbers(floor), (
            f"ci.yml's msrv job uses Rust {version}, but Cargo.toml's rust-version is {floor}; "
            "update the floor and the msrv job together"
        )


def _cloud_setup_pin(name: str) -> str:
    """The value `.claude/cloud-setup.sh` assigns to *name*."""
    values = re.findall(rf"^{name}=(\S+)$", _repo_text(_CLOUD_SETUP), re.MULTILINE)
    assert len(values) == 1, f".claude/cloud-setup.sh must assign {name} exactly once"
    return str(values[0])


#: Workflows that use `jdx/mise-action` repeat the mise pin and enforce `mise.lock` (#2605).
_WORKFLOWS = Path(".github") / "workflows"
_MISE_ACTION = "jdx/mise-action"


def _workflow_texts() -> dict[Path, str]:
    """Every workflow file under `.github/workflows`, by repo-relative path."""
    paths = sorted((REPO_ROOT / _WORKFLOWS).glob("*.y*ml"))
    assert paths, ".github/workflows holds no workflow files"
    return {path.relative_to(REPO_ROOT): path.read_text(encoding="utf-8") for path in paths}


def _top_level_env(text: str) -> dict[str, str]:
    """The column-0 `env:` mapping of a workflow file, as key -> unquoted value."""
    lines = text.splitlines()
    for index, line in enumerate(lines):
        if line.rstrip() != "env:":
            continue
        env: dict[str, str] = {}
        for child in lines[index + 1 :]:
            if not child.strip() or child.lstrip().startswith("#"):
                continue
            if not child[0].isspace():
                break
            match = re.fullmatch(r"\s+([A-Za-z_][A-Za-z0-9_]*):\s*(.*?)\s*", child)
            if not match:
                continue
            value = match.group(2)
            if len(value) >= 2 and value[0] == value[-1] and value[0] in "\"'":
                value = value[1:-1]
            env[match.group(1)] = value
        return env
    return {}


def _mise_action_versions(text: str) -> list[str | None]:
    """Each `jdx/mise-action` use's `with.version`, in file order (None when absent)."""
    lines = text.splitlines()
    versions: list[str | None] = []
    for index, line in enumerate(lines):
        if f"uses: {_MISE_ACTION}@" not in line:
            continue
        step_indent = len(line) - len(line.lstrip())
        with_indent: int | None = None
        version: str | None = None
        for child in lines[index + 1 :]:
            if not child.strip() or child.lstrip().startswith("#"):
                continue
            indent = len(child) - len(child.lstrip())
            if indent <= step_indent:
                break
            stripped = child.strip()
            if stripped == "with:":
                with_indent = indent
                continue
            if with_indent is not None and indent > with_indent:
                value = stripped.split("#", 1)[0].strip()
                match = re.fullmatch(r"version:\s*(?:\"([^\"]+)\"|'([^']+)'|(\S+))", value)
                if match:
                    version = next(group for group in match.groups() if group is not None)
        versions.append(version)
    return versions


def test_mise_env_enforces_the_uv_lock() -> None:
    """`UV_LOCKED` makes every `uv run` task fail on a stale uv.lock instead of rewriting it."""
    env = _toml("mise.toml").get("env", {})
    assert env.get("UV_LOCKED") == "1", (
        'mise.toml\'s [env] must set UV_LOCKED = "1" so local tasks cannot rewrite uv.lock'
    )


def test_every_mise_action_use_pins_the_cloud_setup_mise_version() -> None:
    """A workflow's `jdx/mise-action` must install the mise version the cloud setup pins."""
    expected = _cloud_setup_pin("MISE_VERSION")
    found = 0
    for path, text in _workflow_texts().items():
        for version in _mise_action_versions(text):
            found += 1
            assert version == expected, (
                f"{path} uses {_MISE_ACTION} with version {version!r}, but "
                f".claude/cloud-setup.sh sets MISE_VERSION={expected}. The two move together "
                "and Renovate moves only the workflows: by hand, set MISE_VERSION in "
                ".claude/cloud-setup.sh to the workflows' version and MISE_SHA256 to the "
                "mise-v<version>-linux-x64.tar.gz line of that release's SHASUMS256.txt"
            )
    assert found, f"no workflow uses {_MISE_ACTION}; this test no longer checks the pins"


def test_every_workflow_using_mise_action_enforces_the_mise_lock() -> None:
    """`MISE_LOCKED` fails a job missing a locked tool instead of resolving the tool online."""
    texts = _workflow_texts()
    users = [path for path, text in texts.items() if f"{_MISE_ACTION}@" in text]
    assert users, f"no workflow uses {_MISE_ACTION}; this test no longer checks the pins"
    for path in users:
        env = _top_level_env(texts[path])
        assert env.get("MISE_LOCKED") == "1", (
            f'{path} uses {_MISE_ACTION} but its workflow-level env does not set MISE_LOCKED: "1"'
        )


#: The apt packages that make up the canonical lavapipe, each owned by a cloud-setup variable.
_LAVAPIPE_PINS = (
    ("mesa-vulkan-drivers", "LAVAPIPE_VERSION"),
    ("libllvm20", "LAVAPIPE_LLVM_VERSION"),
    ("libvulkan1", "LAVAPIPE_LIBVULKAN_VERSION"),
)


@pytest.mark.parametrize(("package", "variable"), _LAVAPIPE_PINS)
@pytest.mark.parametrize(("workflow", "minimum"), [(_CI, 2), (_PAGES, 1)])
def test_every_lavapipe_install_site_pins_the_cloud_setups_versions(
    package: str, variable: str, workflow: Path, minimum: int
) -> None:
    """The canonical lavapipe is one Ubuntu package plus the LLVM it links and the Vulkan loader."""
    expected = _cloud_setup_pin(variable)
    text = re.sub(r"\\\s*\n\s*", " ", _repo_text(workflow))
    installs = re.findall(r"^\s*sudo apt-get install [^\n]*", text, re.MULTILINE)
    commands = [line for line in installs if re.search(rf"\b{re.escape(package)}\b", line)]
    assert len(commands) >= minimum, (
        f"{workflow} must install {package} in {minimum} lavapipe site(s)"
    )
    matches = [re.search(rf"\b{re.escape(package)}=(\S+)", line) for line in commands]
    assert all(matches), (
        f"{workflow} must pin {package} in each install; .claude/cloud-setup.sh sets "
        f"{variable}={expected}"
    )
    installed = [match.group(1) for match in matches if match]
    mismatched = sorted({version for version in installed if version != expected})
    assert not mismatched, (
        f"{workflow} installs {package}={mismatched[0]} but .claude/cloud-setup.sh sets "
        f"{variable}={expected}; update the apt installs and the cloud setup together"
    )


def test_the_cloud_setup_compares_and_installs_each_lavapipe_pin() -> None:
    """An installed package at another version triggers the pinned reinstall, not a presence check."""
    script = _repo_text(_CLOUD_SETUP)
    for package, variable in _LAVAPIPE_PINS:
        guarded = f'"$(dpkg-query -W -f \'${{Version}}\' {package} 2>/dev/null)" != "${variable}"'
        assert guarded in script, (
            f".claude/cloud-setup.sh must compare the installed {package} version with {variable}"
        )
        assert f'"{package}=${variable}"' in script, (
            f".claude/cloud-setup.sh must install {package} at {variable}"
        )
    assert "! dpkg -s libvulkan1" not in script, (
        "the libvulkan1 guard checks presence only; compare the installed version to the pin"
    )


def test_the_cloud_setup_pins_blender_and_numpy_to_exact_versions_and_only_warns() -> None:
    """A superseded Blender pin warns and continues, like any other optional-install failure."""
    script = _repo_text(_CLOUD_SETUP)
    [block] = re.findall(
        r'^if \[ "\$MODE" = --cloud \] && ! command -v blender >/dev/null 2>&1; then\n(.*?)^fi$',
        script,
        re.DOTALL | re.MULTILINE,
    )
    [guarded] = re.findall(
        r"\{\s*(.*?)\s*\}\s*\|\|\s*echo \"\[blender-setup\] WARNING:",
        block,
        re.DOTALL,
    )
    assert "apt-get update" in guarded, (
        "a failed Blender install must be caught by `{ ...; } ||` and only warn"
    )
    assert "apt-get install" in guarded, (
        "a failed Blender install must be caught by `{ ...; } ||` and only warn"
    )
    joined = re.sub(r"\\\s*\n\s*", " ", guarded)
    [command] = re.findall(r"apt-get install [^\n]*", joined)
    for package in ("blender", "python3-numpy"):
        match = re.search(rf"\b{re.escape(package)}=(\S+)", command)
        assert match, f"cloud-setup.sh must pin {package} to an exact archive version"
        assert re.fullmatch(r"[A-Za-z0-9.+:~_-]+", match.group(1)), (
            f"cloud-setup.sh's {package} pin {match.group(1)!r} must be an exact version"
        )


def _install_dsh_block() -> str:
    """The `install_dsh` function of `.claude/cloud-setup.sh` (#2597)."""
    script = _repo_text(_CLOUD_SETUP)
    [block] = re.findall(r"^install_dsh\(\) \{\n(.*?)^\}$", script, re.DOTALL | re.MULTILINE)
    return str(block)


def _dsh_smoke_block() -> str:
    """The shared `dsh_smoke_state` function of `.claude/cloud-setup.sh` (#2597)."""
    script = _repo_text(_CLOUD_SETUP)
    [block] = re.findall(r"^dsh_smoke_state\(\) \{\n(.*?)^\}$", script, re.DOTALL | re.MULTILINE)
    return str(block)


def _dsh_manifest() -> dict[str, Any]:
    """`tools/dsh/package.json`, the one home of the cloud dsh pin (#2597)."""
    text = _repo_text(Path("tools") / "dsh" / "package.json")
    raw: dict[str, Any] = json.loads(text)
    return raw


def _dsh_pin() -> str:
    """The exact `@deepseek-ai/dsh` version the locked manifest pins."""
    manifest = _dsh_manifest()
    pin = str(manifest["dependencies"]["@deepseek-ai/dsh"])
    assert pin, "tools/dsh/package.json must pin @deepseek-ai/dsh"
    assert not pin.startswith(("^", "~", ">", "<", "*", "latest")), (
        f"tools/dsh/package.json must pin @deepseek-ai/dsh exactly, not {pin!r}"
    )
    return pin


def test_the_cloud_dsh_install_is_locked_and_script_free() -> None:
    """`npm ci --ignore-scripts` from the committed lockfile replaces the floating global install."""
    manifest = _dsh_manifest()
    assert manifest["private"] is True, "tools/dsh/package.json is a private install project"
    assert list(manifest["dependencies"]) == ["@deepseek-ai/dsh"]
    pin = _dsh_pin()
    lock_text = _repo_text(Path("tools") / "dsh" / "package-lock.json")
    lock: dict[str, Any] = json.loads(lock_text)
    packages: dict[str, Any] = lock["packages"]
    assert packages[""]["dependencies"] == {"@deepseek-ai/dsh": pin}, (
        "tools/dsh/package-lock.json must lock the manifest's dsh pin exactly"
    )
    locked = packages["node_modules/@deepseek-ai/dsh"]
    assert locked["version"] == pin, "the lockfile's dsh entry must be the manifest pin"
    assert str(locked["integrity"]).startswith("sha512-"), (
        "the lockfile must record the dsh tarball's sha512 integrity"
    )
    for name, entry in packages.items():
        if entry.get("resolved"):
            assert str(entry.get("integrity", "")).startswith("sha512-"), (
                f"the lockfile entry for {name} records no sha512 integrity"
            )
    # rc.4 pins undici at 8.12.4, fflate at 0.8.2 and both MCP packages at
    # 2.2.0. Its tar range (^7.5.22) admits vulnerable releases. A regeneration
    # must keep every override, avoid lockfile copies at another version and
    # never downgrade an exact request.
    overrides = manifest.get("overrides")
    assert isinstance(overrides, dict), "tools/dsh/package.json must carry an overrides object"
    floors = {
        "undici": (8, 12, 2),  # first release outside the high advisories against 8.11.2
        "fflate": (0, 8, 3),  # first release outside the advisory against 0.8.2
        "tar": (8, 1, 10),  # the node-tar 8 line, past every advisory against 7.x
        "@modelcontextprotocol/server": (2, 6, 0),  # past GHSA-jm63-cq47-j5jp and two more
        "@modelcontextprotocol/client": (2, 6, 0),  # past GHSA-6prh-2h8m-c8cw
    }
    assert set(overrides) == set(floors), (
        f"tools/dsh/package.json must override exactly {sorted(floors)}, not {sorted(overrides)}"
    )
    for dep, floor in floors.items():
        override = str(overrides[dep])
        assert re.fullmatch(r"\d+\.\d+\.\d+", override), (
            f"the {dep} override must be an exact version, not {override!r}"
        )
        assert tuple(map(int, override.split("."))) >= floor, (
            f"the {dep} override must stay at or above {'.'.join(map(str, floor))}"
        )
        copies = {
            name: entry["version"]
            for name, entry in packages.items()
            if name == f"node_modules/{dep}" or name.endswith(f"/node_modules/{dep}")
        }
        assert copies, f"the lockfile must hold {dep}"
        assert set(copies.values()) == {override}, (
            f"every lockfile {dep} entry must be the override version {override}: {copies}"
        )
        for package_name, entry in packages.items():
            requested = entry.get("dependencies", {}).get(dep)
            if isinstance(requested, str) and re.fullmatch(r"\d+\.\d+\.\d+", requested):
                assert tuple(map(int, override.split("."))) >= tuple(
                    map(int, requested.split("."))
                ), (
                    f"the {dep} override {override} must not downgrade "
                    f"{package_name}'s exact request {requested}"
                )
    block = _install_dsh_block()
    assert "npm ci" in block
    assert "--ignore-scripts" in block
    assert '--prefix "$dsh_prefix"' in block
    assert "local dsh_prefix=/opt/dsh" in block
    assert "for candidate in node /opt/node24/bin/node" in block, (
        "the image's default node is too old for dsh, so its Node 24 is the fallback"
    )
    assert block.index("rm -f /usr/local/bin/dsh") < block.index(">/usr/local/bin/dsh"), (
        "writing through an older symlink would overwrite dsh's own bin"
    )
    assert "tools/dsh/package.json" in block
    assert "tools/dsh/package-lock.json" in block
    assert "npm install -g" not in block, "the floating global install must not return"
    assert "DSH_VERSION" not in block, "the DSH_VERSION override is retired with the lockfile"
    assert "latest" not in block, "the latest option is retired with the DSH_VERSION override"
    assert pin not in block, "the pin lives only in tools/dsh/package.json, not in the setup script"


def test_the_cloud_dsh_install_skips_only_at_the_manifest_pin() -> None:
    """A rerun reuses the prefix only when its dsh reports the manifest pin."""
    block = _install_dsh_block()
    assert ".dependencies['@deepseek-ai/dsh']" in block, (
        "install_dsh must read the pin from tools/dsh/package.json"
    )
    assert '[ -x "$dsh_bin" ] && [ "$installed" = "$dsh_pin" ]' in block
    assert 'rm -rf "$dsh_prefix/node_modules"' in block, (
        "the retry must clear a half-installed tree before installing again"
    )
    assert block.count("timeout 300 npm ci") == 2, (
        "install_dsh must try npm ci, clear the tree, and retry once"
    )


def test_overlapping_cloud_dsh_installs_take_turns() -> None:
    """The background and foreground installs share a lock, so neither deletes the other's tree."""
    block = _install_dsh_block()
    locked = block[block.index("flock -w") : block.index("} 9>/opt/dsh.lock")]
    assert "npm ci" in locked, "every npm ci must run under the install lock (#2597)"
    assert 'rm -rf "$dsh_prefix/node_modules"' in locked, (
        "the retry's tree clearing must run under the install lock (#2597)"
    )
    assert ">/usr/local/bin/dsh" in locked
    # The hook's 600 s budget must still cover its fetches after a foreground wait.
    wait = re.search(r'\[ "\$\{DSH_FOREGROUND:-\}" = 1 \] && dsh_lock_wait=(\d+)', block)
    assert wait, "the hook's foreground install must wait a shorter time on the lock"
    settings = json.loads(_repo_text(Path(".claude") / "settings.json"))
    [hook_timeout] = [
        hook["timeout"]
        for entry in settings["hooks"]["SessionStart"]
        for hook in entry["hooks"]
        if hook["command"] == "mise run cloud-session-start"
    ]
    assert int(wait.group(1)) <= hook_timeout // 5, (
        "the foreground lock wait must leave the hook's timeout for its fetches"
    )
    # The final smoke runs after the lock is released: it reads a held lock as "still installing".
    assert block.index("} 9>/opt/dsh.lock") < block.rindex('dsh_smoke_state "$dsh_pin"')
    smoke = _dsh_smoke_block()
    assert "flock -n /opt/dsh.lock" in smoke, (
        "the smoke must tell a running install from a failed one"
    )
    assert smoke.index("still installing") < smoke.index("dsh headless --help")


@pytest.mark.skipif(shutil.which("flock") is None, reason="needs flock(1)")
@pytest.mark.parametrize(
    ("wrapper", "held", "expected"),
    [
        ("exit 1", True, "still installing"),
        ("echo 0.0.1", True, "still installing"),
        (None, True, "still installing"),
        ("exit 1", False, "dsh --version fails"),
        (None, False, "is missing or a broken link"),
    ],
)
def test_a_reinstall_in_progress_reads_as_still_installing(
    tmp_path: Path, wrapper: str | None, held: bool, expected: str
) -> None:
    """The wrapper outlives the tree it runs, so a held lock decides, not the wrapper's presence."""
    bin_dir = tmp_path / "bin"
    bin_dir.mkdir()
    if wrapper is not None:
        dsh = bin_dir / "dsh"
        dsh.write_text(f"#!/bin/sh\n{wrapper}\n", encoding="utf-8")
        dsh.chmod(0o755)
    lock = tmp_path / "dsh.lock"
    lock.touch()
    body = _dsh_smoke_block().replace("/usr/local/bin", str(bin_dir))
    script = f"smoke() {{\n{body.replace('/opt/dsh.lock', str(lock))}}}\nsmoke 1.0.0\n"
    command = ["bash", "-c", script]
    if held:
        command = ["flock", str(lock), *command]
    result = subprocess.run(command, capture_output=True, text=True, check=True)  # noqa: S603  # our own script
    assert expected in result.stdout


def test_a_missing_cloud_dsh_is_visible_and_never_fails_the_session() -> None:
    """Ready comes from the one shared smoke check; every failure path says unavailable (#2597)."""
    block = _install_dsh_block()
    assert "[dsh-setup] dsh unavailable:" in block
    # The smoke lives in one function: the version, pin, lookup and headless
    # checks, in that order, before the only ready line.
    smoke = _dsh_smoke_block()
    ready = 'echo "dsh $runnable_version ready"'
    assert smoke.index("env PATH=/usr/local/bin:/usr/bin:/bin dsh --version") < smoke.index(
        '$runnable_version" != "$pin"'
    )
    assert smoke.index('$runnable_version" != "$pin"') < smoke.index("command -v dsh"), (
        "ready requires the runnable dsh to report the manifest pin"
    )
    assert smoke.index("command -v dsh") < smoke.index("dsh headless --help")
    assert smoke.index("dsh headless --help") < smoke.index(ready)
    assert smoke.count(' ready"') == 1, "the smoke must print ready from one place only"
    assert "dsh unavailable:" in smoke
    # install_dsh reports through that function and keeps no smoke of its own,
    # so its line and the hook's can never disagree.
    assert 'dsh_smoke_state "$dsh_pin"' in block
    assert "dsh headless --help" not in block
    assert "env PATH=/usr/local/bin:/usr/bin:/bin dsh --version" not in block
    assert "return 0" in block
    assert not re.search(r"^\s*exit\b", block, re.MULTILINE), (
        "install_dsh must never fail the session that can work without dsh"
    )
    # The foreground hook surfaces the identical state in its printed line, in
    # both branches, by running the setup's --dsh-smoke mode: it must not
    # re-check dsh itself, weaker than the smoke, or invent a reason.
    script = _repo_text(_CLOUD_SETUP)
    assert 'echo "[dsh-setup] $(dsh_smoke_state)"' in script, (
        "the --dsh-smoke mode must print the shared smoke's state"
    )
    task = _cloud_session_start_run()
    assert "bash .claude/cloud-setup.sh --dsh-smoke" in task
    assert "dsh --version" not in task, (
        "the hook must not weaker-check dsh with dsh --version alone"
    )
    assert "not runnable from /usr/local/bin" not in task, (
        "the hook must not invent a generic unavailable reason"
    )
    assert task.count("$dsh_state") == 2, (
        "both cloud-session-start branches must carry the dsh state"
    )


def test_the_background_dsh_install_still_announces_its_log() -> None:
    """The detached path keeps its pending line and log verbatim (#2597)."""
    script = _repo_text(_CLOUD_SETUP)
    assert 'echo "[dsh-setup] installing dsh in the background; log: /tmp/dsh-setup.log"' in script
    assert "(install_dsh </dev/null >>/tmp/dsh-setup.log 2>&1 &)" in script


def _lavapipe_install_steps(workflow: Path) -> list[str]:
    """The `Install lavapipe (software Vulkan)` step blocks of *workflow*."""
    steps = re.findall(
        r"^      - name: Install lavapipe \(software Vulkan\)\n(.*?)(?=^      - |\Z)",
        _repo_text(workflow),
        re.DOTALL | re.MULTILINE,
    )
    assert steps, f"{workflow} has no `Install lavapipe (software Vulkan)` step"
    return steps


def test_ci_checks_the_cached_lavapipe_deb_against_the_recorded_checksum() -> None:
    """A restored cache entry is untrusted: install it only after sha256sum verifies the pin."""
    expected = _cloud_setup_pin("LAVAPIPE_DEB_SHA256")
    assert re.fullmatch(r"[0-9a-f]{64}", expected), (
        ".claude/cloud-setup.sh's LAVAPIPE_DEB_SHA256 must be a lowercase sha256 hex digest"
    )
    steps = _lavapipe_install_steps(_CI)
    assert len(steps) == 2, "ci.yml must install lavapipe in both lavapipe jobs"
    scripts = [step[step.index("run: |") :] for step in steps]
    for script in scripts:
        assert f"sha256={expected}" in script, (
            "each ci.yml lavapipe job must check the cached .deb against cloud-setup.sh's "
            "LAVAPIPE_DEB_SHA256"
        )
        condition = re.search(
            r'if \[ -n "\$deb" \] && printf .*? \| sha256sum -c - &&\s+'
            r'sudo dpkg -i "\$deb" && install_pins; then',
            script,
            re.DOTALL,
        )
        assert condition, (
            "a missing or mismatching cached .deb must skip the install and take the apt fallback"
        )
        fallback = script[condition.end() :]
        assert "sudo apt-get update" in fallback
        assert "install_pins" in fallback
        assert 'if [ ! -d "$debs" ]; then' in fallback, (
            "a cache miss must still populate the directory from apt's archive cache"
        )
        assert 'cp /var/cache/apt/archives/mesa-vulkan-drivers_*.deb "$debs"/' in fallback
    assert scripts[0] == scripts[1], "both ci.yml lavapipe jobs must install the cache the same way"


def test_the_uv_floor_matches_the_mise_pin() -> None:
    """`required-version` may not be exact: Renovate's newer uv refuses an exact pin."""
    pin = _pin(_mise_tools()["uv"])
    requirement = str(_toml("pyproject.toml")["tool"]["uv"]["required-version"])
    match = re.fullmatch(r">=(.+)", requirement)
    assert match, (
        f"pyproject.toml's [tool.uv] required-version is {requirement!r}; it must be a `>=` "
        "floor at mise.toml's uv pin"
    )
    floor = match.group(1)
    assert _numbers(floor) == _numbers(pin), (
        f"pyproject.toml requires uv >={floor}, but mise.toml pins uv {pin}; raise the floor "
        "whenever the pin moves"
    )


def _kaitai_runtime_pin() -> str:
    """The `kaitaistruct==` version in pyproject.toml's dependency groups."""
    pyproject = _toml("pyproject.toml")
    requirements = list(pyproject["project"].get("dependencies", []))
    for group in pyproject.get("dependency-groups", {}).values():
        if isinstance(group, list):
            requirements.extend(item for item in group if isinstance(item, str))
    pins = [req.split("==", 1)[1] for req in requirements if req.startswith("kaitaistruct==")]
    assert len(pins) == 1, "pyproject.toml must pin kaitaistruct==<version> exactly once"
    return str(pins[0])


def _kaitai_compiler_pin() -> str:
    """The compiler version `python/stunt_reel/kaitai.py` accepts."""
    source = _repo_text(Path("python") / "stunt_reel" / "kaitai.py")
    matches = re.findall(r"^REQUIRED_KSC_VERSION\s*=\s*['\"]([^'\"]+)['\"]", source, re.MULTILINE)
    assert len(matches) == 1, (
        "python/stunt_reel/kaitai.py must define REQUIRED_KSC_VERSION exactly once"
    )
    return str(matches[0])


def test_the_kaitai_compiler_install_and_runtime_share_one_version() -> None:
    """The compiler emits Python that the kaitaistruct runtime has to interpret."""
    tool = _mise_tools()["github:kaitai-io/kaitai_struct_compiler"]
    version = _pin(tool)
    assert isinstance(tool, dict), "mise.toml's Kaitai pin must carry version and asset_pattern"
    asset = str(tool.get("asset_pattern", ""))
    expected_asset = f"kaitai-struct-compiler-{version}.zip"
    assert asset == expected_asset, (
        f"mise.toml's Kaitai asset_pattern is {asset!r}, but version {version} needs "
        f"{expected_asset}; update version and asset_pattern together"
    )
    runtime = _kaitai_runtime_pin()
    assert runtime == version, (
        f"pyproject.toml pins kaitaistruct=={runtime}, but mise.toml installs the Kaitai "
        f"compiler {version}; the runtime and compiler move together"
    )
    compiler = _kaitai_compiler_pin()
    assert compiler == version, (
        f"python/stunt_reel/kaitai.py requires the Kaitai compiler {compiler}, but mise.toml "
        f"pins {version}; update REQUIRED_KSC_VERSION and mise.toml together"
    )


#: The double-build workflow that hashes two clean film-player builds (#2610).
_REPRO = Path(".github") / "workflows" / "wasm-repro.yml"


def _wasm_bindgen_pin() -> str:
    """The exact `wasm-bindgen` version `Cargo.toml` pins in `[workspace.dependencies]`."""
    requirement = _toml("Cargo.toml")["workspace"]["dependencies"]["wasm-bindgen"]
    raw = str(requirement["version"] if isinstance(requirement, dict) else requirement)
    return raw.lstrip("=")


@pytest.mark.parametrize("workflow", [_PAGES, _REPRO])
def test_the_workflows_install_and_cache_the_cargo_wasm_bindgen_pin(workflow: Path) -> None:
    """The CLI the workflows build with must be the crate version Cargo.toml pins (#2610)."""
    text = _repo_text(workflow)
    output = "${{ steps.wasm-bindgen-pin.outputs.version }}"
    assert "mise config get -f Cargo.toml workspace.dependencies.wasm-bindgen" in text
    assert 'echo "version=${version#=}" >> "$GITHUB_OUTPUT"' in text
    assert re.findall(r"-wasm-bindgen-(\$\{\{[^}]*\}\}|\S+)", text) == [output]
    assert f"WASM_BINDGEN_VERSION: {output}" in text
    installs = re.findall(r"wasm-bindgen-cli --version (\S+)", text)
    assert installs == ['"$WASM_BINDGEN_VERSION"'], (
        f"{workflow} installs wasm-bindgen-cli {installs}; take the version from Cargo.toml"
    )


def test_the_wasm_tasks_check_the_cli_and_only_the_player_builds_reproducibly() -> None:
    """Both wasm tasks share the pin check; `--reproducible` scopes the epoch/remap to the player."""
    tasks = mise_tasks.load()
    plane, player = str(tasks["wasm-plane"]["run"]), str(tasks["wasm-player"]["run"])
    for run in (plane, player):
        assert "python/scripts/wasm_build.py" in run
    assert "--reproducible" not in plane
    assert "--reproducible" in player
    script = _repo_text(Path("python") / "scripts" / "wasm_build.py")
    assert '"--locked"' in script, "the wasm builds must stay locked"
    pin = _wasm_bindgen_pin()
    files = [Path("mise.toml"), *(REPO_ROOT / "mise-tasks").glob("*.toml")]
    restating = [file.as_posix() for file in files if pin in _repo_text(file)]
    assert not restating, (
        f"{restating} must not restate the wasm-bindgen pin {pin}; Cargo.toml owns it and the "
        "tasks read it there"
    )


_OPENCODE = Path("tools") / "opencode"


def test_the_cloud_opencode_install_is_locked_and_script_free() -> None:
    """opencode installs one exactly pinned binary package from a committed lockfile, no scripts."""
    manifest: dict[str, Any] = json.loads(_repo_text(_OPENCODE / "package.json"))
    assert manifest["private"] is True, "tools/opencode/package.json is a private install project"
    assert list(manifest["dependencies"]) == ["@opencode/cli-linux-x64"], (
        "only the one platform binary: @opencode/cli's optional dependencies list twelve builds"
    )
    pin = str(manifest["dependencies"]["@opencode/cli-linux-x64"])
    assert re.fullmatch(r"\d+\.\d+\.\d+", pin), f"opencode must be pinned exactly, not {pin!r}"
    lock: dict[str, Any] = json.loads(_repo_text(_OPENCODE / "package-lock.json"))
    packages: dict[str, Any] = lock["packages"]
    assert packages[""]["dependencies"] == {"@opencode/cli-linux-x64": pin}
    assert set(packages) == {"", "node_modules/@opencode/cli-linux-x64"}
    locked = packages["node_modules/@opencode/cli-linux-x64"]
    assert locked["version"] == pin, "the lockfile's opencode entry must be the manifest pin"
    assert str(locked["integrity"]).startswith("sha512-")
    setup = _repo_text(_OPENCODE / "setup.sh")
    assert "npm ci --prefix" in setup
    assert "--ignore-scripts" in setup
    assert "flock -w" in setup, "installs must take the lock (#2597)"
    assert '} 9>"$LOCK"' in setup, "installs must take the lock (#2597)"
    assert ".dependencies['@opencode/cli-linux-x64']" in setup, "the pin is read from package.json"
    assert pin not in setup, "the pin lives only in tools/opencode/package.json"
    assert "npm install" not in setup


def test_the_cloud_setup_installs_opencode_in_the_background() -> None:
    """The setup starts opencode's install detached, so its download never holds up a session."""
    script = _repo_text(_CLOUD_SETUP)
    assert (
        "(bash tools/opencode/setup.sh --install </dev/null >>/tmp/opencode-setup.log 2>&1 &)"
        in (script)
    )
    assert "OPENCODE_FOREGROUND" not in script


def test_headless_opencode_runs_pinned_config_without_self_update() -> None:
    """The wrapper loads the committed config and turns off self-update and the catalogue fetch."""
    wrapper = _repo_text(_OPENCODE / "headless")
    for flag in ("OPENCODE_DISABLE_AUTOUPDATE=1", "OPENCODE_DISABLE_MODELS_FETCH=1"):
        assert flag in wrapper
    # OPENCODE_CONFIG_CONTENT merges after a project opencode.json, OPENCODE_CONFIG before it.
    assert 'OPENCODE_CONFIG_CONTENT="$(cat "$here/headless.json")"' in wrapper
    assert "opencode run --standalone --format json --auto" in wrapper
    config: dict[str, Any] = json.loads(_repo_text(_OPENCODE / "headless.json"))
    assert config["autoupdate"] is False
    assert config["share"] == "disabled"
    assert str(config["model"]).startswith("opencode-go/"), "headless runs use paid OpenCode Go"
    assert not str(config["model"]).endswith("-free"), "-free models are not used (models.md)"
    assert config["permission"]["webfetch"] == "deny"
