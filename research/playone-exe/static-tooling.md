---
summary: "Which static tool answers which `PLAYONE.EXE` question (`mise run re-tool -- disasm`/`xref`/`callers`/`vm-handler`, Ghidra, rea), what Ghidra cannot see in the VM handlers, and the address coordinate conversions."
sidebar_label: "Static-analysis tooling"
---
# `PLAYONE.EXE`: Static-Analysis Tooling (iced-x86, Ghidra, rea)

* **Binary**: `PLAYONE.EXE` (LZEXE 0.91), unpacked by `mise run unlzexe` ([`unlzexe.py`](../../python/scripts/unlzexe.py)) from the data root's `corpus/stuntisl/PLAYONE.EXE` to the data root's load image `build/re/playone.img`, or with `--mz` to the full MZ file `build/re/playone_unpacked.exe` (201,548 bytes, SHA-256 `4e68d100…ef83f`); explicit paths override both
* **Method**: Ghidra 12.1.4 headless and `rea-agents` 6.7.0 trials on 2026-10-23, checked against the facts in [`startup.md`](startup.md), [`sod-vm.md`](sod-vm.md) and [`research/playone-exe/memory-map.md`](memory-map.md)
* **Scope**: which tool answers which question, what Ghidra cannot see in this binary, the address coordinate systems, setup, and the next tooling step
* **Evidence tier**: `[Established]` for the address arithmetic and the slot table; `[Bounded Observation]` for the tool behaviour, which was measured on one binary and one version of each tool

The trial record (timings, the Windows refusal, the load-image attestation) is on branch `rea-eval`, `research/rea-evaluation.md`.
This note keeps only what applies going forward.

---

## 1. Which Tool For Which Question

| Question | Tool | Why |
|---|---|---|
| What are the instructions between two image offsets? | `mise run re-tool -- disasm <start> <end>` | iced-x86 over `PLAYONE.EXE`, unpacked in memory from the data root, so no unpacked image is needed. Prints image offset, bytes and NASM text. |
| Which instructions use this 16-bit value as an immediate or displacement? | `mise run re-tool -- xref <imm16>` | Under a second, over the code below `DGROUP` (`--code-end` to change it, at most `0x10000`: a branch above 64K targets its own segment, which `near_branch16` does not name), with neighbours. `xref 0x8124` finds the `work:0x8124` store at `0x1D69`. The DGROUP writer scan for `0x22C4/0x22CE/0x22D0` is this question. |
| Which near `call`, `jmp` or `jcc` targets this image offset? | `mise run re-tool -- callers <offset>` | Decodes the code below `DGROUP` straight on from image 0 as `disasm` does (`--code-end` to change it) and lists each near branch whose target is the offset, with neighbours as `xref` prints them. `callers 0x136F` lists the three `call 136Fh` lines `disasm 0x0 0xD510` prints; `callers 0x3712` reports none, as `disasm` does. A call through a register or word table, a far call and a pointer built at run time are not found, so "none" covers only the near branches the straight-on decode reads. That decode gets out of step after data in the code and misses a branch there (`0x45B1..0x45BB`, where the code really starts at `0x45B9`), and a branch decoded from data can be listed. |
| Which handler runs a display-list opcode? | `mise run re-tool -- vm-handler <opcode>` | Follows the opcode's dispatch slot (section 3) to its handler and, when the handler calls through a work-segment word table, lists that table: `vm-handler 0x0063` gives `OP_IPG` at `0x965F` and its cube at `0xB275`. |
| Which instructions reference this string or DGROUP offset? | `mise run re-tool -- xref <exe> --string TEXT`, or `--offset 0xN --ds 0xSEG` (any MZ, LZEXE or image file) | Under a second. It resolves the string's offset in each segment the code loads into `DS` or the relocation table names, then prints each 16-bit operand equal to it with its neighbours. |
| What are the functions, their bodies, callers and callees? What does one decompile to? | Ghidra (headless or GUI) on the MZ file | 222 functions recovered, with decompilation and reference tracking. |
| Who reads or writes a fixed DGROUP offset? | Ghidra | Works for absolute `[disp16]` accesses once `DS` is known. The `0x22C4` writer in `entry` shows up in the listing and the pseudocode. |
| The same questions, asked by an agent over MCP, with results that record their inputs | rea, with `--snapshot` | Each result carries the target SHA-256, tool versions and analysis profile. Without a snapshot every call re-imports (about 12 s); with one, about 1.4 s. |
| What value does it hold at tick *n*? Which handler actually runs? What's in the EMS page frame? | dosbox-automation capture ([`capture-dosbox-automation.md`](capture-dosbox-automation.md); retired DOSBox-X harness: [`dosbox-x-legacy.md`](dosbox-x-legacy.md)) | Static tools don't execute or emulate anything. |
| Which instruction calls this, or writes this byte, and with what registers? | `mise run debug-x` breakpoint plans on DOSBox-X ([`debugger-plans.md`](debugger-plans.md)) | Code, memory and interrupt breakpoints; each hit records registers, raw stack words and captures (live `seg:off` or `lin:` addresses), with the stop (`cs_ip_image`), return sites and a watch's writer also given as image offsets. |

