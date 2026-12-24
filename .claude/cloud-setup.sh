#!/usr/bin/env bash
# The cloud setup: the tools a cloud session needs, run by the Claude Code cloud environment's
# setup script and SessionStart hook (--cloud, docs/cloud-sessions.md) or by Antigravity's
# .agents/environment.json and /home/antigravity/env-setup.sh (--antigravity).
# Every step skips work already done, so a rerun is cheap. It needs root on every --cloud run
# (cloud sessions run as root): to replace /usr/local/bin/mise or install system apt packages,
# and to install kache and write /etc/kache. It fetches no game archives: the setup script runs
# before the R2_* variables are set, so the hook or env-setup.sh fetches them.
set -euo pipefail
cd "$(dirname "$0")/.."

# Cloud sessions only: on a developer machine this would replace its mise with a linux-x64 one.
# CLAUDE_CODE_REMOTE cannot tell, since the setup script runs before it is set, so the callers
# say so with --cloud or --antigravity. Nothing detects a container.
MODE="${1:-}"
# --dsh-smoke only reports the installed dsh's state, so it needs neither the
# Linux/dpkg guard nor root; every other mode keeps them.
if [ "$MODE" != --dsh-smoke ]; then
    if { [ "$MODE" != --cloud ] && [ "$MODE" != --antigravity ]; } ||
       [ "$(uname -sm)" != "Linux x86_64" ] || ! command -v dpkg >/dev/null; then
        echo "cloud-setup: runs only as 'cloud-setup.sh --cloud|--antigravity|--dsh-smoke', on Linux x86_64 with dpkg" >&2
        exit 1
    fi
fi

# The one dsh smoke check, shared by install_dsh's report and the
# cloud-session-start hook's printed line (via --dsh-smoke): it prints
# `dsh <version> ready` only when every check passes on a minimal PATH,
# otherwise `dsh unavailable: <reason>`, and always returns 0.
# The pin defaults to tools/dsh/package.json's; install_dsh passes the pin it
# already read rather than reading it twice.
dsh_smoke_state() {
    local pin="${1:-}"
    if [ -z "$pin" ]; then
        pin="$(node -p "require('./tools/dsh/package.json').dependencies['@deepseek-ai/dsh']" 2>/dev/null || true)"
    fi
    if [ -z "$pin" ]; then
        echo "dsh unavailable: cannot read the dsh pin from tools/dsh/package.json"
        return 0
    fi
    local runnable_version
    runnable_version="$(env PATH=/usr/local/bin:/usr/bin:/bin dsh --version 2>/dev/null || true)"
    # A held install lock means an install is still running (install_dsh), so a dsh that is
    # absent, broken or at another version is not yet a failure.
    if [ "$runnable_version" != "$pin" ] && [ -e /opt/dsh.lock ] && ! flock -n /opt/dsh.lock true 2>/dev/null; then
        echo "dsh unavailable: still installing (log: /tmp/dsh-setup.log); rerun CLAUDE_CODE_REMOTE=true mise run cloud-session-start, which waits up to 120 s for it"
        return 0
    fi
    if [ ! -e /usr/local/bin/dsh ]; then
        echo "dsh unavailable: /usr/local/bin/dsh is missing or a broken link; the install failed (see /tmp/dsh-setup.log or /tmp/cloud-session-start.log)"
        return 0
    fi
    if [ -z "$runnable_version" ]; then
        echo "dsh unavailable: /usr/local/bin/dsh exists but dsh --version fails on PATH=/usr/local/bin:/usr/bin:/bin"
        return 0
    fi
    if [ "$runnable_version" != "$pin" ]; then
        echo "dsh unavailable: dsh from /usr/local/bin reports $runnable_version, expected $pin"
        return 0
    fi
    if ! command -v dsh >/dev/null 2>&1; then
        echo "dsh unavailable: command -v dsh fails: a thread must run CLAUDE_CODE_REMOTE=true mise run cloud-session-start"
        return 0
    fi
    if ! env PATH=/usr/local/bin:/usr/bin:/bin dsh headless --help >/dev/null 2>&1; then
        echo "dsh unavailable: dsh headless --help fails from /usr/local/bin"
        return 0
    fi
    echo "dsh $runnable_version ready"
}

