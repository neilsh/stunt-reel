# Plan: host the handbook's free PLAYONE kit

Issue [#1918](https://github.com/neilsh/stunt-reel/issues/1918); decision record [ADR 0067](../../../docs/adr/0067-the-handbooks-free-player-kit-is-hosted-in-a-public-bucket.md).
Reviewed by a fresh Fable reviewer on 2026-12-06 and revised; the owner chose the decisions below in the project thread.

## Decisions

1. The kit is the demo's own set, unmodified: unpatched `PLAYONE.EXE` (102,703 bytes), `PFONT.BIN`, `VDATA.BIN`, `VAULT\CTRY` and `VAULT\INTRO` `.FLM` and `.ALL`, and a short `README.md` of ours.
2. It is one `.zip` (about 232 KB), not `.tar.zst` (about 199 KB, but a browser needs a zstd decoder).
3. It lives in a separate public R2 bucket; the repository pins it and holds none of its bytes.
4. The real island is used whenever the kit is present (`<data root>/playone-dist/`, or `--player <PLAYONE.EXE or zip>`); `--stand-in-island` forces the clean-room island, which is also the fallback.
5. Bucket `stunt-reel-public-assets`, served from its `r2.dev` URL until a custom domain; key `v1/playone-dist-<sha256[:16]>.zip`, built reproducibly; pinned in its own `manifests/public-assets.toml`; fetched with no credentials.
6. The README lists the contents, quotes the grant, names the source and carries the disclaimer; it makes no claim about running the player in DOS.
7. Left out: `DRIVER1.BIN` to `DRIVER3.BIN` (a Miles Design copyright string), the DOS setup files, our `MAKEONE` rebuilds, community films.

## Facts the steps rely on

* The unpacked image is 200,524 bytes (unpatched) or 192,028 (Patch #3); its scenery tree runs from `0x22860` (unpatched) or `0x20730` (Patch #3) to the end, 59,116 bytes, byte-identical in both builds (measured 2026-12-06; [`world-scene-ground-pass.md`](../../../research/playone-exe/world-scene-ground-pass.md)).
* The 158 ground polygons the player draws (146 ground leaves and 12 coarse `SP_GROUND` polygons) are inline in that tree with their colours ([`world-scene.md`](../../../research/playone-exe/world-scene.md) § 2.1; that no other route draws ground is `[Supported Inference]` on the unpatched image); `MAP.BIN` cannot be rebuilt from the image ([`map.md`](../../../research/formats/auxiliary/map.md)).
* The image holds the 231 authored anchor records; as parsed they differ from FreeFlight's `ANCHORPT.DAT` only at anchors 19, 22, 51, 68 and 71 ([`anchorpt.md`](../../../research/formats/auxiliary/anchorpt.md) §§ 1, 3.2).
  The earlier test that drew patches 52, 62, 64, 65 and 131 with those anchors at height 0 lowered INTRO past the bound (`[BK-MAP-08]`); 52, 62, 64 and 65 are patches the player never draws, but 131 is in the tree and drawn, so a tree-built ground still puts its corners 51, 68 and 71 at height 0.
  Hypothesis: without 52, 62, 64 and 65 the image's anchors score the same; step 3 measures it.
* The renderer takes only shapes from a `.ALL`; a demo-archive render scored within 0.002 of a render from every stock shape (CTRY and INTRO, 2026-11-06, [`superset.md`](../../../research/makeone-exe/superset.md) § 1).

## Steps

1. **ADR 0067** (this PR): proposed; the owner accepts it.
2. **Bucket and upload**: a script builds the zip reproducibly from `corpus/stisldem` plus the README and writes `manifests/public-assets.toml`, and `cloud-assets fetch` (or a sibling task) downloads and unpacks it without credentials; the owner makes the bucket, enables `r2.dev` and CORS, and uploads from Legion.
3. **Island loader** (sub-issue): unpack the image in Rust (a port of `stunt_reel.unlzexe`), read the 16-bit tree directly, build the ground from its leaves and coarse `SP_GROUND` polygons (today's terrain mesh, surface and split gates come from `MAP.BIN`, so this is a new path, including a tree-side rule for record 0 over record 120), and take anchors from the image's table.
   Score CTRY and INTRO against the references before any default changes.
   Tests use a new synthetic tree and anchor fixture.
4. **Amend the policy text** when ADR 0067 is accepted: `SPEC.md` § 1 and `[I7]`, AGENTS.md directive 1, `README.md` (its no-game-assets statements), `NOTICE.md` § No game assets and § Distribution terms of the player, and ADR 0039's Status and Context.
5. **Later**: a web player issue (zip in the browser, the same loader in wasm).
