# Septerra Core reverse engineering: current findings

This report records the first REA pass over the installed Steam build. It separates observations from working inferences and keeps the original installation outside this workspace. The workspace is now a Git repository, with no commits or source tree yet.

## Target identity

- Installation examined: `/data/SteamLibrary/steamapps/common/Septerra Core`
- Executable: `septerra.exe`, PE32, Intel x86, 729,088 bytes
- Executable SHA-256: `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a`
- REA's GNU objdump artifact checks independently report `pei-i386`, start address `0x0046b3b1`, and four PE sections: `.text` at VMA `0x00401000` (file offset `0x1000`), `.rdata` at `0x00495000` (`0x95000`), `.data` at `0x004a2000` (`0xa2000`), and `.rsrc` at `0x004f3000` (`0xaf000`). This corroborates the x86 PE identification; it does not provide function-level decompilation. See Evidence IDs below.
- Directory snapshot SHA-256: `2b0b103b60ee26e660bdf0e75d30f2a087b541bbac5652142ce57fecf1016435`. This identifies the scan's retained paths, filesystem metadata, and read ranges; it is not a full content hash of the installation.

## Findings

### Native runtime and graphics/audio interfaces

REA parsed the executable's PE import directory completely: seven DLLs and 169 imports. The notable libraries are `DDRAW.dll`, `DSOUND.dll`, and `WINMM.dll`; the executable imports `DirectDrawCreate` and timing APIs such as `timeGetTime`. The other imports are Windows system libraries (`KERNEL32`, `USER32`, `GDI32`, `ADVAPI32`). This supports a native 32-bit Windows program that uses DirectDraw and DirectSound/WinMM interfaces. It does not identify the game's internal engine, language, or compiler.

Managed inspection found no PE CLI data directory, so the executable is not a .NET/CLI program. PE resource inspection found 11 resources, including an icon group and version/string resources; the other payloads remain opaque in that result.

The installation directory scan covered 596 entries (539 files probed), with complete coverage within its stated limits. Its detector returned no Unity, Unreal, Godot, GameMaker, or Electron candidates. This only says those known signatures were not detected; it does not prove the game used a particular custom engine.

Supplementary read-only PE metadata/string inspection found the `Microsoft Visual C++ Runtime Library` and `Visual C++ CRT` strings, a CodeView path of `c:\Valkyrie\Septerra\Release\Septerra.pdb`, and PE linker major version 8. These support a Microsoft Visual C/C++ toolchain inference; they do not recover source, prove which compiler release was used, or show that the referenced PDB is present. The executable also contains QuickTime initialization and movie-loading error strings, which match the documented movie dependency. The PE timestamp is March 25, 2006, but is just a header field and is not reliable provenance by itself.

REA's GNU objdump symbol-table inspection completed successfully and returned `no symbols`. This is limited to the COFF symbol-table view; it does not contradict the CodeView path or prove that no external PDB exists.

The 1999 `readme.txt` says DirectX 6.0 or later is required for graphics and sound, and QuickTime 4.0 or later is required for movies. The installed folder includes a `qt/QuickTime.qts` PE image and QuickTime installer files. File-type inspection identifies the `M1.DB`–`M9B.DB` and `MONOLITH.DB` files as QuickTime movies despite their `.DB` suffix. Treat these as media assets, not game database tables.

### Packaged data and assets

The installation contains substantial opaque content: `anim.db`, `level.db`, `sound.db`, `text.db`, `topware.db`, `valkyrie.db`, `septerra.db`, `septerra.idx`, 88 `.scg` files, and image/audio/movie content. REA's SQLite parser rejected representative lower-case `.db` files as “file is not a database”; the `.db` extension therefore does not imply SQLite. Read-only header inspection found recognizable format tags in several lower-case files: `anim.db` starts with `AM04`, `level.db` with `LV25`, `text.db` with `TX00`, `septerra.db` with `CH14`, and `sound.db` with `VSSF`. `septerra.mft` identifies its builder as “Terrabuilder version 0.9802” and lists the local data files; its version string includes the same `LV25`, `AM04`, and `TX00` tags. This is initial format triage, not a decoded schema.

