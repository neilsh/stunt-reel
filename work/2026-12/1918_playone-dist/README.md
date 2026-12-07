---
title: "Host the handbook's free PLAYONE kit in a public R2 bucket"
started: 2026-12-06
issue: 1918
outcome: ""
---

# Host the handbook's free PLAYONE kit in a public R2 bucket

## Handoff

Step 2's code is in: `mise run public-assets -- build` makes `v1/playone-dist-<sha256[:16]>.zip` from `<data root>/corpus/stisldem` and [`data/playone-dist/README.md`](../../../data/playone-dist/README.md) into `target/public-assets/`, rewrites [`manifests/public-assets.toml`](../../../manifests/public-assets.toml) and prints the upload command; two builds give the same bytes.
`mise run public-assets -- fetch` downloads the pinned zip with no credentials and unpacks it into `<data root>/playone-dist/`, keeping a folder that holds the pin and leaving one it did not write.

The owner's steps on Legion, from the primary checkout, with `wrangler login` done:

1. `npx wrangler@4.152.0 r2 bucket create stunt-reel-public-assets`
2. `npx wrangler@4.152.0 r2 bucket dev-url enable stunt-reel-public-assets`, which prints the `https://pub-….r2.dev` URL.
3. `npx wrangler@4.152.0 r2 bucket cors set stunt-reel-public-assets --file manifests/public-assets-cors.json`
4. `mise run public-assets -- build`, then run the `upload:` line it prints (it sets `Cache-Control: public, max-age=31536000, immutable`; the key names the bytes, so they never change).
5. Put the r2.dev URL in `base_url` of `manifests/public-assets.toml`; a cloud thread then runs `mise run public-assets -- fetch` once and commits the URL.

After that fetch, ADR 0067 can be accepted and the policy text amended (plan step 4), with the owner's yes.