if [ "$MODE" = --dsh-smoke ]; then
    echo "[dsh-setup] $(dsh_smoke_state)"
    exit 0
fi

# As CI does: install only the tools named below, not every tool mise.toml declares (the cargo
# ones compile from source). MISE_LOCKED fails a tool missing from mise.lock instead of asking
# the GitHub API, whose anonymous quota cloud sessions share.
export MISE_AUTO_INSTALL=false MISE_USE_VERSIONS_HOST=false MISE_LOCKED=1

need_root() {
    [ "$(id -u)" -eq 0 ] || { echo "cloud-setup: must run as root to $1" >&2; exit 1; }
}

# To move the pin, set MISE_VERSION and take the sha256 of mise-v<version>-linux-x64.tar.gz
# from that release's SHASUMS256.txt. The workflows' jdx/mise-action `version` moves with it;
# Renovate moves only those, so its mise PR needs this edit by hand.
MISE_VERSION=2026.12.11
MISE_SHA256=d3e04d6c7681f02447d917a2a008b323c0d4aaee9997d2549e49820bd05d229f
# The canonical lavapipe, an Ubuntu 24.04 package, its LLVM and the Vulkan loader
# (research/parity/lavapipe/lavapipe.md section 6); ci.yml and pages.yml pin the same versions.
# Install fails once Ubuntu supersedes them; moving them moves every lavapipe pixel, so repin
# research/parity/expected/ with them.
LAVAPIPE_VERSION=25.2.8-0ubuntu0.24.04.5
LAVAPIPE_LLVM_VERSION=1:20.1.2-0ubuntu1~24.04.3
LAVAPIPE_LIBVULKAN_VERSION=1.3.275.0-1build1
# The sha256 of mesa-vulkan-drivers_25.2.8-0ubuntu0.24.04.5_amd64.deb from Ubuntu's noble-updates
# Packages index; ci.yml installs its cached .deb only when the file matches this checksum.
LAVAPIPE_DEB_SHA256=899f3708357e1cec871de41f34ab62303ea003f1fff2a41999b792af5e09e065
if [ "$MODE" = --antigravity ]; then
    MISE_BIN="${HOME}/.local/bin/mise"
    mkdir -p "${HOME}/.local/bin"
    # The Antigravity base image sets RUSTUP_HOME=/opt/rustup and CARGO_HOME=/opt/cargo;
    # point rustup and cargo at user space so mise can install the pinned toolchain without root.
    export RUSTUP_HOME="${HOME}/.local/share/mise/rustup"
    export CARGO_HOME="${HOME}/.local/share/mise/cargo"
else
    MISE_BIN=/usr/local/bin/mise
fi
if [[ " $("$MISE_BIN" --version 2>/dev/null) " != *" $MISE_VERSION "* ]]; then
    [ "$MODE" = --antigravity ] || need_root "install mise"
    tmp=$(mktemp -d)
    trap 'rm -rf "$tmp"' EXIT
    curl -fsSL -o "$tmp/mise.tar.gz" \
        "https://github.com/jdx/mise/releases/download/v${MISE_VERSION}/mise-v${MISE_VERSION}-linux-x64.tar.gz"
    echo "${MISE_SHA256}  $tmp/mise.tar.gz" | sha256sum -c -
    tar -xzf "$tmp/mise.tar.gz" -C "$tmp"
    # install unlinks the old binary before writing, so the hook's running mise keeps its copy.
    install -m 0755 "$tmp/mise/bin/mise" "$MISE_BIN"
fi

# The pinned binary, not whichever mise comes first on PATH.
"$MISE_BIN" trust
"$MISE_BIN" install rust python uv prek github:gitleaks/gitleaks github:EmbarkStudios/cargo-deny lychee github:kaitai-io/kaitai_struct_compiler http:dosbox-automation
"$MISE_BIN" exec -- uv sync --locked --all-groups

# The apt-get to run a system install with, set in apt_cmd: as root, or through sudo on an
# Antigravity VM. $1 names the install for the message when neither is possible. Inside the hook
# stdin is the hook's JSON, so every apt call reads /dev/null and never prompts.
set_apt_cmd() {
    if [ "$(id -u)" -eq 0 ]; then
        apt_cmd=(env DEBIAN_FRONTEND=noninteractive apt-get)
    elif [ "$MODE" = --antigravity ] && command -v sudo >/dev/null; then
        apt_cmd=(sudo env DEBIAN_FRONTEND=noninteractive apt-get)
    else
        need_root "$1"
    fi
}