Additional bounded inspection of the external `septerra.idx` found 221,696 bytes, exactly 6,928 records at a 32-byte stride. Interpreting each record's first four bytes as a little-endian integer yields unique, strictly increasing values (the first are `0x65` through `0x6b`, then `0x6d`). This is structural observation from raw bytes, not an REA-decoded format. The observed SHA-256 is `136e9ac91f9bec52a50a50154fd3c90837f469ebe06ab2eae4233559580af1da`; the index remains outside this repository.

Further profiling gives a strong derived file-map hypothesis. Treating each record as eight little-endian 32-bit fields, records grouped by field 2 (values 0–17) have field-3-plus-field-6 ranges that remain within a corresponding external file, and each group's maximum range end equals that file's exact byte length. Across all 18 groups, the matching lengths identify the manifest's 18 data/media files one-to-one:

| Index field 2 | Matching external file | Records | Maximum field 3 + field 6 | File bytes |
|---:|---|---:|---:|---:|
| 0 | `sound.db` | 6,081 | 176,828,017 | 176,828,017 |
| 1 | `anim.db` | 383 | 74,477,608 | 74,477,608 |
| 2 | `level.db` | 194 | 226,736,914 | 226,736,914 |
| 3 | `text.db` | 177 | 364,482 | 364,482 |
| 4 | `septerra.db` | 80 | 939,075 | 939,075 |
| 5 | `valkyrie.db` | 1 | 2,481,622 | 2,481,622 |
| 6 | `M2.DB` | 1 | 13,978,922 | 13,978,922 |
| 7 | `M3.DB` | 1 | 3,369,686 | 3,369,686 |
| 8 | `M4.DB` | 1 | 5,550,734 | 5,550,734 |
| 9 | `M5.DB` | 1 | 5,850,614 | 5,850,614 |
| 10 | `M6.DB` | 1 | 2,536,074 | 2,536,074 |
| 11 | `M7.DB` | 1 | 3,200,730 | 3,200,730 |
| 12 | `M8.DB` | 1 | 7,421,734 | 7,421,734 |
| 13 | `MONOLITH.DB` | 1 | 2,502,586 | 2,502,586 |
| 14 | `topware.db` | 1 | 1,946,954 | 1,946,954 |
| 15 | `M1.DB` | 1 | 19,476,566 | 19,476,566 |
| 16 | `M9A.DB` | 1 | 14,202,626 | 14,202,626 |
| 17 | `M9B.DB` | 1 | 14,218,506 | 14,218,506 |

This all-groups boundary match supports interpreting field 2 as a file selector, field 3 as a byte offset, and field 6 as the stored span length. It does not prove the game's parser semantics. Field 4 is never smaller than field 6 (6,121 entries are equal and 807 are larger), which makes an unpacked/logical length a testable hypothesis, not yet a confirmed interpretation. Index records and files remain external; these measurements were direct read-only profiling, not REA Evidence.

The uppercase movie files and `topware.db`/`valkyrie.db` have QuickTime `moov` atom structure. Their extensions are misleading: those files are movie assets. The index reader structure is now substantially mapped (see [code and format findings](code-and-format-findings.md)): selector 0 entries are raw and selector 1 entries are validated as LZO1X-compatible across all 807 compressed records. The internal level/text/audio/animation payload schemas remain unresolved. Entropy was measured for the executable and selected data files, but entropy cannot distinguish compression from encryption or explain a file format.

The scan also reports an existing Wine prefix and launch helpers (`ddc`, `ddc.cmd`, `ddc_xdg`). This indicates the supplied Linux installation includes compatibility/runtime material, but the directory scan does not establish which components load during play.

### Evidence and limitations

