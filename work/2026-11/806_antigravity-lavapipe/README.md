---
title: "cloud-antigravity: canonical Ubuntu 24.04 lavapipe"
started: 2026-11-23
issue: 806
outcome: "Antigravity's cloud VM upgraded to Ubuntu 24.04.5 LTS with sudo; .claude/cloud-setup.sh --antigravity now installs the canonical Ubuntu lavapipe package directly, superseding the Debian 12 source-build plan."
---

# cloud-antigravity: canonical Ubuntu 24.04 lavapipe

#806 originally ran into Debian 12's glibc 2.36 ceiling when trying to unpack Ubuntu 24.04's canonical lavapipe ([2026-11-23 journal](journal.md#2026-11-23-the-canonical-ubuntu-lavapipe-cannot-load-on-debian-12)).
On 2026-12-01, Antigravity's cloud VM was observed running Ubuntu 24.04.5 LTS (`noble`, glibc 2.39) with a writable `/` overlay and passwordless `sudo`, which broke the old Debian `bookworm-backports` unpack (`NO_PUBKEY`) and allows installing the canonical Ubuntu 24.04 lavapipe directly ([2026-12-01 journal](journal.md#2026-12-01-antigravity-cloud-vm-upgraded-to-ubuntu-24045-lts)).

## Outcome

- `.claude/cloud-setup.sh --antigravity` now installs `mesa-vulkan-drivers=$LAVAPIPE_VERSION`, `libllvm20=$LAVAPIPE_LLVM_VERSION`, and `libvulkan1` via `sudo apt-get` — identical to `--cloud` and CI — and removes stale `~/.local/share/lavapipe` `VK_*` exports from `~/.bashrc`.
- Verified on the Antigravity VM: `stuntreel` reports `"llvmpipe (LLVM 20.1.2, 256 bits)"`, matching `research/parity/expected/lavapipe.toml`.
- Follow-ups outside this repo: sync `v2/captures-08307708de886a7f.tar.zst` to the Google Drive `v2/` folder and drop the stale `VK_DRIVER_FILES` / `VK_ICD_FILENAMES` lines from project-local `/home/antigravity/env-setup.sh`.