# The ALSA headers cpal builds against, for the window's sound (ADR 0074), before the first
# cargo build below. Unpinned, as ci.yml installs them: a small package that moves no pixel.
if ! dpkg -s libasound2-dev >/dev/null 2>&1; then
    set_apt_cmd "install libasound2-dev"
    "${apt_cmd[@]}" install -y --no-install-recommends libasound2-dev </dev/null || {
        "${apt_cmd[@]}" update </dev/null
        "${apt_cmd[@]}" install -y --no-install-recommends libasound2-dev </dev/null
    }
fi

# Cloud sessions only: a Rust build cache, kache 2.5.1 (#814). The gate, mise's tasks and local
# worktrees keep none (ADR 0017, ADR 0030); the R2 remote that would share it with Jules is #878.
# A session starts warm whatever checkout path it gets, from the snapshot's store if it kept one
# or from this run's warm. kache changes its cache keys between versions, so pin it rather than track latest.
KACHE_VERSION=2.5.1
KACHE_SHA256=af8c4f205bde66cf650efd35d9d912f9d631e3a19cbe410850600186cb9d00f1
KACHE_BIN=/opt/kache/bin/kache
KACHE_ENGINE=/opt/kache/bin/kache-engine
KACHE_STORE=/opt/kache/store
KACHE_CONFIG=/etc/kache/config.toml
if [ "$MODE" = --cloud ]; then
    need_root "install kache"
    # A stamp beside the binaries records the pinned version, the tarball's sha256 and each
    # installed binary's sha256, written after a verified install. A rerun compares it instead of
    # parsing `kache --version`, whose output format is unverified.
    KACHE_STAMP=/opt/kache/bin/.install-stamp
    kache_installed() {
        local version sha kache_sha engine_sha
        [ -f "$KACHE_STAMP" ] || return 1
        read -r version sha kache_sha engine_sha <"$KACHE_STAMP" || return 1
        [ "$version" = "$KACHE_VERSION" ] && [ "$sha" = "$KACHE_SHA256" ] || return 1
        [ -x "$KACHE_BIN" ] && [ -x "$KACHE_ENGINE" ] || return 1
        [ "$(sha256sum "$KACHE_BIN" | cut -d' ' -f1)" = "$kache_sha" ] &&
            [ "$(sha256sum "$KACHE_ENGINE" | cut -d' ' -f1)" = "$engine_sha" ]
    }
    if ! kache_installed; then
        kache_tmp=$(mktemp -d)
        trap 'rm -rf "${tmp:-}" "${kache_tmp:-}"' EXIT
        curl -fsSL -o "$kache_tmp/kache.tar.gz" \
            "https://github.com/kunobi-ninja/kache/releases/download/v${KACHE_VERSION}/kache-x86_64-unknown-linux-musl.tar.gz"
        echo "${KACHE_SHA256}  $kache_tmp/kache.tar.gz" | sha256sum -c -
        tar -xzf "$kache_tmp/kache.tar.gz" -C "$kache_tmp"
        # A daemon from an older version may still hold the store on a resumed container.
        [ ! -x "$KACHE_BIN" ] || "$KACHE_BIN" daemon stop || true
        # kache starts its daemon from kache-engine beside it, so install the pair together.
        install -d -m 0755 /opt/kache/bin
        install -m 0755 "$kache_tmp/kache" "$kache_tmp/kache-engine" /opt/kache/bin/
        # Cache keys change between kache versions, so a snapshot's store from another version
        # cannot hit; clear it and its .warmed marker before stamping the new pair so a failed
        # clear retries, and so the warm below runs for the new version.
        rm -rf "$KACHE_STORE"
        printf '%s %s %s %s\n' "$KACHE_VERSION" "$KACHE_SHA256" \
            "$(sha256sum "$KACHE_BIN" | cut -d' ' -f1)" \
            "$(sha256sum "$KACHE_ENGINE" | cut -d' ' -f1)" >"$KACHE_STAMP"
        rm -rf "$kache_tmp"
    fi
    # The host config names the store, and KACHE_CONFIG names the host config, so a build started
    # from any directory (a dependency's source, say) resolves the same store as the daemon.
    install -d -m 0755 /etc/kache
    [ -f "$KACHE_CONFIG" ] || printf '[cache]\nlocal_store = "%s"\n' "$KACHE_STORE" >"$KACHE_CONFIG"
    # The setup and the sessions it snapshots run as root, so the store stays root-owned, 0755.
    install -d -m 0755 "$KACHE_STORE"
    # A project thread loads no repo settings, so the SessionStart hook's exports never reach it;
    # its shell reads /etc/profile.d at start, though whether after this run is unverified (#814).
    # The guard leaves cargo uncached, not broken,
    # if the wrapper is ever missing.
    printf '%s\n' \
        'if [ -x /opt/kache/bin/kache ]; then' \
        '    export RUSTC_WRAPPER=/opt/kache/bin/kache CARGO_INCREMENTAL=0' \
        '    export KACHE_CACHE_DIR=/opt/kache/store KACHE_CONFIG=/etc/kache/config.toml' \
        'fi' >/etc/profile.d/stunt-reel-kache.sh
    # Warm the store, so the snapshot a session starts from has the units this repository builds.
    # The timeout caps the step, not the cache: a half-warm store is still a store, and the next
    # build fills the rest. A marker in the store records a finished warm (success or timeout), so
    # the SessionStart hook's rerun warms only when the snapshot kept none, and a failed warm
    # retries; nothing here depends on CLAUDE_CODE_REMOTE (one setup run logged it true, #814). warm.log keeps the build's output, which the setup script's own is not.
    export RUSTC_WRAPPER="$KACHE_BIN" CARGO_INCREMENTAL=0 \
        KACHE_CACHE_DIR="$KACHE_STORE" KACHE_CONFIG
    if [ ! -e "$KACHE_STORE/.warmed" ]; then
        warm_rc=0
        timeout 200 "$MISE_BIN" exec -- cargo build --locked >>/opt/kache/warm.log 2>&1 || warm_rc=$?
        echo "== $(date -u +%FT%TZ) warm exit $warm_rc (CLAUDE_CODE_REMOTE=${CLAUDE_CODE_REMOTE:-unset}) ==" >>/opt/kache/warm.log
        # 124 is timeout's: the units built before the cap are stored, so the warm counts as done.
        if [ "$warm_rc" -eq 0 ] || [ "$warm_rc" -eq 124 ]; then : >"$KACHE_STORE/.warmed"; fi
    fi
    "$KACHE_BIN" daemon stop || true