| Evidence ID | REA operation | Use |
|---|---|---|
| `ev_ce53b7dc616487c2e066c544789a5b83b03c83b6bc2cfd460ea1443f67dc6b85` | `inspect_desktop_application` | Complete bounded installation inventory: 596 entries, 539 file probes, 36,262 bytes read; no known engine candidates detected |
| `ev_b9eca297c9e6841bab5ac28f1018d150033632449d4f6a0c7da6d4163f5d8d5c` | `inspect_pe_imports` | Complete PE import inventory: 7 DLLs, 169 imports, no delay imports |
| `ev_e99af62bd9ae8e0c0de26042a2795135fb5092cf16406b56585cfba8b9908ad2` | `inspect_managed_artifact` | PE has no CLI data directory; managed metadata absent |
| `ev_6c25a32d192cbc1b13bd529dda56872442d0bc3c381b262396df85a5b223dd15` | `inspect_pe_resources` | Complete PE resource tree, 11 resources; payloads remain opaque |
| `ev_0bbf13437c8031be5fd2a684575cb9a55575c53601b20331e9ee52f65f0b5d7c` | `inspect_pe_load_config` | Re-derived load configuration and TLS callback inventory |
| `ev_981a7551ee4dfd5095564aa5d89c6d2f48bb73282cf31aa8bad7b5116a9c4c5b` | `inspect_with_objdump` (`file_headers`) | REA GNU objdump observed `pei-i386` and entry address `0x0046b3b1`; target hash matched |
| `ev_94a0d1bbf37f606e927f98a81a3a4dd5f108e9838fc9eb1f340d02219bcc1dca` | `inspect_with_objdump` (`section_headers`) | REA GNU objdump observed four section names, VMAs, file offsets, and sizes; target hash matched |
| `ev_70c6006d2f3e12674c4f0400f4cf3e51c69ae912a78846755af8357d05d7267c` | `inspect_with_objdump` (`symbols`) | Complete GNU objdump symbol-table query returned `no symbols`; scope is the COFF symbol-table view |

The eight PE/inventory citation gaps have been reconciled. Six original Evidence IDs were re-exported unchanged. The managed PE finding now cites its primary dossier (`ev_e99af62bd9ae8e0c0de26042a2795135fb5092cf16406b56585cfba8b9908ad2`); the prior ID was only a retained summary projection. The desktop inventory now cites `ev_ce53b7dc616487c2e066c544789a5b83b03c83b6bc2cfd460ea1443f67dc6b85`. The installation scan covered 596 entries and 539 file probes within its declared limits. Full details and superseded citation history are in the [Evidence manifest](evidence-manifest.md).

### Bounded index and record observations

REA/Ghidra 12.1.4 opened `septerra.idx` and `text.db` as caller-selected x86 raw-binary targets; the original files remained read-only. Evidence `ev_d52791a517cf1f43e9c14d16de9877190356a3d5c3248f5aa0f7950f7e66cf9b` records the 32-byte index row at offset `0x3ca0` for key `0x05000001`: selector 3, file offset 0, logical length `0x1216`, compression selector 0, stored length `0x1216`. `ev_07d8db301de3a6c190c3ab670ff911cc219014f59fb50d49484433109429f309` records the first 16 bytes at that resource offset, beginning `TX00`; selector 0 means these bytes are also the generic reader's output. This is one bounded raw record, not a decoded compressed example.

`ev_07d88ed99b2b4cebb2b5241e06a2927039853acbd3c80e0775a1cb2d2d9b0c65` records the last eight bytes of the 6,928-row index at offset `0x361f8`: little-endian words `0x351f7a00` and `0x01bf159c`. Their semantics remain unknown. A separate first-row observation (`ev_e66e9c1a057c3f98aa7f01fd47bb35715b5e09c7b3107596fd19ad742acf72fc`) is also indexed in the manifest.

### Native code analysis status

On 2026-11-06 REA MCP `rea-agents` 6.8.0 reported Ghidra 12.1.4 and configured Java 21.0.13 at `/home/jeanr/programming/mcp/ghidra/ghidra_12.1.4_PUBLIC` and `/usr/lib/jvm/java-21-openjdk`; provider checks passed. Shell Java reports OpenJDK 27.0.1. The installed executable matched the recorded SHA-256 when opened read-only through Ghidra. After Evidence export, `close_binary` completed and final `binary_session` reported `open=false`, `cleanup_pending=false`. A post-close audit found no `/tmp/rea-ghidra-*` workspace; its historical inventory remains in [the volatile artifact manifest](volatile-artifact-manifest-20261105.tsv). The executable was not run or modified.

