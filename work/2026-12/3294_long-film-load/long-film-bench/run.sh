#!/usr/bin/env bash
# Timing and identity checks for #3294 in a cloud container.
#   run.sh inputs <checkout>          fetch the kit, films and open models (once)
#   run.sh build <checkout> <label>   build the wasm bench and the digest tool against a checkout
#   run.sh time <label-a> <label-b>   five interleaved rounds a film (about 5 minutes)
#   run.sh digest <label-a> <label-b> compare the 30 worlds
# Work goes to $W (default /tmp/3294). Needs: cargo install --locked wasm-bindgen-cli --version 0.2.130
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd); W=${W:-/tmp/3294}; mkdir -p "$W"
export STUNT_DATA_ROOT=${STUNT_DATA_ROOT:-/home/user/stunt-reel.data}
F=$STUNT_DATA_ROOT/corpus/siarchive/Films; V=$STUNT_DATA_ROOT/playone-dist/VAULT
inputs() {
  export KIT BASE PEOPLE ACC=$F/NewPLAY/Vault/ACCIDENT.FLM BACK=$F/OldPLAY/Vault/BACKSTAB.FLM
  KIT=$(ls "$W"/in/v1/playone-dist-*.zip); BASE=$(ls "$W"/in/open-assets-*.zip); PEOPLE=$(ls "$W"/in/open-people-*.zip)
}
case $1 in
inputs) cd "$2"; mise run public-assets -- fetch; mise run cloud-assets -- fetch corpus-community-films-all
  mise run open-assets; mkdir -p "$W/in"; mise run public-assets -- stage "$W/in"
  cp site/public/open/open-assets-*.zip site/public/open/open-people-*.zip "$W/in/";;
build) tree=$(cd "$2" && pwd); d=$W/$3
  RUSTUP_TOOLCHAIN=$(cd "$tree" && rustup show active-toolchain | cut -d' ' -f1); export RUSTUP_TOOLCHAIN
  for t in bench digest; do mkdir -p "$d/$t"; cp -r "$here/$t/." "$d/$t/"; sed "s#@TREE@#$tree#" "$d/$t/Cargo.toml.in" > "$d/$t/Cargo.toml"; cp "$tree/Cargo.lock" "$d/$t/"; done
  (cd "$d/bench" && cargo build --release --target wasm32-unknown-unknown --lib &&
    wasm-bindgen --target nodejs --keep-debug --out-dir "$W/wasm-$3" target/wasm32-unknown-unknown/release/wbench.wasm)
  (cd "$d/digest" && cargo build --release);;
time) inputs; cp "$here/bench/run.cjs" "$here/bench/ab.py" "$W/"; cd "$W"; python3 -I ab.py "wasm-$2" "wasm-$3";;
digest) inputs
  for l in "$2" "$3"; do "$W/$l/digest/target/release/dg" "$KIT" "$BASE" "$PEOPLE" "$ACC" "$BACK" "$V/CTRY.FLM" "$V/INTRO.FLM" \
    "$F/FLMOnly/747.FLM" "$F"/NewPLAY/Vault/{2000AD,AIRSHOW,AFTERBRN}.FLM > "$W/$l.txt"; done
  diff "$W/$2.txt" "$W/$3.txt" && echo "same: $(wc -l < "$W/$3.txt") worlds";;
esac