fi

if [ "$(dpkg-query -W -f '${Version}' mesa-vulkan-drivers 2>/dev/null)" != "$LAVAPIPE_VERSION" ] ||
    [ "$(dpkg-query -W -f '${Version}' libllvm20 2>/dev/null)" != "$LAVAPIPE_LLVM_VERSION" ] ||
    [ "$(dpkg-query -W -f '${Version}' libvulkan1 2>/dev/null)" != "$LAVAPIPE_LIBVULKAN_VERSION" ]; then
    # Lavapipe, as CI renders (ADR 0006), at the canonical version CI pins too
    # (research/parity/lavapipe/lavapipe.md section 6).
    set_apt_cmd "install lavapipe"
    "${apt_cmd[@]}" update </dev/null
    "${apt_cmd[@]}" install -y --no-install-recommends --allow-downgrades \
        "mesa-vulkan-drivers=$LAVAPIPE_VERSION" "libllvm20=$LAVAPIPE_LLVM_VERSION" \
        "libvulkan1=$LAVAPIPE_LIBVULKAN_VERSION" </dev/null
fi

# Cloud sessions only: Blender, for the .SET add-on and `mise run glb-check`. `mise use blender`
# fails in a cloud session (it needs the GitHub API for blender/blender; download.blender.org is
# blocked), so take Ubuntu's packages, blender 4.0.2 from noble and the numpy its glTF importer
# needs, at exact versions. Run it headless, or under `xvfb-run` with LIBGL_ALWAYS_SOFTWARE=1 for
# the GUI. A failure, including a superseded pin, warns and goes on: nothing else depends on it.
if [ "$MODE" = --cloud ] && ! command -v blender >/dev/null 2>&1; then
    { env DEBIAN_FRONTEND=noninteractive apt-get update </dev/null &&
        env DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends \
            blender=4.0.2+dfsg-1ubuntu8 python3-numpy=1:1.26.4+ds-6ubuntu1 </dev/null; } ||
        echo "[blender-setup] WARNING: could not install blender; the .SET add-on cannot be tried here" >&2
