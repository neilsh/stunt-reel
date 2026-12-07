---
title: "Host the handbook's free PLAYONE kit in a public R2 bucket"
started: 2026-12-06
issue: 1918
outcome: "Kit zip built, pinned and served from the project site (PRs 1922, 1923, 1925); ADR 0067 accepted and the policy text amended. The island loader is #1920."
---

# Host the handbook's free PLAYONE kit in a public R2 bucket

## Handoff

The owner chose on 2026-12-07 to keep the kit in the private bucket and have the Pages deploy copy it into the site, instead of a public bucket: no second bucket and no CORS, since a web player reads it from its own origin.
ADR 0067's revision for that is a separate PR for the owner to merge.

`mise run public-assets -- build` makes `v1/playone-dist-<sha256[:16]>.zip` from `<data root>/corpus/stisldem` and [`data/playone-dist/README.md`](../../../data/playone-dist/README.md) into `target/public-assets/`, rewrites [`manifests/public-assets.toml`](../../../manifests/public-assets.toml) and prints the upload command; two builds give the same bytes.
The Pages workflow's deploy runs `public-assets -- stage site/dist/kit` with the `R2_*` repository secrets, so the site serves the zip at `https://neilsh.github.io/stunt-reel/kit/<key>`; without the secrets it deploys without the kit and warns.
`mise run public-assets -- fetch` reads the private bucket when `R2_ACCOUNT_ID` is set (a cloud session cannot reach `github.io`) and the site otherwise, checks the pin and unpacks into `<data root>/playone-dist/`.

The owner's steps on Legion, from the primary checkout, with `wrangler login` done:

1. An R2 API token with Object Read only on `stunt-reel-internal-assets`, stored with `gh secret set R2_ACCOUNT_ID`, `gh secret set R2_ACCESS_KEY_ID` and `gh secret set R2_SECRET_ACCESS_KEY`.
2. `mise run public-assets -- build`, then the `upload:` line it prints.
3. A Pages run (`workflow_dispatch` or the next push to `main` on its paths); then a cloud thread runs `mise run public-assets -- fetch` once.

Done 2026-12-07: Legion's zip (233,565 bytes; its Windows zlib-ng deflates 436 bytes larger than stock zlib, same members) was uploaded, Pages run 47748314899 on `main` staged it and the site answered 200 with 233,565 bytes, `mise run public-assets -- fetch` in a cloud session checked it against the pin, and ADR 0067 was accepted with the policy text amended.