The 2026-11-05 REA dossiers for startup `00412b80`, manifest/index initialization `00445460`, lookup `00445900`, record read `00445c80`, and save writer/loader `00432600`/`00432870` remain listed in [code-and-format-findings.md](code-and-format-findings.md). On 2026-11-06, REA reproduced registry/path helpers `00412a00`, `00431d50`, and `00446040`, plus decompressor wrapper/refill/token decoder `00446260`, `004462c0`, and `00446520`; IDs and limits are recorded there. Static analysis only; the target was not executed. The 2026-11-06 Evidence bundle (20 records, 1,161,046 bytes) is `runtime-data/evidence/septerra-rea-session-20261106.evidence.json`, outside the repository.

An earlier REA pass reproduced six typed resource consumers (`0040f000`, `0040d1d0`, `0040d420`, `0040f5a0`, `0040e2a0`, `0040fdf0`) and all six save-section writer/loader pairs for IDs 0–4 and 8. Their dossier and pseudocode Evidence IDs, observed tags/revisions, and limits are recorded in [code and format findings](code-and-format-findings.md). The current session added save short-read/revision observations and manifest/path edge cases; its bundle is indexed in the [Evidence manifest](evidence-manifest.md). No save files or tests were used.

The 2026-11-06 combat-action follow-up traced script operation case `0x11` in `FUN_0043b180` to an actor/action dispatcher and a candidate update-driven animation/state completion loop through `FUN_0042ee90`, `FUN_0042eb30`, and `FUN_0042ad30`. The cause and duration of the reported post-attack pause remain Unknown. The 29-record bundle is durable and indexed in the [Evidence manifest](evidence-manifest.md); no runtime baseline or behavior change was made.

The 2026-11-06 follow-up traced `FUN_00428c50` event scheduling. One
`FUN_0042ad30` animation branch supplies `(actor_counter - 2) * 0xfa` clock
units; the unit conversion, counter semantics, causal connection to the
reported pause, and total elapsed time remain unknown. The follow-up bundle and Evidence IDs are
indexed in the [Evidence manifest](evidence-manifest.md).

The 2026-11-06 controls design pass confirmed initialized default
`[HotKeys]` characters Q/A/Z/W/E/R/T/Y/Y/U/X and the loader/dispatcher path.
It produced a modern `IInput` proposal but no implementation; the user must
approve its unresolved policies. See [code and format findings](code-and-format-findings.md)
and [preservation architecture](../preservation-architecture.md).

The shipped README documents exploration, conversations, inventory, puzzles, combat, shops, character progression, and save/autosave behavior. These describe intended game behavior from supplied documentation; they have not been verified by runtime observation or code tracing.

## Preservation boundary

Keep original game data out of the source repository. The installation under `/data/SteamLibrary/steamapps/common/Septerra Core` remains the user's asset source; do not copy its `.DB`, `.db`, `.scg`, `.jpg`, `.png`, `.gif`, `.mp3`, QuickTime, DirectX, or Wine-prefix files into source control. Any future runtime should accept a user-selected external asset directory and report missing or incompatible files clearly. Source code, format documentation, test fixtures authored independently, and tooling can live in this repository.

## Recommended next work

1. Obtain user approval or revision of the proposed `IInput` policies before
   writing acceptance criteria or implementation.
2. Correlate the candidate combat animation/state completion wait with the
   reported pause using a read-only runtime baseline only if the installation
   remains unmodified and saves untouched; otherwise continue static tracing.
   Do not change timing until classified.
3. Continue save-field and actor-migration analysis without opening user
   saves; resolve manifest/path uncertainty statically.

The question-by-question evidence needed to move this work forward is tracked in [open-questions.md](open-questions.md); the chosen implementation boundaries are in [preservation-architecture.md](../preservation-architecture.md).