fi

if [ "$MODE" = --antigravity ]; then
    # Each Antigravity run_command starts a fresh non-interactive login bash shell that sources
    # ~/.profile -> ~/.bashrc: drop the interactive-only guard, put mise's shims ahead of the
    # preinstalled tools (which would otherwise shadow mise's pins), and export the session
    # settings. Also remove any stale VK_* exports left by the old Debian bookworm unpack.
    bashrc="${HOME}/.bashrc"
    touch "$bashrc"
    sed -i '/case \$- in/,/esac/d' "$bashrc" 2>/dev/null || true
    sed -i '/^export VK_DRIVER_FILES="\$HOME\/\.local\/share\/lavapipe\/lvp_icd\.json"$/d' "$bashrc" 2>/dev/null || true
    sed -i '/^export VK_ICD_FILENAMES="\$HOME\/\.local\/share\/lavapipe\/lvp_icd\.json"$/d' "$bashrc" 2>/dev/null || true
    for line in \
        'export RUSTUP_HOME="$HOME/.local/share/mise/rustup"' \
        'export CARGO_HOME="$HOME/.local/share/mise/cargo"' \
        'export PATH="$HOME/.local/share/mise/shims:$HOME/.local/bin:$PATH"' \
        'export MISE_AUTO_INSTALL=false MISE_USE_VERSIONS_HOST=false MISE_LOCKED=1' \
        'export STUNT_DATA_ROOT="${STUNT_DATA_ROOT:-$HOME/stunt-reel.data}"' \
        'export STUNT_GPU_TEST_DEADLINE_S="${STUNT_GPU_TEST_DEADLINE_S:-180}"'; do
        grep -qxF "$line" "$bashrc" || printf '%s\n' "$line" >>"$bashrc"
    done
fi

