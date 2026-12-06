---
summary: "Per film, whether it depends on exact island features: 350 of 407 community films and 7 of 10 retail vault films touch a placement; counts only, no positions or names."
---

# Which Films Depend on Exact Island Features

`[Bounded Observation]`.
Whether a film needs the island's placements to be exact, or only roughly where they were, decides how closely a replacement island must follow the original.
This note holds each film's verdict and counts, never a position, shape id or shape name, so it carries no game geometry ([`NOTICE.md`](../../../NOTICE.md)).

## Method

`stuntreel map-contacts` (issue #1840; run through `mise run map-contacts`) builds the island once and samples each film's timeline with no renderer.
At each tick the subjects are the camera eye and every drawable actor's extent box, and each is tested against every island placement's extent box and collision solids.
Thresholds: a subject touches a placement within 1 m of its collision solid or its extent box, passes near within 10 m of the extent box, and frames it when the placement is drawn at least 32 px across.
A ground run is a maximal consecutive stretch of ticks with an actor within 1 m of the ground, and its path length is in metres.
The per-film counts are placements, not ticks: each placement counts once however many ticks it is touched.

## Verdicts

The verdict is the first that holds, in this order:

| Verdict | Holds when |
|---|---|
| `contact` | An actor or the camera touches at least one placement. |
| `ground` | Nothing is touched, and some ground run's path is at least 20 m. |
| `framed` | Neither of those, and at least one placement is framed. |
| `free` | None of those: the film reads no island feature. |

## Results

Community films: 407 from `corpus/siarchive/Films`, run on `main` after PR 1855 on 2026-12-06 with the thresholds above, which Neil confirmed.
No film errored.

| Verdict | Films |
|---|---:|
| `contact` | 350 |
| `ground` | 28 |
| `framed` | 26 |
| `free` | 3 |

Of the 350 `contact` films, the contact-placement count has median 38, 90th percentile 427 (nearest rank) and maximum 8631.
63 of them touch 5 placements or fewer, and 142 touch 20 or fewer.

Retail vault films: the ten films of `corpus/stuntisl/VAULT`, run on `main` at commit `0d99863` (after PR 1844's near-row fix) with the same thresholds.
Seven are `contact`, three `framed`.
An earlier run before the near-row fix gave the same verdicts and lower near counts for `BOMB.FLM` (90 against 91) and `HIGHWAY.FLM` (62 against 103).

### Retail vault films

| Film | sha256 | Ticks | Verdict | Contact | Near | Framed | Ground runs | Ground path (m) |
|---|---|---:|---|---:|---:|---:|---:|---:|
| `BALLOON.FLM` | `e09ef7b1` | 1192 | framed | 0 | 1 | 58 | 1 | 0.14 |
| `BOMB.FLM` | `c989bd08` | 3730 | contact | 44 | 91 | 384 | 9 | 163.56 |
| `CTRY.FLM` | `5944bc24` | 1342 | contact | 4 | 14 | 126 | 2 | 71.69 |
| `HIGHWAY.FLM` | `7e35947c` | 1122 | contact | 54 | 103 | 102 | 15 | 914.61 |
| `INTRO.FLM` | `8dc8dd61` | 3822 | contact | 2 | 4 | 263 | 38 | 861.49 |
| `LAND.FLM` | `f05bed9b` | 1136 | contact | 7 | 10 | 210 | 9 | 321.49 |
| `LOCATION.FLM` | `577e8ae2` | 8266 | contact | 13 | 298 | 2464 | 6 | 0.09 |
| `PLANES.FLM` | `963ba7c1` | 1240 | framed | 0 | 0 | 8 | 1 | 0.00 |
| `TOD.FLM` | `ec02ea6b` | 1417 | framed | 0 | 0 | 37 | 0 | 0.00 |
| `TRAINTNL.FLM` | `43ea1c5f` | 1243 | contact | 54 | 138 | 174 | 9 | 1095.54 |

### Community films

| Film (under `siarchive/Films/`) | sha256 | Ticks | Verdict | Contact | Near | Framed | Ground runs | Ground path (m) |
|---|---|---:|---|---:|---:|---:|---:|---:|
| `MultiFLM/AmCrisis/Ac.flm` | `9da38262` | 15385 | contact | 1619 | 251 | 945 | 118 | 335442.97 |
| `MultiFLM/AmCrisis/Ac2.flm` | `7c058582` | 18903 | contact | 3930 | 83 | 317 | 137 | 203704.69 |
| `FLMUsnd/Bondo/BONDO.FLM` | `3aff7221` | 50663 | contact | 407 | 670 | 2394 | 177 | 74853.42 |
| `MultiFLM/Boz/CITY.FLM` | `0d7ae029` | 21862 | contact | 270 | 311 | 599 | 250 | 114414.44 |
| `MultiFLM/Boz/END3.FLM` | `ad2adce4` | 31937 | contact | 5951 | 2351 | 3012 | 349 | 1126125.00 |
| `MultiFLM/Boz/INTRO2A.FLM` | `3ea46b2a` | 29216 | contact | 218 | 603 | 1547 | 224 | 1367228.00 |
| `MultiFLM/Britain/BOB1.FLM` | `ba19d01e` | 23235 | contact | 9 | 22 | 4589 | 68 | 151203.44 |
| `MultiFLM/Britain/BOB2.FLM` | `884eccdc` | 13922 | contact | 32 | 50 | 850 | 129 | 33003.69 |
| `MultiFLM/Collage3/COL3-1.FLM` | `bcaf9fa5` | 33000 | contact | 205 | 396 | 2990 | 295 | 863245.19 |
| `MultiFLM/Collage3/COL3-2.FLM` | `a6f29306` | 20825 | contact | 169 | 352 | 1558 | 252 | 261352.19 |
| `MultiFLM/Collage4/ELBARTO.FLM` | `c432ffab` | 11060 | contact | 19 | 26 | 319 | 39 | 62222.26 |
| `MultiFLM/Collage4/EXIT.FLM` | `7e771f41` | 565 | framed | 0 | 0 | 8 | 2 | 0.00 |
| `MultiFLM/Collage4/EXIT2.FLM` | `7dcac19e` | 565 | framed | 0 | 0 | 8 | 2 | 0.00 |
| `MultiFLM/Collage4/GAVIN.FLM` | `0f63dcdf` | 13580 | contact | 3 | 30 | 315 | 73 | 14547.44 |
| `MultiFLM/Collage4/JOSH.FLM` | `c02f13c7` | 8300 | ground | 0 | 0 | 445 | 49 | 1443.14 |
| `MultiFLM/Collage4/REXBRUCE.FLM` | `162f05fe` | 14491 | contact | 419 | 541 | 934 | 124 | 29326.91 |
| `MultiFLM/Collage4/ROMROD.FLM` | `96e7a26e` | 10726 | contact | 40 | 8 | 280 | 36 | 37846.99 |
| `MultiFLM/Collage4/TODD.FLM` | `a9e57fac` | 6579 | contact | 125 | 235 | 677 | 47 | 3215.15 |
| `MultiFLM/Collage4/TYLER.FLM` | `9fb6693b` | 8143 | contact | 21 | 42 | 936 | 28 | 25160.11 |
| `MultiFLM/Collage5/COL5-1.FLM` | `ca37b6d7` | 5452 | contact | 22 | 97 | 1216 | 76 | 371121.56 |
| `MultiFLM/Collage5/COL5-2.FLM` | `eddf2342` | 9884 | contact | 68 | 122 | 466 | 31 | 121915.30 |
| `MultiFLM/Collage5/COL5-3.FLM` | `0b2ac177` | 3801 | contact | 125 | 85 | 301 | 135 | 654183.44 |
| `MultiFLM/Collage5/COL5-4.FLM` | `7a7c984b` | 10511 | contact | 113 | 93 | 532 | 208 | 130870.05 |
| `MultiFLM/Collage5/col5-5.flm` | `d0528107` | 7352 | contact | 101 | 46 | 109 | 92 | 230617.02 |
| `MultiFLM/Collage5/COL5-6.FLM` | `282e4dae` | 3471 | contact | 16 | 28 | 533 | 12 | 9843.62 |
| `MultiFLM/Collage5/COL5-7.FLM` | `bc791ce4` | 4150 | contact | 2 | 1 | 127 | 25 | 7.06 |
| `MultiFLM/Collage5/col5-8.flm` | `c7f0a2de` | 10984 | contact | 98 | 22 | 293 | 80 | 97288.75 |
| `MultiFLM/Collage5/CREDITS.FLM` | `2c069787` | 2000 | contact | 111 | 66 | 406 | 107 | 1189235.12 |
| `FLMUsnd/Desperat/PART1.FLM` | `c4454b7d` | 14493 | contact | 350 | 482 | 1183 | 157 | 900676.75 |
| `FLMUsnd/Desperat/PART2.FLM` | `81981964` | 19754 | contact | 42 | 139 | 897 | 81 | 89830.55 |
| `FLMUsnd/Desperat/PART3.FLM` | `14f97a85` | 14504 | contact | 49 | 143 | 380 | 69 | 11689.72 |
| `FLMUsnd/Eagle/EAGLE.FLM` | `41c5e7fa` | 18854 | contact | 4 | 9 | 87 | 94 | 6805.52 |
| `MultiFLM/egalloC/EGALLO10.FLM` | `f2403dcd` | 4150 | contact | 3 | 4 | 322 | 0 | 0.00 |
| `MultiFLM/egalloC/eGALLOC0.FLM` | `18b40f66` | 11700 | contact | 58 | 124 | 512 | 49 | 106781.34 |
| `MultiFLM/egalloC/eGALLOC1.FLM` | `f59feed2` | 12395 | ground | 0 | 0 | 43 | 32 | 1269.91 |
| `MultiFLM/egalloC/eGALLOC2.FLM` | `6cee6f21` | 14851 | contact | 13 | 10 | 61 | 40 | 50176.05 |
| `MultiFLM/egalloC/EGALLOC3.FLM` | `0c446ad6` | 6525 | contact | 11 | 6 | 310 | 33 | 9.14 |
| `MultiFLM/egalloC/EGALLOC4.FLM` | `3b68f9e8` | 10602 | contact | 6 | 9 | 138 | 84 | 595.92 |
| `MultiFLM/egalloC/EGALLOC5.FLM` | `ec5b9cc3` | 11950 | contact | 29 | 36 | 491 | 60 | 118796.05 |
| `MultiFLM/egalloC/eGALLOC6.FLM` | `7b934a1c` | 16500 | contact | 668 | 33 | 472 | 278 | 442185.09 |
| `MultiFLM/egalloC/eGALLOC7.FLM` | `883479c5` | 10592 | contact | 8 | 17 | 443 | 100 | 274240.59 |
| `MultiFLM/egalloC/eGALLOC8.FLM` | `ab905299` | 12210 | contact | 125 | 177 | 933 | 93 | 24695.97 |
| `MultiFLM/egalloC/egalloc9.FLM` | `9fb019fb` | 8839 | contact | 5 | 31 | 456 | 53 | 626.42 |
| `FLMOnly/001.FLM` | `2af95fe1` | 7623 | contact | 90 | 1036 | 5646 | 40 | 9792.53 |
| `FLMOnly/1.FLM` | `dd48c9c0` | 4826 | contact | 1 | 4 | 64 | 10 | 123.33 |
| `FLMOnly/747.FLM` | `a9cb2f8e` | 11819 | contact | 12 | 15 | 111 | 2 | 734.37 |
| `FLMOnly/747LAND.FLM` | `3d66bbf4` | 2038 | contact | 4 | 6 | 32 | 1 | 174.48 |
| `FLMOnly/A10.FLM` | `768f4eb8` | 6664 | contact | 9 | 11 | 77 | 111 | 10916.43 |
| `FLMOnly/AARONS.FLM` | `39789b4f` | 2572 | contact | 109 | 134 | 178 | 31 | 3115.74 |
| `FLMOnly/Act1.flm` | `e1cdf6da` | 15000 | contact | 309 | 481 | 525 | 52 | 8765.87 |
| `FLMOnly/Act5.flm` | `9e124da0` | 12077 | contact | 405 | 792 | 461 | 121 | 64361.42 |
| `FLMOnly/Act6.flm` | `24464467` | 16381 | contact | 446 | 669 | 409 | 90 | 300016.06 |
| `FLMOnly/AFS.FLM` | `969cfa86` | 8684 | contact | 14 | 80 | 348 | 3 | 202.50 |
| `FLMOnly/AIRWAR.FLM` | `54e12980` | 5515 | ground | 0 | 0 | 40 | 13 | 515.42 |
| `FLMOnly/AQUA_JET.FLM` | `d9bf5a03` | 2810 | contact | 173 | 169 | 198 | 9 | 0.00 |
| `FLMOnly/ARMYATTK.FLM` | `76b3ea57` | 11223 | contact | 55 | 236 | 1653 | 86 | 1134.92 |
| `FLMOnly/ATA.FLM` | `e107ebe6` | 3985 | framed | 0 | 0 | 1 | 0 | 0.00 |
| `FLMOnly/BADLAND.FLM` | `83281dff` | 6307 | contact | 514 | 544 | 591 | 51 | 25180.83 |
| `FLMOnly/BALLON.FLM` | `4e0cdf62` | 29155 | contact | 5 | 8 | 347 | 3 | 0.00 |
| `FLMOnly/BANDIT.FLM` | `397c216d` | 2879 | contact | 60 | 137 | 145 | 30 | 2722.00 |
| `FLMOnly/BANK.FLM` | `0a74d96c` | 2707 | contact | 51 | 69 | 152 | 24 | 12074.09 |
| `FLMOnly/BATHROOM.FLM` | `7ad5928f` | 1429 | contact | 1 | 0 | 63 | 7 | 9.49 |
| `FLMOnly/BATTLE.FLM` | `233b9097` | 2498 | ground | 0 | 235 | 399 | 10 | 123.64 |
| `FLMOnly/BEAR.FLM` | `5183b6c3` | 2534 | contact | 7 | 18 | 67 | 4 | 8266.09 |
| `FLMOnly/BHCHASE.FLM` | `6acbea21` | 9414 | contact | 278 | 530 | 1034 | 51 | 4796.37 |
| `FLMOnly/BIGFOOT.FLM` | `0a8065c5` | 623 | contact | 25 | 29 | 102 | 6 | 108.87 |
| `FLMOnly/BIGMAN.FLM` | `035dd32a` | 57043 | contact | 198 | 576 | 4005 | 169 | 509132.28 |
| `FLMOnly/BJOHNSON.FLM` | `ffbd2c00` | 4098 | contact | 24 | 56 | 532 | 30 | 2027.26 |
| `FLMOnly/BOMB4.FLM` | `35cfe437` | 2882 | contact | 6 | 13 | 261 | 13 | 3.52 |
| `FLMOnly/BOMBERPL.FLM` | `cdf1c9c9` | 616 | contact | 4 | 11 | 62 | 78 | 420.13 |
| `FLMOnly/BOMBING.FLM` | `5aed2066` | 7013 | contact | 9 | 9 | 25 | 20 | 926.88 |
| `FLMOnly/BUSMAN.FLM` | `566720d4` | 7646 | contact | 153 | 259 | 886 | 36 | 12579.52 |
| `FLMOnly/BUSMAN2.FLM` | `8f147917` | 8419 | contact | 112 | 226 | 422 | 58 | 2352.67 |
| `FLMOnly/BUSMAN3.FLM` | `278f3f42` | 16073 | contact | 76 | 183 | 328 | 137 | 17783.77 |
| `FLMOnly/CARRIER.FLM` | `5f30a8b2` | 4207 | contact | 12 | 8 | 62 | 40 | 0.01 |
| `FLMOnly/CARRIER2.FLM` | `a8221873` | 1450 | framed | 0 | 0 | 2 | 1 | 0.00 |
| `FLMOnly/CATCH.FLM` | `5186ef37` | 2407 | ground | 0 | 0 | 40 | 3 | 119.60 |
| `FLMOnly/CHASE.FLM` | `56335527` | 25651 | contact | 1159 | 1364 | 2197 | 141 | 82749.54 |
| `FLMOnly/CLLCTION.FLM` | `1a6dd893` | 17709 | contact | 467 | 320 | 1261 | 187 | 197231.08 |
| `FLMOnly/CNTRSTRK.FLM` | `db8c945e` | 23930 | contact | 177 | 202 | 920 | 155 | 375949.25 |
| `FLMOnly/COLCRED.FLM` | `a65c7204` | 3277 | contact | 35 | 76 | 543 | 318 | 784480.94 |
| `FLMOnly/COLISEUM.FLM` | `e40a8ba9` | 5553 | contact | 8 | 7 | 219 | 3 | 391.15 |
| `FLMOnly/COLLISN.FLM` | `aee5b59a` | 2518 | contact | 6 | 6 | 109 | 3 | 2470.20 |
| `FLMOnly/COLPRT1.FLM` | `679d50d6` | 24529 | contact | 38 | 79 | 706 | 155 | 255832.05 |
| `FLMOnly/COLPRT2.FLM` | `80d91705` | 23316 | contact | 41 | 67 | 293 | 103 | 317569.19 |
| `FLMOnly/COLPRT3.FLM` | `0ea39eed` | 1674 | ground | 0 | 0 | 25 | 13 | 123.23 |
| `FLMOnly/CORSAIR.FLM` | `544a50da` | 3823 | contact | 12 | 12 | 138 | 0 | 0.00 |
| `FLMOnly/COUNT.FLM` | `937508f2` | 92 | free | 0 | 0 | 0 | 0 | 0.00 |
| `FLMOnly/COWSRVNG.FLM` | `f7281828` | 33185 | contact | 19 | 78 | 8199 | 67 | 46123.62 |
| `FLMOnly/COWTOWN2.FLM` | `fb6cc921` | 13425 | contact | 132 | 288 | 1176 | 162 | 278415.12 |
| `FLMOnly/DADROLL.FLM` | `f03f4640` | 5680 | contact | 99 | 191 | 288 | 30 | 4398.18 |
| `FLMOnly/DADSAMS.FLM` | `7ceab301` | 3227 | contact | 3 | 8 | 74 | 17 | 425.32 |
| `FLMOnly/DADTRGET.FLM` | `e17eef90` | 2122 | framed | 0 | 0 | 238 | 1 | 0.00 |
| `FLMOnly/DADUNDER.FLM` | `b98f62b4` | 2895 | contact | 11 | 28 | 409 | 0 | 0.00 |
| `FLMOnly/DEMO01.FLM` | `5a015e18` | 15800 | contact | 8 | 14 | 368 | 7 | 13.82 |
| `FLMOnly/DESTRUCT.FLM` | `708d9686` | 2816 | contact | 25 | 37 | 366 | 9 | 80.28 |
| `FLMOnly/DEVIL.FLM` | `4f574b85` | 4285 | contact | 332 | 57 | 563 | 31 | 31715.14 |
| `FLMOnly/DOGFIGHT.FLM` | `cdeccfe8` | 13572 | contact | 180 | 352 | 759 | 26 | 9195.56 |
| `FLMOnly/DOGFITE.FLM` | `df1996a8` | 5993 | contact | 2 | 7 | 376 | 3 | 2.84 |
| `FLMOnly/DOUG.FLM` | `09127929` | 354 | framed | 0 | 75 | 219 | 0 | 0.00 |
| `FLMOnly/DRAGRACE.FLM` | `b02c2d6d` | 1104 | contact | 16 | 41 | 175 | 8 | 257.98 |
| `FLMOnly/DRIVEIN.FLM` | `879b7f51` | 435 | contact | 6 | 6 | 129 | 2 | 0.00 |
| `FLMOnly/DRIVING.FLM` | `77d425cc` | 9774 | contact | 110 | 232 | 288 | 6 | 1608.73 |
| `FLMOnly/ELECTRO.FLM` | `9a6818e2` | 34107 | contact | 866 | 1207 | 2675 | 126 | 319664.50 |
| `FLMOnly/ESC-DTH.FLM` | `b7b18dcf` | 14717 | contact | 11 | 20 | 299 | 7 | 24383.69 |
| `FLMOnly/ESCAPE.FLM` | `62e65415` | 1780 | contact | 73 | 144 | 447 | 7 | 623.05 |
| `FLMOnly/FARMAN1.FLM` | `6fd18750` | 921 | contact | 2 | 12 | 121 | 2 | 7.37 |
| `FLMOnly/FIELD.FLM` | `5dc7b172` | 2250 | contact | 72 | 85 | 126 | 8 | 966.11 |
| `FLMOnly/FIGHT.FLM` | `bbbb7911` | 26939 | contact | 42 | 120 | 3707 | 160 | 41093.33 |
| `FLMOnly/FIND&HIT.FLM` | `eaee382b` | 3401 | framed | 0 | 0 | 37 | 0 | 0.00 |
| `FLMOnly/FLYBY.FLM` | `491d09ce` | 3980 | contact | 5 | 18 | 133 | 31 | 1042.74 |
| `FLMOnly/FLYTHRU.FLM` | `9855835c` | 1470 | contact | 1 | 0 | 127 | 5 | 0.00 |
| `FLMOnly/FUGITIVE.FLM` | `7275c913` | 6994 | contact | 8 | 8 | 92 | 33 | 26626.02 |
| `FLMOnly/FUTURE.FLM` | `10bf64c3` | 7825 | contact | 44 | 53 | 442 | 17 | 12824.61 |
| `FLMOnly/HANG.FLM` | `cfcd8407` | 3134 | framed | 0 | 0 | 2043 | 0 | 0.00 |
| `FLMOnly/HAUNTED.FLM` | `d116e64a` | 5464 | contact | 36 | 107 | 375 | 47 | 53104.60 |
| `FLMOnly/HAWK.FLM` | `19ab479a` | 3955 | contact | 11 | 18 | 78 | 12 | 1558.86 |
| `FLMOnly/HAWK2.FLM` | `923e13ba` | 5399 | ground | 0 | 0 | 60 | 40 | 1690.53 |
| `FLMOnly/HENGE.FLM` | `ebea7ee9` | 1335 | contact | 5 | 14 | 57 | 8 | 147.30 |
| `FLMOnly/HISTOFLY.FLM` | `d30626ad` | 56387 | contact | 54 | 201 | 3738 | 197 | 292209.09 |
| `FLMOnly/HUNT1.FLM` | `880d7b93` | 22972 | contact | 571 | 801 | 1725 | 138 | 56377.67 |
| `FLMOnly/JASON.FLM` | `229ae5aa` | 10463 | contact | 10 | 24 | 223 | 19 | 1304.06 |
| `FLMOnly/JOHNSON2.FLM` | `6d0751af` | 2052 | contact | 1 | 0 | 54 | 7 | 692.33 |
| `FLMOnly/LAXCRACH.FLM` | `f5517449` | 9119 | contact | 19 | 28 | 89 | 13 | 646.25 |
| `FLMOnly/LIBERTY.FLM` | `9a8ebd98` | 11915 | contact | 23 | 29 | 643 | 58 | 29718.03 |
| `FLMOnly/LIMITS.FLM` | `4bdbec99` | 6705 | contact | 42 | 73 | 107 | 12 | 0.00 |
| `FLMOnly/MACCIDEN.FLM` | `98cac6d7` | 4020 | ground | 0 | 0 | 29 | 12 | 35.71 |
| `FLMOnly/MAILTRCK.FLM` | `2860920b` | 1985 | contact | 19 | 38 | 103 | 36 | 1385.29 |
| `FLMOnly/MAMMOTH.FLM` | `b0a072d0` | 15634 | contact | 502 | 674 | 1703 | 164 | 430452.19 |
| `FLMOnly/MAMMOTH2.FLM` | `2d56de5f` | 19709 | contact | 1593 | 2507 | 2657 | 230 | 1003876.81 |
| `FLMOnly/MICROSFT.FLM` | `4f9d3c0f` | 15977 | contact | 414 | 926 | 1670 | 110 | 165361.64 |
| `FLMOnly/MISSION.FLM` | `9e4c9f20` | 29421 | contact | 18 | 26 | 206 | 85 | 106072.29 |
| `FLMOnly/MISSLE.FLM` | `3fe6124c` | 4405 | ground | 0 | 0 | 66 | 21 | 39.18 |
| `FLMOnly/MOVIE.FLM` | `cff9b4cc` | 578 | contact | 45 | 100 | 202 | 23 | 116.79 |
| `FLMOnly/NIMITZ.FLM` | `fd14fb10` | 22276 | contact | 65 | 60 | 1049 | 36 | 63681.86 |
| `FLMOnly/ODS1.FLM` | `27891745` | 6118 | contact | 146 | 265 | 511 | 44 | 6458.81 |
| `FLMOnly/PARAESCP.FLM` | `460ab06f` | 9109 | contact | 143 | 296 | 1153 | 22 | 50430.41 |
| `FLMOnly/PETRO.FLM` | `c1f21807` | 10904 | contact | 454 | 594 | 715 | 61 | 7383.03 |
| `FLMOnly/PHALYNX.FLM` | `e123a9a1` | 2621 | ground | 0 | 0 | 1 | 6 | 1799.19 |
| `FLMOnly/PITTS.FLM` | `023936ae` | 8402 | contact | 7 | 17 | 677 | 10 | 14261.09 |
| `FLMOnly/PLANET.FLM` | `899fa48a` | 3173 | contact | 2 | 16 | 25 | 13 | 241.46 |
| `FLMOnly/POLICE.FLM` | `e090ba6b` | 8580 | contact | 493 | 578 | 1761 | 16 | 13931.60 |
| `FLMOnly/PONCE.FLM` | `908a8233` | 3686 | contact | 13 | 33 | 303 | 17 | 16900.00 |
| `FLMOnly/POST.FLM` | `45f9af0b` | 999 | framed | 0 | 0 | 112 | 0 | 0.00 |
| `FLMOnly/PRE-MTK.FLM` | `595670a9` | 4151 | contact | 210 | 593 | 654 | 11 | 9381.01 |
| `FLMOnly/PREVIEW.FLM` | `1c82ae07` | 1354 | contact | 5 | 2 | 43 | 12 | 365.30 |
| `FLMOnly/PREVW.FLM` | `a26610ae` | 3369 | contact | 93 | 281 | 876 | 191 | 792248.19 |
| `FLMOnly/PSYBUS.FLM` | `e9aa48d0` | 3122 | contact | 21 | 30 | 282 | 11 | 303.70 |
| `FLMOnly/RAID.FLM` | `26190207` | 17165 | contact | 37 | 106 | 882 | 18 | 24077.78 |
| `FLMOnly/REALISM.FLM` | `2782839e` | 11574 | contact | 21 | 17 | 46 | 33 | 5649.03 |
| `FLMOnly/REMOTE.FLM` | `5e91ae08` | 4762 | contact | 1 | 14 | 342 | 2 | 0.00 |
| `FLMOnly/REMOTE3.FLM` | `9bfbc063` | 2600 | contact | 4 | 19 | 471 | 1 | 0.00 |
| `FLMOnly/RENEGADE.FLM` | `b02827b1` | 11888 | contact | 19 | 35 | 208 | 72 | 115181.79 |
| `FLMOnly/REV2PREV.FLM` | `03a4073c` | 7684 | contact | 364 | 510 | 1279 | 41 | 97247.27 |
| `FLMOnly/ROD.FLM` | `443f4155` | 302 | contact | 62 | 65 | 45 | 18 | 2482.01 |
| `FLMOnly/SAVAGES.FLM` | `6ac692c6` | 8018 | contact | 20 | 48 | 178 | 33 | 2902.97 |
| `FLMOnly/SCOUT.FLM` | `c0f38d5d` | 12610 | contact | 7 | 16 | 405 | 25 | 138978.81 |
| `FLMOnly/SHUTTLE.FLM` | `e388f70e` | 7802 | contact | 21 | 32 | 115 | 7 | 1649.24 |
| `FLMOnly/SILVERFL.FLM` | `5ff7e535` | 6586 | contact | 6 | 10 | 179 | 1 | 330.06 |
| `FLMOnly/SMASH.FLM` | `ffa67cf3` | 1791 | contact | 1 | 6 | 27 | 16 | 0.03 |
| `FLMOnly/SPY1.FLM` | `592e674c` | 12800 | contact | 20 | 21 | 119 | 7 | 1728.82 |
| `FLMOnly/SR71.FLM` | `3ec34cf5` | 1732 | contact | 1 | 3 | 86 | 5 | 527.16 |
| `FLMOnly/SR71FLM.FLM` | `fe3b99f1` | 11718 | contact | 18 | 26 | 260 | 7 | 2257.40 |
| `FLMOnly/STALK.FLM` | `edf9ad69` | 5710 | contact | 125 | 206 | 310 | 49 | 284181.34 |
| `FLMOnly/STORMDX.FLM` | `df86ab35` | 2344 | ground | 0 | 0 | 82 | 68 | 313.84 |
| `FLMOnly/SUNDRIVE.FLM` | `cb23338a` | 15062 | contact | 482 | 572 | 888 | 49 | 104365.47 |
| `FLMOnly/TAKEADIP.FLM` | `f095e72a` | 6268 | contact | 4 | 2 | 50 | 14 | 3297.41 |
| `FLMOnly/TARGDC10.FLM` | `641ff158` | 2496 | contact | 7 | 8 | 60 | 4 | 270.74 |
| `FLMOnly/TAXI-OFF.FLM` | `3ab6e72a` | 13589 | contact | 51 | 60 | 79 | 16 | 24625.21 |
| `FLMOnly/TG-TRAV.FLM` | `4f5b13af` | 10424 | contact | 12 | 12 | 152 | 56 | 253.56 |
| `FLMOnly/THECHASE.FLM` | `326ad71c` | 14820 | contact | 471 | 639 | 1300 | 44 | 72306.99 |
| `FLMOnly/TIMINTRO.FLM` | `e88eddf6` | 2243 | contact | 8 | 31 | 448 | 3 | 277.99 |
| `FLMOnly/TLL.FLM` | `7237f278` | 7436 | contact | 25 | 37 | 228 | 10 | 18477.21 |
| `FLMOnly/TOPGUN.FLM` | `a79bebdb` | 8723 | contact | 5 | 4 | 52 | 2 | 0.05 |
| `FLMOnly/TOXO.FLM` | `83b79cb7` | 15637 | contact | 425 | 579 | 889 | 156 | 67154.73 |
| `FLMOnly/TRAINA.FLM` | `6769d737` | 12334 | contact | 218 | 335 | 419 | 112 | 31888.45 |
| `FLMOnly/TRIP.FLM` | `56f68c53` | 22550 | contact | 635 | 772 | 806 | 77 | 999616.38 |
| `FLMOnly/TUTORIAL.FLM` | `a6adc7c5` | 1163 | contact | 7 | 10 | 182 | 6 | 326.25 |
| `FLMOnly/UFO.FLM` | `128a3d9c` | 2702 | framed | 0 | 0 | 14 | 4 | 8.25 |
| `FLMOnly/UFO2.FLM` | `0c83333c` | 9473 | contact | 8 | 8 | 94 | 18 | 60947.26 |
| `FLMOnly/VIETWAR.FLM` | `7ad2e582` | 5740 | contact | 30 | 116 | 1945 | 17 | 21476.11 |
| `FLMOnly/WAR.FLM` | `a6d0aa67` | 17438 | contact | 65 | 246 | 2861 | 192 | 425046.38 |
| `FLMOnly/WARGHOST.FLM` | `dc0d8178` | 8615 | contact | 19 | 47 | 372 | 2 | 131.36 |
| `FLMOnly/XMAS.FLM` | `2663023d` | 12462 | contact | 408 | 460 | 579 | 67 | 107027.11 |
| `FLMOnly/YTINTRO.FLM` | `0c408cfb` | 1113 | framed | 0 | 4 | 8 | 0 | 0.00 |
| `MultiFLM/ID5/ID5.FLM` | `9f67721e` | 41700 | contact | 355 | 468 | 598 | 251 | 243517.62 |
| `MultiFLM/ID5/ID5-2.FLM` | `197c1727` | 38187 | contact | 88 | 187 | 880 | 243 | 244557.55 |
| `MultiFLM/Intruder/INTRUD2.FLM` | `a3f80263` | 17353 | contact | 137 | 135 | 784 | 137 | 264033.88 |
| `MultiFLM/Intruder/INTRUD3.FLM` | `201ef637` | 14049 | contact | 173 | 259 | 466 | 91 | 21155.01 |
| `MultiFLM/Intruder/INTRUDER.FLM` | `21ab8266` | 17715 | contact | 134 | 126 | 518 | 155 | 165655.61 |
| `MultiFLM/LaborDay/Arbor1.flm` | `b102d6bf` | 15150 | contact | 26 | 39 | 505 | 154 | 222830.95 |
| `MultiFLM/LaborDay/Arbor2.flm` | `6e0aa022` | 15500 | contact | 9 | 24 | 809 | 164 | 554902.81 |
| `MultiFLM/LaborDay/FLAGDAY1.FLM` | `f95f8fe4` | 26131 | contact | 766 | 223 | 1084 | 269 | 292788.41 |
| `MultiFLM/LaborDay/FLAGDAY2.FLM` | `af40d5e9` | 30300 | contact | 61 | 103 | 930 | 315 | 1218318.62 |
| `MultiFLM/LaborDay/LD2-FNL.FLM` | `9adf5d22` | 36150 | contact | 78 | 61 | 729 | 84 | 173073.52 |
| `FLMUsnd/MIGDeath/MIGDEATH.FLM` | `ead68c46` | 20747 | contact | 24 | 22 | 196 | 12 | 658.19 |
| `MultiFLM/PittJet/PITJET3A.FLM` | `a2b279f2` | 7487 | contact | 45 | 427 | 4460 | 41 | 22133.35 |
| `MultiFLM/PittJet/PITJET3B.FLM` | `57151efe` | 16560 | contact | 57 | 263 | 1335 | 124 | 34495.32 |
| `MultiFLM/PittJet/PITTJET1.FLM` | `cb6296fd` | 22158 | contact | 328 | 486 | 820 | 109 | 288027.00 |
| `MultiFLM/PittJet/PITTJET2.FLM` | `54b34d5b` | 16420 | contact | 57 | 199 | 3248 | 121 | 35069.72 |
| `FLMUsnd/Return/RETURN.FLM` | `95cdba1b` | 24401 | contact | 208 | 483 | 2372 | 163 | 292866.88 |
| `MultiFLM/SZilla/PROMOZ.FLM` | `8684442f` | 2407 | contact | 12 | 13 | 237 | 8 | 1.08 |
| `MultiFLM/SZilla/SZ1.FLM` | `94ea7b0b` | 11324 | contact | 177 | 265 | 734 | 74 | 195386.08 |
| `MultiFLM/SZilla/SZ2.FLM` | `d4484c0f` | 12546 | contact | 384 | 505 | 1139 | 285 | 682600.75 |
| `MultiFLM/SZilla/SZ3.FLM` | `4ccd099d` | 9861 | contact | 308 | 482 | 920 | 308 | 239484.62 |
| `MultiFLM/SZilla/SZ3PROMO.FLM` | `35328119` | 1957 | contact | 118 | 211 | 561 | 139 | 470938.12 |
| `MultiFLM/SZilla/SZ4.FLM` | `d352a188` | 7625 | contact | 3926 | 82 | 292 | 99 | 104949.86 |
| `MultiFLM/SZilla/SZPROMO.FLM` | `f72548aa` | 1715 | contact | 43 | 51 | 463 | 72 | 257696.59 |
| `MultiFLM/TWars/TW1-1.FLM` | `d4ac1951` | 24402 | contact | 72 | 172 | 576 | 107 | 77992.35 |
| `MultiFLM/TWars/TW1-2.FLM` | `709c1686` | 24723 | contact | 34 | 71 | 329 | 147 | 131037.08 |
| `MultiFLM/TWars/TW1-3.FLM` | `a7386ad5` | 22738 | contact | 13 | 59 | 425 | 113 | 175068.09 |
| `MultiFLM/TWars/TW1-4.FLM` | `a636a6d8` | 30761 | contact | 2 | 41 | 112 | 82 | 73656.56 |
| `MultiFLM/TWars/TWPREV.FLM` | `9211e53e` | 1675 | ground | 0 | 0 | 5 | 2 | 39226.89 |
| `MultiFLM/TWars2/A.FLM` | `aeadd9eb` | 10064 | ground | 0 | 0 | 136 | 1 | 612.35 |
| `MultiFLM/TWars2/B.FLM` | `f13526b9` | 14628 | contact | 1 | 0 | 264 | 81 | 0.00 |
| `MultiFLM/TWars2/C.FLM` | `51a54d58` | 9705 | contact | 1 | 0 | 162 | 26 | 15876.49 |
| `MultiFLM/TWars2/D.FLM` | `213c8310` | 22479 | ground | 0 | 0 | 19 | 55 | 425.09 |
| `MultiFLM/TWars2/E.FLM` | `04352e25` | 17743 | framed | 0 | 0 | 1 | 1 | 0.00 |
| `MultiFLM/TWars2/E3TEASER.FLM` | `eea63c4f` | 9170 | contact | 4 | 28 | 357 | 44 | 14250.42 |
| `MultiFLM/TWars2/EP2P2.FLM` | `31d1c8a9` | 4725 | ground | 0 | 0 | 86 | 3 | 1224.70 |
| `MultiFLM/TWars2/F.FLM` | `659e5189` | 15918 | contact | 38 | 97 | 726 | 90 | 108770.59 |
| `MultiFLM/TWars2/G.FLM` | `7d1cc9a4` | 8387 | contact | 1 | 0 | 85 | 1 | 0.01 |
| `MultiFLM/TWars2/H.FLM` | `6f5e4f31` | 18100 | contact | 69 | 96 | 649 | 87 | 185440.95 |
| `MultiFLM/TWars2/I.FLM` | `0e304756` | 19439 | contact | 858 | 1264 | 1646 | 71 | 136440.09 |
| `MultiFLM/TWars2/J.FLM` | `fb79e40b` | 11379 | contact | 1 | 7 | 321 | 39 | 1012.72 |
| `MultiFLM/TWars2/K.FLM` | `f654e764` | 7160 | framed | 0 | 0 | 8 | 15 | 0.00 |
| `MultiFLM/TWars2/L.FLM` | `984f0987` | 20096 | contact | 135 | 27 | 384 | 77 | 25259.87 |
| `MultiFLM/TWars2/M.FLM` | `7b7cf721` | 6666 | contact | 1 | 0 | 99 | 2 | 0.00 |
| `MultiFLM/TWars2/N.FLM` | `ece696b1` | 6318 | ground | 0 | 2 | 35 | 37 | 294.99 |
| `MultiFLM/TWars2/O.FLM` | `ea666eb9` | 18386 | framed | 0 | 0 | 15 | 51 | 0.13 |
| `MultiFLM/TWars2/P.FLM` | `8b439d1d` | 9235 | ground | 0 | 0 | 10 | 6 | 1344.21 |
| `MultiFLM/TWars2/Q.FLM` | `1c7add80` | 15000 | ground | 0 | 0 | 25 | 73 | 29545.67 |
| `MultiFLM/TWars2/R.FLM` | `80cee388` | 10700 | framed | 0 | 0 | 14 | 146 | 0.00 |
| `MultiFLM/TWars2/S.FLM` | `e29184a2` | 13885 | framed | 0 | 0 | 1 | 0 | 0.00 |
| `MultiFLM/TWars2/T.FLM` | `a7119619` | 10885 | framed | 0 | 0 | 13 | 71 | 0.00 |
| `MultiFLM/TWars2/U.FLM` | `346bfa47` | 21000 | ground | 0 | 0 | 11 | 74 | 51053.81 |
| `MultiFLM/TWars2/X.FLM` | `c2340a29` | 3000 | ground | 0 | 0 | 0 | 3 | 102.40 |
| `MultiFLM/UFOAct2/BRIEFING.FLM` | `41db8693` | 2508 | ground | 0 | 0 | 0 | 7 | 254.55 |
| `MultiFLM/UFOAct2/DEVSCN23.FLM` | `7dbd5bc0` | 5577 | ground | 0 | 0 | 0 | 40 | 266.92 |
| `MultiFLM/UFOAct2/PART01D.FLM` | `313b4c0c` | 21131 | contact | 385 | 324 | 532 | 101 | 147995.56 |
| `MultiFLM/UFOAct2/PART02B.FLM` | `f605ed28` | 8636 | framed | 0 | 0 | 59 | 4 | 0.00 |
| `MultiFLM/Unknown/SOLDIER.FLM` | `d5044faa` | 21872 | contact | 216 | 259 | 873 | 198 | 40146.85 |
| `MultiFLM/Unknown/THE.FLM` | `732ea740` | 23728 | contact | 233 | 486 | 1531 | 366 | 250801.59 |
| `MultiFLM/Unknown/UNKNOWN.FLM` | `26207aa5` | 27704 | contact | 329 | 935 | 2296 | 265 | 226366.20 |
| `NewPLAY/Vault/2000AD.FLM` | `cf80b6a6` | 17019 | contact | 101 | 870 | 1050 | 103 | 30666.20 |
| `NewPLAY/Vault/ACCIDENT.FLM` | `2786ba7d` | 20998 | contact | 161 | 279 | 1369 | 233 | 317542.00 |
| `NewPLAY/Vault/AFTERBRN.FLM` | `7d2431a2` | 14450 | contact | 38 | 62 | 566 | 45 | 14339.31 |
| `OldPLAY/Vault/AIRHEAD.FLM` | `581a2edb` | 1150 | free | 0 | 0 | 0 | 0 | 0.00 |
| `OldPLAY/Vault/AIRPORT.FLM` | `4323f36f` | 4380 | contact | 4 | 8 | 104 | 1 | 178.73 |
| `NewPLAY/Vault/AIRSHOW.FLM` | `acd85402` | 6912 | contact | 13 | 18 | 536 | 23 | 6729.87 |
| `NewPLAY/Vault/APPROACH.FLM` | `dd5af3a0` | 4484 | contact | 8 | 12 | 93 | 4 | 373.94 |
| `NewPLAY/Vault/ASESINO.FLM` | `d0091be0` | 14168 | contact | 29 | 38 | 248 | 217 | 242214.38 |
| `OldPLAY/Vault/AWACS747.FLM` | `8321a354` | 3902 | contact | 9 | 16 | 70 | 7 | 1437.52 |
| `OldPLAY/Vault/BACKSTAB.FLM` | `33d2d023` | 62631 | contact | 1121 | 1955 | 3063 | 252 | 341088.38 |
| `OldPLAY/Vault/BALANC.FLM` | `aa1975a3` | 3557 | contact | 23 | 53 | 891 | 22 | 154.64 |
| `NewPLAY/Vault/BALLOON.FLM` | `e09ef7b1` | 1192 | framed | 0 | 1 | 58 | 1 | 0.14 |
| `OldPLAY/Vault/BARN.FLM` | `e1d91b50` | 1971 | contact | 7 | 11 | 188 | 8 | 372.13 |
| `OldPLAY/Vault/BEARS.FLM` | `3ac59194` | 23735 | contact | 172 | 382 | 187 | 29 | 1707222.50 |
| `NewPLAY/Vault/BIKE1.FLM` | `280b100b` | 2170 | contact | 5 | 3 | 80 | 9 | 882.25 |
| `OldPLAY/Vault/BILLY1.FLM` | `3f855cff` | 949 | contact | 6 | 12 | 186 | 4 | 348.14 |
| `NewPLAY/Vault/BOBWRLD1.FLM` | `bc22e4e7` | 5274 | contact | 86 | 168 | 337 | 80 | 118688.27 |
| `OldPLAY/Vault/BOMB.FLM` | `c989bd08` | 3730 | contact | 44 | 91 | 384 | 9 | 163.56 |
| `OldPLAY/Vault/BOMBING.FLM` | `42265e85` | 2764 | contact | 9 | 9 | 17 | 16 | 351.47 |
| `OldPLAY/Vault/BOMRUN.FLM` | `518a9292` | 4857 | contact | 13 | 128 | 964 | 33 | 3685.17 |
| `NewPLAY/Vault/BOZTRLR.FLM` | `3dad287f` | 4257 | contact | 261 | 384 | 949 | 1231 | 1486.81 |
| `OldPLAY/Vault/BRETT.FLM` | `0e47eb6e` | 1432 | contact | 87 | 186 | 411 | 7 | 839.88 |
| `NewPLAY/Vault/BRNSTRM.FLM` | `514fe2eb` | 15370 | contact | 9 | 9 | 152 | 18 | 1027.46 |
| `NewPLAY/Vault/BRNTRICK.FLM` | `151b29bd` | 1179 | contact | 6 | 14 | 159 | 3 | 212.20 |
| `OldPLAY/Vault/BUSDRIVR.FLM` | `716be309` | 1892 | contact | 51 | 79 | 448 | 8 | 217.51 |
| `NewPLAY/Vault/CAMERA.FLM` | `395d5cd9` | 4218 | contact | 417 | 559 | 991 | 50 | 14084.54 |
| `NewPLAY/Vault/CAN.FLM` | `927a616c` | 2261 | contact | 6 | 5 | 62 | 1 | 0.00 |
| `NewPLAY/Vault/CARAD.FLM` | `473a6c42` | 3144 | contact | 231 | 332 | 433 | 13 | 1917.48 |
| `NewPLAY/Vault/CARRIER.FLM` | `13aec7c9` | 6878 | contact | 6 | 10 | 37 | 7 | 1190.51 |
| `OldPLAY/Vault/CHASEP1.FLM` | `2ce93ef5` | 6775 | contact | 32 | 53 | 224 | 48 | 42858.63 |
| `NewPLAY/Vault/COL7.FLM` | `77e9d7b9` | 13994 | contact | 23 | 62 | 1240 | 57 | 21771.20 |
| `NewPLAY/Vault/COLORS.FLM` | `0f32e122` | 1050 | framed | 0 | 0 | 23 | 3 | 0.00 |
| `NewPLAY/Vault/COPTER.FLM` | `5726a875` | 6449 | contact | 5 | 8 | 99 | 1 | 253.56 |
| `NewPLAY/Vault/COWS.FLM` | `482c3f42` | 36012 | contact | 551 | 902 | 2934 | 151 | 269660.62 |
| `NewPLAY/Vault/CPROMO.FLM` | `ad393558` | 1320 | framed | 0 | 0 | 1 | 10 | 0.00 |
| `NewPLAY/Vault/CPU_ACT1.FLM` | `be667238` | 29305 | contact | 539 | 931 | 954 | 106 | 186157.62 |
| `NewPLAY/Vault/CPU_CRED.FLM` | `048a267c` | 1750 | contact | 64 | 6 | 2 | 2 | 0.00 |
| `NewPLAY/Vault/CRISMAS.FLM` | `2e857203` | 6000 | free | 0 | 0 | 0 | 2 | 11.44 |
| `NewPLAY/Vault/CTRY.FLM` | `5944bc24` | 1342 | contact | 4 | 14 | 126 | 2 | 71.69 |
| `OldPLAY/Vault/DAGS09.FLM` | `9aac26e0` | 3237 | contact | 5 | 9 | 75 | 1 | 260.86 |
| `OldPLAY/Vault/DC10.FLM` | `793ac90f` | 15813 | contact | 8 | 16 | 194 | 2 | 232.13 |
| `NewPLAY/Vault/DEAN.FLM` | `1da40b94` | 6838 | ground | 0 | 1 | 291 | 168 | 427.23 |
| `NewPLAY/Vault/DING.FLM` | `45885c92` | 15840 | contact | 10 | 14 | 91 | 4 | 432.03 |
| `NewPLAY/Vault/DINGHEAD.FLM` | `b0fdf6d2` | 20645 | contact | 48 | 90 | 317 | 33 | 54853.48 |
| `OldPLAY/Vault/DRUGLORD.FLM` | `602df774` | 6000 | contact | 3 | 23 | 463 | 41 | 619.03 |
| `NewPLAY/Vault/ELITE221.FLM` | `81f41be4` | 6523 | contact | 3 | 20 | 632 | 8 | 17.97 |
| `NewPLAY/Vault/EXPLODE.FLM` | `f215993e` | 1100 | ground | 0 | 0 | 23 | 18 | 181.69 |
| `NewPLAY/Vault/EXTREME.FLM` | `b9717249` | 6802 | contact | 349 | 510 | 601 | 29 | 42099.75 |
| `OldPLAY/Vault/F15.FLM` | `a20451dc` | 7000 | contact | 8 | 15 | 369 | 24 | 1787.19 |
| `OldPLAY/Vault/F162.FLM` | `c57653d2` | 1770 | contact | 4 | 4 | 298 | 3 | 993.42 |
| `NewPLAY/Vault/Factoryb.flm` | `9bd162de` | 2312 | contact | 16 | 15 | 179 | 4 | 31.55 |
| `OldPLAY/Vault/FARMWAR.FLM` | `1dc348c4` | 2069 | contact | 3 | 9 | 118 | 24 | 248.80 |
| `NewPLAY/Vault/FINAL-PR.FLM` | `7abf4a9d` | 11711 | contact | 352 | 513 | 746 | 30 | 42085.05 |
| `NewPLAY/Vault/FLASH.FLM` | `c9e64489` | 37434 | contact | 3191 | 537 | 2506 | 152 | 190198.42 |
| `NewPLAY/Vault/FLIP.FLM` | `f8f32dbe` | 1802 | contact | 1 | 1 | 8 | 19 | 38.68 |
| `OldPLAY/Vault/FLYARCH.FLM` | `519de13b` | 2886 | contact | 1 | 1 | 64 | 7 | 0.00 |
| `NewPLAY/Vault/FREEWAY.FLM` | `eaf8cb95` | 2479 | contact | 182 | 480 | 538 | 98 | 5631.90 |
| `OldPLAY/Vault/HAHA.FLM` | `aaa8103e` | 3339 | contact | 12 | 11 | 107 | 14 | 801.18 |
| `OldPLAY/Vault/HANGIN.FLM` | `e375436c` | 4009 | contact | 8631 | 80 | 215 | 16 | 46860.07 |
| `NewPLAY/Vault/HIGHWAYS.FLM` | `7e35947c` | 1122 | contact | 54 | 103 | 102 | 15 | 914.61 |
| `NewPLAY/Vault/INCOMMIN.FLM` | `d33aa069` | 14657 | contact | 52 | 245 | 923 | 79 | 4658.55 |
| `NewPLAY/Vault/INSURE1.FLM` | `6499e313` | 3015 | contact | 2 | 6 | 63 | 15 | 24.45 |
| `NewPLAY/Vault/INSURE2.FLM` | `81fab058` | 4030 | contact | 2 | 2 | 36 | 29 | 15981.01 |
| `NewPLAY/Vault/INTRO.FLM` | `8dc8dd61` | 3822 | contact | 2 | 4 | 263 | 38 | 861.49 |
| `NewPLAY/Vault/ISLAND1.FLM` | `5aa79e2a` | 6396 | framed | 0 | 0 | 7 | 1 | 0.00 |
| `NewPLAY/Vault/JOYRIDE.FLM` | `fb34b638` | 11704 | contact | 152 | 304 | 579 | 41 | 15629.19 |
| `NewPLAY/Vault/JURASSIC.FLM` | `b0268195` | 11930 | contact | 320 | 261 | 641 | 108 | 414285.91 |
| `NewPLAY/Vault/JW-PREV.FLM` | `f9e16164` | 4267 | contact | 1 | 0 | 54 | 13 | 11742.77 |
| `OldPLAY/Vault/KACKTUS.FLM` | `5540b63a` | 8558 | contact | 3 | 5 | 175 | 34 | 1780.80 |
| `OldPLAY/Vault/LAND.FLM` | `f05bed9b` | 1136 | contact | 7 | 10 | 210 | 9 | 321.49 |
| `OldPLAY/Vault/LOCATION.FLM` | `577e8ae2` | 8266 | contact | 13 | 298 | 2464 | 6 | 0.09 |
| `OldPLAY/Vault/MAXX1.FLM` | `055f3de1` | 15498 | contact | 14 | 59 | 772 | 26 | 1541.42 |
| `NewPLAY/Vault/MIG.FLM` | `72b6bba1` | 1639 | contact | 2 | 1 | 136 | 1 | 0.00 |
| `NewPLAY/Vault/MORPROMO.FLM` | `9e3667c2` | 4747 | contact | 427 | 732 | 1282 | 320 | 1497849.50 |
| `OldPLAY/Vault/MOTOR1.FLM` | `88f018d7` | 3492 | contact | 14 | 29 | 163 | 9 | 2074.77 |
| `NewPLAY/Vault/NATIVITY.FLM` | `aad7c528` | 9001 | contact | 1244 | 272 | 613 | 46 | 130466.33 |
| `NewPLAY/Vault/NEWFX.FLM` | `d8415dce` | 2522 | contact | 2 | 1 | 182 | 10 | 5638.80 |
| `NewPLAY/Vault/NEWPART3.FLM` | `591482b8` | 17190 | contact | 2 | 3 | 82 | 23 | 126.84 |
| `NewPLAY/Vault/OPENING.FLM` | `523298bb` | 8103 | framed | 0 | 0 | 1 | 1 | 0.00 |
| `OldPLAY/Vault/P38ATACK.FLM` | `76bdb148` | 3389 | contact | 11 | 16 | 61 | 22 | 353.88 |
| `OldPLAY/Vault/PEARL.FLM` | `846e6f63` | 5025 | contact | 14 | 13 | 174 | 10 | 266.07 |
| `NewPLAY/Vault/PEARLTRA.FLM` | `83ff5ef7` | 3497 | contact | 69 | 82 | 637 | 158 | 814109.94 |
| `OldPLAY/Vault/PICKUP.FLM` | `9e673a3a` | 6841 | contact | 4 | 8 | 527 | 14 | 146.28 |
| `OldPLAY/Vault/PMENOPRN.FLM` | `c2eeef02` | 13181 | contact | 28 | 81 | 397 | 47 | 76499.06 |
| `OldPLAY/Vault/POE3.FLM` | `3960baa7` | 15209 | contact | 133 | 321 | 581 | 81 | 130148.95 |
| `OldPLAY/Vault/POE4.FLM` | `ab983e37` | 3721 | contact | 24 | 65 | 381 | 68 | 87814.40 |
| `OldPLAY/Vault/POE5.FLM` | `df6b489b` | 13847 | contact | 267 | 348 | 701 | 90 | 204103.27 |
| `OldPLAY/Vault/PONCA.FLM` | `2a1c5ae8` | 19632 | contact | 207 | 316 | 961 | 72 | 416819.97 |
| `OldPLAY/Vault/PONCB.FLM` | `4f34122a` | 20029 | contact | 108 | 144 | 892 | 89 | 243839.41 |
| `OldPLAY/Vault/PREV.FLM` | `7197320a` | 1686 | contact | 52 | 32 | 402 | 105 | 158448.56 |
| `NewPLAY/Vault/PREV2.FLM` | `b4f1725f` | 1741 | contact | 83 | 65 | 324 | 114 | 708377.50 |
| `NewPLAY/Vault/PROMO.FLM` | `1afe5b0e` | 7108 | ground | 0 | 0 | 126 | 11 | 1805.20 |
| `NewPLAY/Vault/Qfiles.flm` | `780cec0a` | 19959 | contact | 681 | 938 | 1218 | 136 | 987638.88 |
| `OldPLAY/Vault/RACE.FLM` | `20e11066` | 18193 | contact | 1163 | 1441 | 2084 | 120 | 60756.87 |
| `NewPLAY/Vault/RAMPAGE.FLM` | `3d4a02a7` | 3018 | contact | 16 | 34 | 453 | 66 | 158736.98 |
| `NewPLAY/Vault/Real.flm` | `5d190c89` | 3812 | contact | 13 | 16 | 35 | 40 | 10741.60 |
| `NewPLAY/Vault/REDALERT.FLM` | `757a5d90` | 15558 | contact | 25 | 26 | 87 | 24 | 14727.82 |
| `NewPLAY/Vault/REDB.FLM` | `d17be7ef` | 15472 | contact | 586 | 1109 | 1206 | 126 | 174101.69 |
| `OldPLAY/Vault/REECE.FLM` | `fa0aff51` | 4347 | contact | 313 | 177 | 368 | 228 | 211810.09 |
| `NewPLAY/Vault/RES.FLM` | `f22fe8b6` | 22364 | contact | 191 | 241 | 983 | 169 | 312644.16 |
| `NewPLAY/Vault/REVENG2.FLM` | `9ef39ac0` | 13669 | contact | 123 | 244 | 1153 | 41 | 60919.35 |
| `NewPLAY/Vault/REVENGE.FLM` | `34e943c2` | 23157 | contact | 354 | 638 | 4930 | 80 | 365317.59 |
| `OldPLAY/Vault/ROSWELL.FLM` | `c1be5a94` | 15989 | contact | 17 | 47 | 563 | 19 | 4013.07 |
| `OldPLAY/Vault/RUMBLCOP.FLM` | `96757a2c` | 8155 | contact | 459 | 609 | 1431 | 130 | 179541.56 |
| `NewPLAY/Vault/SABRTEST.FLM` | `16de7cd3` | 2051 | ground | 0 | 0 | 34 | 10 | 1276.26 |
| `NewPLAY/Vault/SANTA.FLM` | `aa0003d8` | 4305 | ground | 0 | 11 | 150 | 21 | 2627.32 |
| `NewPLAY/Vault/SCENE04.FLM` | `5516d9d8` | 7160 | contact | 2 | 2 | 56 | 2 | 0.00 |
| `NewPLAY/Vault/SFAPROMO.FLM` | `8baeaa2f` | 3631 | contact | 253 | 200 | 859 | 57 | 149521.25 |
| `NewPLAY/Vault/SIDEM1D.FLM` | `0ecf9f40` | 9802 | contact | 14 | 298 | 2527 | 16 | 0.09 |
| `NewPLAY/Vault/SIDEM2D.FLM` | `60e280f6` | 5923 | contact | 58 | 75 | 967 | 28 | 38900.48 |
| `NewPLAY/Vault/SIDEM2S.FLM` | `911fb2df` | 5923 | contact | 58 | 75 | 967 | 28 | 38900.48 |
| `NewPLAY/Vault/SIDEM3D.FLM` | `6b2249fe` | 21107 | contact | 49 | 59 | 1053 | 53 | 1329.52 |
| `NewPLAY/Vault/SIDEM3S.FLM` | `c272c9c0` | 21107 | contact | 49 | 59 | 1053 | 53 | 1329.52 |
| `NewPLAY/Vault/SIDM3AD.FLM` | `f163fc8b` | 8615 | contact | 25 | 31 | 939 | 15 | 886.33 |
| `NewPLAY/Vault/SIDM3BD.FLM` | `ade99596` | 5635 | contact | 21 | 27 | 198 | 13 | 423.64 |
| `NewPLAY/Vault/SIDM3CD.FLM` | `34f93a8b` | 6857 | contact | 8 | 2 | 116 | 24 | 19.55 |
| `NewPLAY/Vault/SIFA1.FLM` | `6023784b` | 15554 | contact | 482 | 722 | 1637 | 96 | 73144.16 |
| `NewPLAY/Vault/SIFA2.FLM` | `2e2d07a5` | 9806 | contact | 120 | 303 | 1113 | 143 | 163155.59 |
| `OldPLAY/Vault/SMUGGLE.FLM` | `68db1354` | 4592 | contact | 1 | 0 | 16 | 16 | 161.87 |
| `OldPLAY/Vault/SPDKLS_1.FLM` | `86814fb6` | 7943 | contact | 194 | 413 | 738 | 29 | 40251.60 |
| `NewPLAY/Vault/SPIDERCO.FLM` | `acc91f93` | 32051 | contact | 89 | 210 | 900 | 109 | 217667.09 |
| `NewPLAY/Vault/SPLANES.FLM` | `963ba7c1` | 1240 | framed | 0 | 0 | 8 | 1 | 0.00 |
| `NewPLAY/Vault/SR71GGX2.FLM` | `1791230e` | 4649 | contact | 3 | 5 | 91 | 0 | 0.00 |
| `OldPLAY/Vault/SR71UNDR.FLM` | `1b7a842d` | 665 | contact | 1 | 4 | 44 | 0 | 0.00 |
| `NewPLAY/Vault/STEALTH.FLM` | `837bf4a0` | 14104 | contact | 5 | 7 | 179 | 68 | 674.48 |
| `OldPLAY/Vault/STEALTHY.FLM` | `c27e8fc4` | 4048 | contact | 6 | 17 | 681 | 23 | 8136.67 |
| `NewPLAY/Vault/STUNTS.FLM` | `8a465527` | 12071 | contact | 76 | 154 | 707 | 127 | 332420.78 |
| `NewPLAY/Vault/SUNRISE.FLM` | `c7c7de9a` | 7773 | contact | 4 | 0 | 108 | 72 | 621.77 |
| `OldPLAY/Vault/T2.FLM` | `79a9cbd1` | 6310 | contact | 86 | 106 | 238 | 22 | 11358.23 |
| `NewPLAY/Vault/TACPREV.FLM` | `e3d832c4` | 4341 | contact | 1567 | 118 | 170 | 52 | 558351.38 |
| `NewPLAY/Vault/TAKELEAD.FLM` | `01ac1701` | 9254 | contact | 14 | 26 | 1055 | 23 | 2059.27 |
| `NewPLAY/Vault/TALISD.FLM` | `c1823e67` | 9754 | ground | 0 | 0 | 0 | 142 | 77011.36 |
| `NewPLAY/Vault/TANGO.FLM` | `da111e95` | 8430 | contact | 24 | 149 | 696 | 50 | 30569.17 |
| `NewPLAY/Vault/TEASER.FLM` | `72ef179b` | 4879 | contact | 60 | 382 | 643 | 192 | 991413.50 |
| `OldPLAY/Vault/TERMIN.FLM` | `9abb1ee8` | 1930 | contact | 5 | 5 | 161 | 0 | 0.00 |
| `NewPLAY/Vault/TERROR.FLM` | `f5b89ac0` | 48689 | contact | 312 | 479 | 906 | 269 | 232322.23 |
| `OldPLAY/Vault/THEM.FLM` | `a418ce54` | 31592 | contact | 170 | 223 | 813 | 209 | 266274.12 |
| `OldPLAY/Vault/THEM2.FLM` | `28e2b920` | 27867 | contact | 51 | 70 | 575 | 224 | 299156.38 |
| `NewPLAY/Vault/TOD.FLM` | `ec02ea6b` | 1417 | framed | 0 | 0 | 37 | 0 | 0.00 |
| `NewPLAY/Vault/TOTSED.FLM` | `06cf9569` | 36110 | contact | 78 | 187 | 598 | 69 | 442200.09 |
| `NewPLAY/Vault/TRAILER.FLM` | `2c1d60cd` | 2716 | contact | 4 | 6 | 208 | 6 | 1765.42 |
| `NewPLAY/Vault/TRAINTNL.FLM` | `43ea1c5f` | 1243 | contact | 54 | 138 | 174 | 9 | 1095.54 |
| `NewPLAY/Vault/ttrailer.flm` | `da5b9e04` | 7897 | contact | 210 | 141 | 232 | 67 | 251211.62 |
| `NewPLAY/Vault/TWISTPRE.FLM` | `d0588307` | 1995 | contact | 718 | 454 | 347 | 60 | 247279.81 |
| `NewPLAY/Vault/ULTRA.FLM` | `2f41f193` | 10944 | contact | 182 | 178 | 822 | 33 | 13800.00 |
| `NewPLAY/Vault/UNDERBRG.FLM` | `e7d6ea19` | 3279 | contact | 1 | 0 | 56 | 2 | 94.85 |
| `NewPLAY/Vault/UNIFORM.FLM` | `71c1e5dc` | 33562 | contact | 818 | 1490 | 2671 | 180 | 940806.75 |
| `NewPLAY/Vault/V-5.FLM` | `d4ab95c7` | 12050 | contact | 269 | 430 | 1002 | 154 | 226229.91 |
| `NewPLAY/Vault/VF-1S.FLM` | `0ee61bf4` | 4250 | contact | 13 | 26 | 628 | 14 | 4199.54 |
| `NewPLAY/Vault/WINGWLK.FLM` | `a3e3832f` | 2885 | contact | 122 | 233 | 716 | 24 | 405.07 |
| `OldPLAY/Vault/WOW#1.FLM` | `09a4c83c` | 32996 | contact | 219 | 306 | 730 | 65 | 570560.50 |
| `OldPLAY/Vault/WOW#2.FLM` | `296dfc20` | 22658 | contact | 26 | 71 | 84 | 44 | 181550.81 |
| `OldPLAY/Vault/WOW#3.FLM` | `c02b9522` | 28732 | contact | 299 | 485 | 778 | 106 | 78726.73 |
| `OldPLAY/Vault/WOW#4.FLM` | `68ffbc32` | 25868 | contact | 25 | 132 | 814 | 154 | 147955.62 |
| `OldPLAY/Vault/WW1.FLM` | `a488b2e0` | 7728 | contact | 6 | 56 | 1376 | 16 | 254.22 |
| `NewPLAY/Vault/X.FLM` | `732b5b13` | 20154 | contact | 17 | 23 | 327 | 119 | 1059.79 |
| `NewPLAY/Vault/XWING1.FLM` | `718f790b` | 207 | framed | 0 | 0 | 39 | 1 | 0.09 |
| `NewPLAY/Vault/XXX.FLM` | `acc2dbc7` | 6184 | contact | 1 | 0 | 143 | 27 | 17976.68 |
| `NewPLAY/Vault/YODA.FLM` | `24a570ba` | 13583 | contact | 48 | 102 | 719 | 200 | 144122.08 |
| `NewPLAY/Vault/ZEAEX1.FLM` | `a6eddc8a` | 4268 | contact | 1 | 3 | 75 | 2 | 0.08 |
| `OldPLAY/Vault/ZERO.FLM` | `71afeaed` | 5312 | contact | 9 | 17 | 40 | 18 | 9061.35 |
| `MultiFLM/Windstrm/TWISTE.FLM` | `c1e7a2ce` | 13919 | contact | 779 | 396 | 508 | 91 | 33198.48 |
| `MultiFLM/Windstrm/TWISTE2.FLM` | `5cec3ccd` | 12670 | contact | 205 | 262 | 408 | 87 | 99917.95 |

_Source: [2026-12-06: which films depend on exact island features](../../../work/2026-12/1840_map-contacts-verdicts/journal.md#2026-12-06-which-films-depend-on-exact-island-features)._

## Ruled out

None yet.

## Open questions

1. Whether a verdict of `contact` on a few placements (63 films touch 5 or fewer) needs those placements exact, or only an object of their size nearby: the counts do not say.
2. The community table has not been re-run on `0d99863`; the vault re-run is the only one at that commit.