## 2. What Ghidra Cannot See Here

* **The display-list VM handlers.**
  Every handler is reached through a self-patching dispatch slot and a `jmp ax` on a value read from the stream ([`sod-vm.md`](sod-vm.md) section 1).
  Ghidra finds no function starting in image `0x9100..0xB85C` and reports no xrefs to `0x995C`, `0x9481`, `OP_IPG` (`0x965F`), `OP_FRACTAL` (`0xA56C`) or the slots.
* **Indirect entries.**
  The light-setup entry `0x9100` has no direct caller, so it has no xref.
* **Work-segment accesses through a pointer.**
  Accesses via `ES` or a pointer into the display-list work segment don't resolve to a fixed address, so they don't appear as data references.
* **Function boundaries are heuristic.**
  The PSP parser at `0x0C7C` is inline in `entry`, not a separate function, and the function list is not exhaustive.
* **The packed file.**
  Analysing `PLAYONE.EXE` itself finds only the LZEXE stub.
  Always load the `--mz` output.

## 3. Address Coordinate Systems

One instruction has several names.
Convert to the image offset before comparing addresses from different sources; a breakpoint copied without converting lands on the wrong bytes ([`dosbox-x-legacy.md`](dosbox-x-legacy.md#2-debugger-commands) § 2).

| Coordinate system | Image offset `0x995C` (`GVPOLY` handler) | Conversion from image offset | Where it's used |
|---|---|---|---|
| Image offset | `0x995C` | — | All of `research/playone-exe/` unless stated otherwise |
| Notebook `CS = 0x0F17` | `0x2A2C` | `- 0x6F30` | Older notes, e.g. the `CS:0x1316` dispatch-table address in [`sod-vm.md`](sod-vm.md) |
| VM segment (paragraph `0x824`) | `0x171C` | `- 0x8240` | Opcode words, slot `imm16` values, patched stream words |
| Ghidra / rea analysis address | `0x1995C` | `+ 0x10000` | Load segment `0x1000`; Ghidra shows `1824:171C` in `CODE_1` |
| Runtime linear, `CTRY.FLM` session | `0x11B9C` | `+ 0x8240` | Image loaded at paragraph `0x0824` (`DS = 0x1575`); a VM address is `1048:off` |

DGROUP is image paragraph `0x0D51` (offset `0xD510`).
It runs at `DS = 0x1575` in the captured session and at segment `0x1D51` in Ghidra/rea.
A `DS:` offset therefore maps to image `0xD510 + off`.

The display-list VM's **dispatch table** is image `0x8246` (notebook `CS:0x1316`, VM `0x0006`): opcode `op` jumps from the slot at `0x8246 + op` ([`sod-vm.md`](sod-vm.md) section 1).
The VM's **work segment**, which is `DS` while the VM runs, is image paragraph `0x15D4` (offset `0x15D40`), so `work:off` maps to image `0x15D40 + off`, and the image holds the segment's initial values.
`OP_IPG`'s subtype table `work:0x1954` is image `0x17694`.
Patch #3 moves the VM segment to `0x0754` and the work segment to `0x14BF` ([`memory-map-patch3.md`](memory-map-patch3.md)); `mise run re-tool -- vm-handler` takes `--vm-seg` and `--work-seg` for it.

## 4. Setup

These are local tools: they are not in `mise run check`, not in CI, and nothing they produce goes into Git.

| Component | Version | Notes |
|---|---|---|
| Ghidra | 12.1.4 | From the NSA GitHub release (`ghidra_12.1.4_PUBLIC_20260921.zip`). rea accepts only 12.1.x. |
| JDK | 21 (Temurin) | Set `JAVA_HOME` and `GHIDRA_INSTALL_DIR`. |
| Node.js | 24.22.1 | Only needed for rea. |
| rea | `rea-agents` 6.7.0 | Install into a local prefix (`npm install --prefix <dir>`), not globally. Don't run `rea setup`, which writes global agent configuration. |

* **Plain Ghidra runs on Windows.**
  Its `MzLoader` imports the MZ file directly with language `x86:LE:16:Real Mode`.
* **rea needs Linux.**
  Its Windows Ghidra adapter refuses DOS MZ ("Windows Ghidra P0 accepts native PE and explicitly selected raw 6502 targets only"), so run rea under WSL2 with a Linux JDK and Node.
  The Ghidra zip is the same on both platforms.
* **Keep outputs local.**
  Snapshots, projects and query output go under `build/` (for example `build/scratch/rea/`) or the WSL home directory.
* **rea forgets annotations.**
  Renames and comments last only for one session.
  Notes in `research/` are the durable record.

## 5. Turn The Slot Table Into Functions

The slot table at image `0x8240` gives the address of every handler (`imm16` plus the slot run's image offset).
`mise run ghidra-sod-table` reads it and runs a Ghidra headless post-script that:

1. creates a function at each handler address,
2. names it from the opcode table in [`research/formats/sod-opcodes.md`](../formats/sod-opcodes.md),
3. saves the project under `build/re/ghidra/`.

The run takes the slot count from the build instead of assuming one: 108 slots in the unpatched executable at `0x8240`, and 107 in Patch #3 at `0x7540` ([`patch3.md`](patch3.md) section 4.1, [#480](https://github.com/neilsh/stunt-reel/issues/480)).
The names apply the table's rows by slot index in the loaded executable's slot order, with no shift.
[`sod-opcodes.md`](../formats/sod-opcodes.md) numbers Patch #3, so its names are right there; on the unpatched build the slot-order names from `0x0345` up are one slot off, because its extra `0x033C` is unnamed ([`patch3.md`](patch3.md) section 4.1), as the run says in its summary and slot file.
The unpatched build's 108th slot (opcode `0x03C3`) is past the table and is left unnamed.
It needs Ghidra 12.1.x with a JDK ([section 4](#4-setup)), found as `analyzeHeadless` on `PATH` or under `GHIDRA_INSTALL_DIR`:

```sh
mise run ghidra-sod-table
mise run ghidra-sod-table -- --build patch3   # needs mise run game-builds first
mise run ghidra-sod-table -- --parse-only     # read and print the run's summary; writes nothing
```

The driver is [`python/scripts/ghidra_sod_dispatch.py`](../../python/scripts/ghidra_sod_dispatch.py); the post-script it runs is [`tools/ghidra/SodDispatchTable.java`](../../tools/ghidra/SodDispatchTable.java).
`--parse-only` reads the table without Ghidra, and `tests/test_ghidra_sod_dispatch.py` checks that reading on a synthetic image.
Ghidra saves the imported program and its new functions when the headless session ends, unless `-readOnly` or `-deleteProject` is passed.

Creating the functions would make the VM handlers decompilable and let Ghidra follow the helpers they call and the data they reference, bounded by what it can see: dispatch reaches every handler through a `jmp ax` on a stream word, not a call, so a handler's own callers stay invisible (section 2).
That is the aim for the open static questions: the `OP_*` opcodes the census still stops on ([`sod-opcode-coverage.md`](../formats/sod-opcode-coverage.md) records 0 archive models blocked, 14 `TAP`-only stops and one loose `.BIN` on `OP_TEXTURE`), the viewport setter for `0x41C8/0x41CA`, and who sets `0x9100`'s inputs. rea can't do this itself, because it only edits existing functions and keeps nothing between sessions, so this is plain Ghidra work.

## 6. Evidence Rules For Tool Output

* Decompiler pseudocode and auto-generated names (`FUN_1824_0e4e`) are `[Hypothesis]` until the instruction bytes at the address are checked in the image.
* Record each finding by its image offset.
  Give a Ghidra/rea address alongside it only when it helps someone re-run the query.
* Note the tool and version that found it (for example "Ghidra 12.1.4 via rea 6.7.0") and the target SHA-256 when a result depends on the loader.
* Absence of an xref is a `[Bounded Observation]` about Ghidra's analysis, not proof that no reference exists (section 2).
