#!/usr/bin/env bash
# The cloud opencode install, started in the background by .claude/cloud-setup.sh --cloud
# (docs/harness/opencode.md):
#   setup.sh --install  install the locked binary into /opt/opencode and link it, then smoke
#   setup.sh --smoke    print the installed opencode's state only
#   setup.sh --live     run two real headless turns (see live below)
# --install and --smoke each print one `[opencode-setup] ...` line, `opencode <version> ready`
# only when every smoke check passes, and always exit 0: no later setup step depends on opencode.
# The install is locked: package.json pins the @opencode/cli-linux-x64 binary package exactly
# and package-lock.json records its tarball's integrity, so `npm ci --ignore-scripts` installs
# nothing unrecorded and runs no lifecycle script. It skips the @opencode/cli wrapper package,
# whose postinstall picks a platform build (AVX2, baseline or musl) and copies it into place,
# and whose optional dependencies list twelve builds; the one pinned build needs an AVX2 CPU.
set -uo pipefail
cd "$(dirname "$0")/../.."

MODE="${1:-}"
PREFIX=/opt/opencode
LOCK=/opt/opencode.lock
LINK=/usr/local/bin/opencode

BIN="$PREFIX/node_modules/@opencode/cli-linux-x64/bin/opencode"

pin() { node -p "require('./tools/opencode/package.json').dependencies['@opencode/cli-linux-x64']" 2>/dev/null; }

# `opencode --version` prints `opencode vX.Y.Z`; this keeps the bare version.
bare_version() { local v; v="$("$@" --version 2>/dev/null)" || true; v="${v##* }"; echo "${v#v}"; }

smoke_state() {
    local want="${1:-}" version
    [ -n "$want" ] || want="$(pin)"
    if [ -z "$want" ]; then
        echo "opencode unavailable: cannot read the @opencode/cli-linux-x64 pin from tools/opencode/package.json"
        return 0
    fi
    if [ ! -e "$LINK" ]; then
        if [ -e "$LOCK" ] && ! flock -n "$LOCK" true 2>/dev/null; then
            echo "opencode unavailable: still installing (log: /tmp/opencode-setup.log); check again in a minute with bash tools/opencode/setup.sh --smoke"
        else
            echo "opencode unavailable: $LINK is missing or a broken link; the install failed (see /tmp/opencode-setup.log)"
        fi
        return 0
    fi
    version="$(bare_version env PATH=/usr/local/bin:/usr/bin:/bin OPENCODE_DISABLE_AUTOUPDATE=1 opencode)"
    if [ "$version" != "$want" ]; then
        if ! grep -qw avx2 /proc/cpuinfo 2>/dev/null; then
            echo "opencode unavailable: this CPU lacks AVX2, which the pinned @opencode/cli-linux-x64 build needs"
            return 0
        fi
        echo "opencode unavailable: opencode from /usr/local/bin reports '${version}', expected $want"
        return 0
    fi
    if ! env PATH=/usr/local/bin:/usr/bin:/bin OPENCODE_DISABLE_AUTOUPDATE=1 opencode run --help >/dev/null 2>&1; then
        echo "opencode unavailable: opencode run --help fails from /usr/local/bin"
        return 0
    fi
    echo "opencode $version ready"
}

install() {
    local want
    want="$(pin)"
    if [ -z "$want" ]; then
        echo "[opencode-setup] $(smoke_state)"
        return 0
    fi
    # One install at a time: two npm ci runs in one prefix delete each other's tree (#2597).
    {
        if ! flock -w 660 9; then
            echo "[opencode-setup] $(smoke_state "$want")"
            return 0
        fi
        if [ -x "$BIN" ] && [ "$(bare_version "$BIN")" = "$want" ]; then
            :
        else
            local try
            for try in 1 2; do
                rm -rf "$PREFIX/node_modules"
                mkdir -p "$PREFIX" &&
                    cp tools/opencode/package.json tools/opencode/package-lock.json "$PREFIX/" &&
                    timeout 300 npm ci --prefix "$PREFIX" --ignore-scripts --no-fund --no-audit --loglevel=error &&
                    break
                [ "$try" = 2 ] && { echo "[opencode-setup] opencode unavailable: npm ci failed twice"; return 0; }
            done
        fi
        if [ ! -x "$BIN" ]; then
            echo "[opencode-setup] opencode unavailable: $BIN not found after install"
            return 0
        fi
        ln -sf "$BIN" "$LINK" || echo "[opencode-setup] WARNING: cannot link $LINK; opencode stays at $BIN" >&2
    } 9>"$LOCK" || {
        echo "[opencode-setup] opencode unavailable: cannot open the install lock $LOCK"
        return 0
    }
    echo "[opencode-setup] $(smoke_state "$want")"
}

# A live run against OpenCode Go in a scratch repository: a first turn writes ok.txt, and a
# resumed turn appends to it. Unlike --smoke it calls the model, so it needs opencode.ai
# reachable and a key (the cloud proxy's, or OPENCODE_API_KEY), and its exit status says
# whether the first turn worked; the printed resume=yes|no says whether the resume did.
live() {
    local d sid headless
    headless="$PWD/tools/opencode/headless"
    d="$(mktemp -d)"
    git init -q "$d" && cd "$d" || return 1
    if ! timeout -k 10 300 "$headless" "Create ok.txt containing the single word: ready" >e1 2>err ||
        ! grep -qx ready ok.txt 2>/dev/null; then
        echo "[opencode-setup] live run FAILED: no ok.txt; last events and stderr in $d:"
        tail -c 600 e1 err
        return 1
    fi
    sid="$(grep -o '"sessionID":"[^"]*"' e1 | head -1 | cut -d'"' -f4)"
    if [ -n "$sid" ] &&
        timeout -k 10 300 "$headless" -s "$sid" "Append a line to ok.txt: resumed" >e2 2>>err &&
        grep -qx resumed ok.txt; then
        echo "[opencode-setup] live run ok resume=yes session=$sid (scratch: $d)"
    else
        echo "[opencode-setup] live run ok resume=no session=${sid:-none} (scratch: $d)"
    fi
}

case "$MODE" in
--install) install ;;
--smoke) echo "[opencode-setup] $(smoke_state)" ;;
--live) live || exit 1 ;;
*)
    echo "usage: tools/opencode/setup.sh --install|--smoke|--live" >&2
    exit 2
    ;;
esac
exit 0