# Cloud sessions only: dsh, so the /delegate-to-deepseek skill can run headless workers. A failure
# warns and returns, never exits. No later setup step depends on it.
# By default it runs detached, logging to /tmp/dsh-setup.log: inline, its npm ci (hundreds of
# packages, about half a minute) left a project thread's setup output ended after apt with no [dsh-setup]
# line and no dsh. DSH_FOREGROUND=1 (set by the cloud-session-start hook) runs it inline.
# The install is locked: tools/dsh/package.json pins dsh exactly and its package-lock.json
# records the integrity of every tarball in the tree, so `npm ci --ignore-scripts` into the
# dedicated /opt/dsh prefix installs nothing unrecorded and runs no lifecycle script.
install_dsh() {
    warn() { echo "[dsh-setup] WARNING: $*" >&2; }
    unavailable() { echo "[dsh-setup] dsh unavailable: $*"; }
    if [ -z "${HOME:-}" ]; then
        unavailable "HOME is unset; skipping dsh"
        return 0
    fi

    # The pinned dsh needs Node ^24.22.3 || >=26.13.1 (its package.json engines). The cloud
    # image's default node is 22, so fall back to its Node 24, for dsh only.
    local node_bin="" candidate
    for candidate in node /opt/node24/bin/node; do
        if "$candidate" -e 'const [a,b,c]=process.versions.node.split(".").map(Number); process.exit(a>26||(a===26&&(b>13||(b===13&&c>=1)))||(a===24&&(b>22||(b===22&&c>=3)))?0:1)' 2>/dev/null; then
            node_bin="$(command -v "$candidate")"
            break
        fi
    done
    if [ -z "$node_bin" ]; then
        unavailable "dsh needs Node ^24.22.3 or >=26.13.1, found $(node -v 2>/dev/null || echo none) and no /opt/node24; skipping install"
        return 0
    fi

    # /usr/local/bin is on every shell's PATH; the locked tree lives in /opt/dsh, and a wrapper
    # there runs its bin on the Node chosen above.
    local dsh_prefix=/opt/dsh
    local dsh_bin="$dsh_prefix/node_modules/.bin/dsh"
    local dsh_pin installed
    dsh_pin="$(node -p "require('./tools/dsh/package.json').dependencies['@deepseek-ai/dsh']" 2>/dev/null || true)"
    if [ -z "$dsh_pin" ]; then
        unavailable "cannot read the dsh pin from tools/dsh/package.json"
        return 0
    fi
    # One install at a time: the setup script's background install and a thread's foreground
    # cloud-session-start overlap when the thread starts before the background npm ci ends, and
    # two npm ci runs in one prefix delete each other's tree (ENOTEMPTY, then neither has dsh,
    # #2597). The later run waits on the lock, then installs only if the pin is still missing.
    # The hook's run (DSH_FOREGROUND=1) waits 120 s at most, so its fetches still fit the hook's
    # 600 s timeout; the smoke then reports "still installing". The lock is released before the
    # smoke below, which reads a held lock that way.
    local dsh_lock_wait=660
    [ "${DSH_FOREGROUND:-}" = 1 ] && dsh_lock_wait=120
    {
        if ! flock -w "$dsh_lock_wait" 9; then
            echo "[dsh-setup] $(dsh_smoke_state "$dsh_pin")"
            return 0
        fi
        # A rerun skips the install when the prefix already holds dsh at the manifest pin.
        installed="$("$node_bin" "$dsh_bin" --version 2>/dev/null || true)"
        if [ -x "$dsh_bin" ] && [ "$installed" = "$dsh_pin" ]; then
            :
        elif ! { mkdir -p "$dsh_prefix" &&
            cp tools/dsh/package.json tools/dsh/package-lock.json "$dsh_prefix/" &&
            timeout 300 npm ci --prefix "$dsh_prefix" --ignore-scripts --no-fund --no-audit --loglevel=error; }; then
            # A half-installed tree makes the retry fail: clear it and try once more.
            rm -rf "$dsh_prefix/node_modules"
            if ! { mkdir -p "$dsh_prefix" &&
                cp tools/dsh/package.json tools/dsh/package-lock.json "$dsh_prefix/" &&
                timeout 300 npm ci --prefix "$dsh_prefix" --ignore-scripts --no-fund --no-audit --loglevel=error; }; then
                warn "npm ci for @deepseek-ai/dsh@$dsh_pin failed twice"
                unavailable "npm ci failed twice"
                return 0
            fi
        fi
        if [ -x "$dsh_bin" ]; then
            # Remove first: writing through an older setup's symlink would overwrite dsh itself.
            if ! { [ -w /usr/local/bin ] && rm -f /usr/local/bin/dsh &&
                printf '#!/bin/sh\nexec "%s" "%s" "$@"\n' "$node_bin" "$dsh_bin" >/usr/local/bin/dsh &&
                chmod 0755 /usr/local/bin/dsh; }; then
                warn "cannot write /usr/local/bin/dsh; dsh stays at $dsh_bin"
            fi
        else
            unavailable "dsh not found in $dsh_prefix/node_modules/.bin after install"
            return 0
        fi
    } 9>/opt/dsh.lock || {
        unavailable "cannot open the install lock /opt/dsh.lock"
        return 0
    }

    # Report from the same smoke check the hook's line uses (--dsh-smoke), so
    # the two can never disagree: ready only when every check passes.
    echo "[dsh-setup] $(dsh_smoke_state "$dsh_pin")"
    return 0
}
case "$MODE" in
--cloud)
    if [ "${DSH_FOREGROUND:-}" = 1 ]; then
        install_dsh
    else
        echo "[dsh-setup] installing dsh in the background; log: /tmp/dsh-setup.log"
        (install_dsh </dev/null >>/tmp/dsh-setup.log 2>&1 &)
    fi
    # opencode, for headless OpenCode Go runs (docs/harness/opencode.md): a locked install like
    # dsh's, in its own script, always in the background, since nothing at session start needs it
    # and its 200 MB download would eat the hook's timeout. A rerun at the pin costs nothing.
    echo "[opencode-setup] installing opencode in the background; log: /tmp/opencode-setup.log"
    (bash tools/opencode/setup.sh --install </dev/null >>/tmp/opencode-setup.log 2>&1 &)
    ;;
esac
