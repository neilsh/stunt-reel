# Journal

## 2026-12-02: The PLANES.RES tables are per-aircraft cockpit scripts that STUNT.EXE runs

**Question**: what `PLANES.RES` items `0x7F39`..`0x7F6F` hold, which code reads them, and whether item `m + 0x37` belongs to model `m`.

**Method**: on the unpatched retail build (`CLAUDE_CODE_REMOTE=true mise run cloud-session-start`), [`tables.py`](tables.py) printed each model's name (string `k + 1` of item `0x7F01`), its table's size and the table's first 17 words: `python3 -I tables.py <data root>/builds/unpatched/RES/PLANES.RES 0x7f4b 0x7f3a` (the trailing ids dump those two tables whole).
`cmp` showed the unpatched and patch3 `PLANES.RES` identical.
`STUNT.EXE` was read with `mise run re-tool -- disasm 0x0 0x14860 --image <data root>/builds/unpatched/STUNT.EXE` (the unpacked image; `DGROUP` is paragraph `0x1486`), following the callers of the RES loader `0x0D53`, the script entry `0x10C5`/`0x10CB` and the `cmp word [si+2],7Fxxh` sites; the jump table at `DS:0x0542` was read from the image `python.stunt_reel.unlzexe.unpack` returns.
A byte search for `8b 44 02 8a dc 80 e3 f0 80 fb 70 74` (the reader below) in both unpacked `STUNT.EXE` builds located it in each.
[`all_scan.py`](all_scan.py) listed the chunk ids of every `.ALL` under the data root (`mise exec -- uv run python all_scan.py <data root>`, run from the checkout root).

**Result**:

- *Pairing by content.* All 55 tables start with the word `0x0022` and are 74 to 400 bytes long.
  Byte-identical tables pair with variants of one aircraft: `0x7F3D`/`0x7F6A` (P51D Mustang, Military P51), `0x7F40`/`0x7F69` (F16C Falcon, Silver Falcon), `0x7F43`/`0x7F4D` (Red Hawk, Hawk), `0x7F5A`/`0x7F6B`/`0x7F6C` (Boeing 747, Space Shuttle, Shuttle on 747), `0x7F61`/`0x7F6D`..`0x7F6F` (Curtis Jenny, Jenny 1 to 3), and `0x7F3E`/`0x7F68` (Curtis June Bug, Pterodactyl); the Duck's `0x7F45` differs from those two in 5 bytes (offsets `0x28`, `0x29`, `0x2C`..`0x2E`).
  The four 74-byte tables belong to the Hang Glider (`0x7F3A`), June Bug, Duck and Pterodactyl, and the Paraglider's (`0x7F3F`) is 74 bytes too: these five scripts hold no drawing opcode.
  `0x7F4B` pairs with `Messer. BF109G` (`0x7F14`).
- *The reader.* At `STUNT.EXE` `0x380E` the code takes the shape id of the actor at `[0xB6C6]` (`mov ax,[si+2]`), the actor whose shape the plane picker writes at `0x36F6`..`0x3700` (`call 0x4C63`, `mov [di+2],ax` with `di = [0xB6C6]`); if its archive's high nibble is `7` it calls `0x4C15`, which loads item 1 of that archive (the name table), counts its strings over the region's length (`0x0EFF`, `ofs[1] - ofs[0]`) and returns the count minus one, then adds that to the item byte (`add al,bl` at `0x3827`) and starts the result as a script (`call 0x10CB`).
  The disassembly holds no immediate `37h` but two `mov bp,37h` screen coordinates (`0x356E`, `0x35FA`), so the offset is not a literal.
  `PLANES.RES` has 56 strings (the title `Planes` and 55 names), so the added count is 55 = `0x37`: model `m` runs script `m + 0x37`.
  Any other actor runs script `0x0111`.
- *What a table is.* `0x10CB` loads the item and sets the script pointer to its start (`[0x059A] = 2`, `[0x059C]` = id); `0x1127` reads an opcode word and jumps through the table at `DS:0x0542`, 28 entries for opcodes `0x00`..`0x36` (the next four words are 0).
  Opcode `0x22` (handler `0x1474`) copies the next 23 words (46 bytes) to `DS:0x33F4`, read by the flight code (`0xA979` reads `[0x33F4]` and `[0x33F8]`, and `0xA840`, `0xAC3E`, `0xAD60` and `0xAE23` read other words of it), then reloads the actor's model through `0xAE50`.
  Opcode `0x00` draws resource `id` at `x, y`; `0x08` is a conditional jump; `0x0E` waits; `0x1C` loads a resource and calls `[0x91AD]`; `0x32` and `0x34` print a number as digits, `[0x33EC]` less the actor's `[+0x08]` and the actor's `[+0x3A]` (read by the flight handler at `0xAA2C`).
  `0x7F4B` reads as `0x22` + 46 bytes, then `0x08 0x4000 0x003C` at offset `0x30` (its target is offset `0x3A`), then `0x1C 0x1F57`, then `0x0E` at `0x3A`; its later words name `FASTSPR.RES` sprites (`0x1F15`..`0x1F3D`) at screen positions.
  `0x7F3A` (74 bytes) has `0x0E` at offset `0x30`, right after the 46-byte operand.
- *Other code.* `0x10C5`/`0x10CB` are also called with the literal ids `0x8101`..`0x8106` (at `0x3218`, `0x3248`, `0x336D`, `0x33E6`, `0x33FD`, `0x3E8B`, `0x45D0`), `STUNT.EXE`'s own screen scripts.
  At `0x38D7` that actor's `[+0x30]` is set to `0xA979`, or `0xA510` for the Paraglider (`0x7F08`) and `0xA63C` for the Pterodactyl (`0x7F31`).
- *Builds.* The reader's bytes sit at `0x380E` in the unpacked unpatched `STUNT.EXE` and at `0x393A` in patch3's, once each.
- *PLAYONE.* None of the 13 `.ALL` files under the data root (the vault and demo films, some copies of one another) holds an id in `0x7F39`..`0x7F6F`, though 12 hold a model in `0x7F02`..`0x7F38`.
  [`vm_find.py`](vm_find.py) (`mise exec -- uv run python vm_find.py <exe>...` from the checkout root) finds the dispatch bytes `26 ad 8b d8 ff a7` (`es lodsw; mov bx,ax; jmp [bx+imm16]`) at `0x1127` in the unpacked unpatched `STUNT.EXE` and nowhere in the unpacked unpatched `PLAYONE.EXE` or `MAKEONE.EXE`.
  Its second pattern, opcode `0x22`'s `mov cx,17h; rep movsw` (`b9 17 00 f3 a5`), also occurs at `0xB56B` in `PLAYONE.EXE` (a 23-word save of `DS:0x806E` around a far call) and `0xB83B` in `MAKEONE.EXE`; neither site was examined further.

**Verdict**: adopted: items `0x7F39`..`0x7F6F` are per-aircraft cockpit scripts for `STUNT.EXE`'s script VM, item `m + 0x37` for model `m`, each opening with opcode `0x22`'s 46-byte flight-parameter block; the reader is `0x380E`.
Not done: the operand widths of the other 27 opcodes and the meaning of the 23 words, so no `.ksy`.

**Lives in**: [`research/stunt-exe/cockpit-scripts.md`](../../../research/stunt-exe/cockpit-scripts.md).
