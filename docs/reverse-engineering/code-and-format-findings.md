# Code and data format findings

This note records static observations about the installed `septerra.exe` and its external data. Addresses are Ghidra virtual addresses. Function names are Ghidra-generated because no PDB was found; pseudocode is decompiler output, not original source. The source tree does not contain game strings, a copied Ghidra export, or any original data/save files.

## Analysis provenance and limits

Exported bundle hashes, durable paths, and Evidence ID mappings are indexed in [the REA Evidence manifest](evidence-manifest.md). Raw bundle files are kept under ignored `runtime-data/evidence/`.

- Target: `/data/SteamLibrary/steamapps/common/Septerra Core/septerra.exe`, SHA-256 `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a`.
- Tool: Ghidra 12.1.4 headless with Java 21; x86 little-endian PE analysis completed successfully. The temporary project and inventories were placed under `/tmp`.
- Ghidra reported 1,311 functions, 1,532 defined strings, and 10 thunks. It did not resolve most Windows DLL imports to external program symbols and could not find the referenced PDB. The PE thunk table did expose a direct `DirectDrawCreate` caller and a DSOUND ordinal-1 caller; other imported API caller paths are not established here.
- Earlier sessions reported Ghidra `not_configured` in the REA MCP and a separate Java bridge Unix-socket bind denial. On 2026-11-05 the live REA MCP reported Ghidra 12.1.4 and Java 21 available, opened this target through Ghidra, and generated REA function dossiers. The function-level observations below now have REA Evidence listed in the “REA reproduction” section; the additional details previously obtained from direct Ghidra remain explicitly supplemental and are not themselves REA Evidence. Earlier REA evidence for executable identity/imports remains listed in [current findings](current-findings.md).
- Static analysis only: the game was not run. Generic function names, guessed local-variable types, compiler idioms, and decompiler control flow can be imprecise. Function address and repeated structural relationships are stronger observations than guessed semantics.

## Manifest and indexed resource reader

Ghidra's entry-point-reachable startup routine at `00412b80` constructs a `septerra.mft` path and calls `FUN_00445460` (`00445460`). That function:

1. Reads the manifest as text and parses its file entries.
2. Opens the listed data files and retains handles/path records.
3. Opens the index file named by the manifest, reads it into memory, and computes the entry count as `index_file_size >> 5`.
4. Uses a 32-byte stride for index entries.

This agrees with direct measurement of the external `septerra.idx`: 221,696 bytes / 32 = 6,928 complete records.

The record structure below is derived from the pointer arithmetic and fields consumed by `FUN_00445900`, `FUN_00445be0`, `FUN_00445c80`, and `FUN_00445f30`:

| Record byte offset | Interpretation supported by code | Status |
|---:|---|---|
| `+0x00` | Resource key; `FUN_00445900` binary-searches this sorted 32-bit field | Strongly supported |
| `+0x04` | Index into the manifest-opened file table | Strongly supported; each group maps to a distinct listed file |
| `+0x08` | Byte offset within the selected file | Strongly supported by seeks and range checks |
| `+0x0c` | Logical/output byte count | Strongly supported: decompressed byte count is checked against this value; record-size API returns it (plus 3 for compression type 1) |
| `+0x10` | First byte is a compression selector: 0 means direct read; 1 means call internal decompressor `FUN_00446260`; other values raise “Unsupported compression type” | Selector behavior observed; remaining 3 bytes of this 32-bit slot not interpreted |
| `+0x14` | Stored byte count/span read from the selected file | Strongly supported by read limits and file-position updates |
| `+0x18`, `+0x1c` | Not resolved in the inspected paths | Unknown |

`FUN_00445900` performs a binary search over the first field and creates a record handle for the matching record. `FUN_00445be0` sets seek/read state on that handle. `FUN_00445c80` reads from the selected file at the record offset; selector 0 reads the stored span directly, while selector 1 calls `FUN_00446260`. If decompression returns fewer bytes than the logical size in `+0x0c`, it reports a database decompression error.

The internal path is `FUN_00446260` → `FUN_004462c0` / `FUN_00446520`; the latter has LZO1X-style token and back-reference handling. This identification was independently checked against the installed bytes: a read-only Python `ctypes` harness passed all 807 index records whose selector byte is 1 to the system `liblzo2` function `lzo1x_decompress_safe`, using `+0x14` as input length and `+0x0c` as output capacity. All 807 returned success and produced exactly the indexed logical length: 301,860,870 stored bytes expanded to 508,373,484 bytes, with zero failures. This is strong confirmation that selector 1 is an LZO1X stream compatible with the safe LZO1X decoder. Selector 0 applies to the other 6,121 records; there are no other selector values in this index. No data files were modified. The final two words have now been recorded as `0x351f7a00` and `0x01bf159c`; their meanings remain unknown.

### Index file selector cross-check

Read-only profiling of every index row found that, for each `+0x04` file selector, all `+0x08 + stored_size(+0x14)` endpoints are within one external file and the maximum endpoint exactly equals that file's byte length. Counts and identity agree with the manifest. This independently supports the reader's file-selector, offset, and stored-span interpretations.

| Selector | External file | Records |
|---:|---|---:|
| 0 | `sound.db` | 6,081 |
| 1 | `anim.db` | 383 |
| 2 | `level.db` | 194 |
| 3 | `text.db` | 177 |
| 4 | `septerra.db` | 80 |
| 5 | `valkyrie.db` | 1 |
| 6 | `M2.DB` | 1 |
| 7 | `M3.DB` | 1 |
| 8 | `M4.DB` | 1 |
| 9 | `M5.DB` | 1 |
| 10 | `M6.DB` | 1 |
| 11 | `M7.DB` | 1 |
| 12 | `M8.DB` | 1 |
| 13 | `MONOLITH.DB` | 1 |
| 14 | `topware.db` | 1 |
| 15 | `M1.DB` | 1 |
| 16 | `M9A.DB` | 1 |
| 17 | `M9B.DB` | 1 |

This mapping describes the shipped index and install. It is not a claim that all versions/installations use identical selector values. The media files are recognized as QuickTime content by independent file inspection; the index provides a single whole-file entry for each.

## Startup paths and configuration

Direct Ghidra pseudocode separates registry paths from the INI settings. Startup helper `FUN_00412a00` reads `InstallPath` and `SourcePath` from `HKEY_LOCAL_MACHINE\\SOFTWARE\\Valkyrie Studios\\Septerra Core` using `RegOpenKeyExA` and `RegQueryValueExA` (`FUN_00431d50`). It copies `InstallPath` into one global path buffer and `SourcePath` into another. If either lookup fails, it reads `.\septerra.ini` for fallback UI settings and displays “Game has not been properly installed”; it does not populate a replacement asset path in that branch. The main startup routine `FUN_00412b80` trims trailing backslashes from both buffers, builds `<InstallPath>\\septerra.mft`, and calls `FUN_00445460` with the manifest path and `SourcePath` as separate arguments.

The manifest filename parser `FUN_00446040` confirms that ordinary data-file entries are prefixed with the saved `SourcePath` buffer. Entries beginning `[LOCAL]` are resolved from the manifest's own directory. Entries beginning `[OPTION]` are also handled relative to that manifest directory and marked optional in the parsed file record. Ordinary entries carry a selector digit and filename suffix; `[LOCAL]` and `[OPTION]` take separate parser branches. The helper copies the source prefix and suffix directly, so separator behavior depends on the stored strings. This maps the two roots' roles for ordinary, local, and optional entries without requiring example manifest contents in the source tree.

When the manifest initializer opens parsed files, a missing optional file is allowed to remain unopened. A failed open for a required file checks `errno`: file-not-found or access-denied takes a “Please insure that the CD is in the drive” message path and retries the open; other errors are reported with the path and error text before the fatal callback. This explains one required/optional distinction statically; it does not establish how the original UI lets a user recover or whether retries are bounded.

The INI helper `FUN_00442bf0` reads `[HotKeys]` entries (`Player1Select`, `Player2Select`, `Player3Select`, `SkillSelect`, `CardSelect`, `ItemSelect`, `EquipSelect`, `FormPartySelect`, `RunSelect`, `ExitSelect`, `OptionSelect`), `[Options] English`, and 14 numbered `[Strings]` overrides with keys `100` through `113`. The main startup routine builds the INI filename under `InstallPath` and calls this helper. The registry reader also reads `volumeMaster`, `volumeMusic`, `volumeFX`, and `volumeSpeech`, defaulting each missing value to 100; `volumeMinimum` is copied only when its registry lookup succeeds. These are static code observations, not runtime observations; the hotkey loader and dispatch path are reproduced through REA in the keyboard section below.

### Keyboard dispatch (REA reproduction, 2026-11-06)

The window procedure at `FUN_00411730` receives Windows messages and handles `WM_KEYDOWN`/`WM_KEYUP` directly. Arrow keys and `I/J/K/L` set and clear directional state; the gameplay update routine `FUN_004156a0` consumes that state. Its `GetAsyncKeyState` call checks only Shift (`0x10`), as does the Shift check in `FUN_0040be30`; these are not general keyboard polling loops. Ordinary character input is forwarded to `FUN_0040a8d0`, which dispatches against the active game mode and the `[HotKeys]` globals loaded by `FUN_00442bf0`. Those globals cover party-member selection, skill/card/item/equipment/form-party/run/exit/options actions; which action a binding triggers depends on the current mode.

The window procedure also has fixed `T` and `W` character paths gated on gameplay state: `T` calls the quick-save writer (`FUN_00432600(2, 1)`), while `W` stops an audio operation, clears several runtime flags, then calls the save loader (`FUN_00432870(2)`). These bindings are statically observed; no runtime input was generated.

### Keyboard dispatch follow-up (REA reproduction, 2026-11-06)

The `[HotKeys]` loader uses `GetPrivateProfileStringA` with each current
global as the fallback string, then uppercases and stores only the first
character. The eleven keys map in order to globals `0x4a43f8`–`0x4a4402`:
`Player1Select`, `Player2Select`, `Player3Select`, `SkillSelect`,
`CardSelect`, `ItemSelect`, `EquipSelect`, `FormPartySelect`, `RunSelect`,
`ExitSelect`, `OptionSelect`. A bounded 12-byte read beginning at
`0x4a43f8` records the eleven built-in defaults followed by the separate
`[Options] English` default: `QAZWERTYYUX1`. Thus the classic action defaults
are Q/A/Z/W/E/R/T/Y/Y/U/X, and the language default is `1`. The two Y keys
are distinct action bindings that the mode-sensitive dispatcher resolves in
context; this is not evidence of a typo. This reads initialized executable
data, not the installed INI file.

`FUN_0040a8d0` consumes ordinary character codes against those globals in
its active-mode switch. In modes 3–5, Player1/2/3 select actor indices;
SkillSelect, CardSelect, ItemSelect, RunSelect, and ExitSelect emit internal
values `0x0b`, `0x0c`, `0x0d`, `0x0f`, and `0x10`. In mode 9, EquipSelect and
FormPartySelect also emit `0x0e` and `0x0f`; action availability differs by
mode. OptionSelect can transition to the options mode. Other modes accept
different subsets and special keys, so this is a contextual map rather than
a single global action table. The full user-facing meaning of every returned
event remains unresolved. Movement remains fixed arrow and I/J/K/L state in
the window procedure. `GetAsyncKeyState` is not the general path: the traced
gameplay routines poll only Shift (`0x10`). T/W quick-save/load are fixed
character paths outside the `[HotKeys]` table.

New REA Evidence IDs: `ev_ab17eb75ac5d23f9e52b24d90fb9c6b4bb7badf9bcd99af3bc5b6b0cbb21bc62`
(initialized default bytes), `ev_b9fcb9783ddb38c1538d1c66ad305292cc8be63ce17ec2e46bb881cb77ca796e`
(dispatcher assembly), and `ev_fef48aa94d85e0cd45b13b3f7a274a2694d907307bfda8405896f538e4a9ebca`
(window-procedure assembly). `ev_0372bfae5d13ead0525a74f4d9bf4cd46f2854f8e44f9bd3797c37477842e2a1`
reproduces the loader pseudocode. All four records are exported in
`septerra-rea-session-20261106-controls-design.evidence.json`; see the
[Evidence manifest](evidence-manifest.md) for its digest and index. The
procedure names are Ghidra-generated, and the decompilation does not fully
resolve every mode branch to a user-facing menu label. No runtime key event
was generated and the installed INI was not read or modified.

### HotKeys fallback re-check (REA reproduction, 2026-12-03)

REA/Ghidra re-opened the executable with the recorded SHA-256 and reproduced
`FUN_00442bf0`. For each HotKeys key, the loader passes the current
initialized global as `GetPrivateProfileStringA`'s fallback, then uppercases
and stores the first returned character. The executable fallback characters
remain established by the existing initialized-byte Evidence
`ev_428d7aeeeab488c73e8c99d7e21e01c3157932dbd56559c9bb82cf19ed57da50`;
that identical byte read was not repeated. This confirms that readable INI
values override the compiled fallback. The shipped INI values cited here are
user-reported install observations, not REA Evidence. The loader trace does
not establish why those values differ from the compiled defaults, so intent
remains Unknown. No runtime input was generated, and the INI was not read or
modified.

New REA Evidence: `ev_f9746ff0947c30b579f220526246d76e2d78932dc98a16c0f32f0cc1873ef7f2`
(`procedure_pseudo_code`, `0x442bf0`). It is exported in
`runtime-data/evidence/septerra-rea-session-20261203-hotkeys-recheck.evidence.json`
(7,626 bytes; SHA-256
`02a5c2cd1cef8f73f446639d8a4522b1af8929a06069894daceb6de248905bb5`).
The executable SHA-256 is
`dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a`.
See the [Evidence manifest](evidence-manifest.md) for the bundle and ID.

Modern-control design is recorded in [preservation architecture](../preservation-architecture.md).
It is not implemented. The user must approve the remaining acceptance
criteria before implementation. If implemented, classic-scheme preservation
and remapping/gamepad additions are classified **Intended**, not Bug; there
is no divergence entry until a behavior change is made.

Key REA Evidence: `ev_c5f2c69214394413a47c82ed8d1b7a71d6f1df1684f1aa928f8c5778875f45ee` (window procedure), `ev_78cf4a133fb77d6b87d5fdfcace2377796d66d02fa80eba09e89f952c92a1066` (mode-sensitive character dispatcher), `ev_0372bfae5d13ead0525a74f4d9bf4cd46f2854f8e44f9bd3797c37477842e2a1` (INI binding loader), and `ev_256e0245b5757025b711f0a9e96fa78302a1ff66ea839be0db94b679782d70c2` (gameplay update/Shift polling). The evidence bundle and full ID index are in the [Evidence manifest](evidence-manifest.md).

For preservation, expose an explicit external installation root and a separate configurable data/source root. Treat these as modern runtime settings rather than requiring the original registry entries. Keep INI overrides read-only unless the user explicitly asks to edit them; report resolved roots and missing files without copying or modifying the supplied installation.

## Level loading and the main-loop clock

The startup routine `00412b80` maintains a pending level key. When set, it calls `FUN_0040fdf0(key, entry_selector)`. The level loader looks up the key through `FUN_00445ae0`, gets the logical record size, allocates a buffer, reads the record, and closes the record handle. It then checks the first word against `0x3532564c` (little-endian bytes `LV25`), substitutes the requested resource key into the loaded buffer, and rebases many stored 32-bit relative offsets against the buffer base.

After rebasing, initialization passes through several parsers. For example, `FUN_0040e3b0` allocates a count-based array with `0x230`-byte entries; `FUN_0040dae0` walks a table with `0x14`-byte entries and builds a filtered pointer list; `FUN_0040db80` creates Win32 polygon regions (`CreatePolygonRgn`) from level-provided point arrays and dimensions. These observations show that the level payload is a structured, pointer-relative record with multiple subsystem tables, but do not establish semantic names for every table or field. Failure of lookup or initialization causes the level-load routine to return failure.

The main loop in `00412b80` uses `PeekMessageA`; on idle iterations it may wait for a message, otherwise it obtains a counter value from `FUN_00444800`, updates input/frame state, and services pending level loads. `FUN_00444800` uses `QueryPerformanceCounter`; `FUN_00444a80` rebases the clock state and resets the elapsed-time accumulator when invoked after a long interval. This confirms a high-resolution performance-counter clock, but the complete simulation step ordering and unit conversion are still unknown. A preservation port should use a monotonic high-resolution clock and keep timing policy separate from gameplay state until the original update cadence is fully traced.

## Scene instances and script state

The executable contains a string table naming scene hooks and script operations, including `OnEnterCombat`, `OnExitCombat`, `OnHit`, `OnKilled`, `OnItemUsed`, `OnSeeParty`, `TestConversation`, `StartConversation`, `ChangeInventory`, `ExitLevel`, `StartShop`, `StartCombat`, `PlayMovie`, and `PlayScene`. These names are present in the binary and form a useful map of intended engine concepts, but by themselves they do not establish that each hook is dispatched or what each operation does.

Direct Ghidra references connect persistence code to active script and scene state. `FUN_00439dd0` allocates a zeroed 0x48-byte script-instance record and inserts it into a global instance list, with an explicit capacity of 1,000. The writer `FUN_0043aad0` emits save section ID 2, a revision word that the paired loader `FUN_0043abf0` requires to be 0, an instance count, and one 0x48-byte record per instance. The loader then resolves actor references, derives a script-data address using an index multiplied by 0x10, and restores instance timing/state fields. These findings support a resumable script-instance system and a serialized list, but field names, script opcode semantics, and exact scheduling rules remain unknown.

`FUN_004331b0` allocates a scene-instance object from scene metadata and a table with 0x14-byte records. It interprets a record type and an integer reference, resolves player-character, sprite, and character-actor references, and reports invalid references through dedicated error strings. Its allocation scales with the record count. The scene save writer `FUN_00434410` emits section ID 3, scene-state counts, a 0x78-byte scene header, and for each scene record a 0x120-byte child record plus a variable-size buffer. The paired loader `FUN_004346b0` requires scene-block revision 2 and restores those pieces conditionally against the current scene/actor tables. This establishes a nested serialized scene-state structure, while the semantic fields and compatibility behavior for unmatched records remain unresolved.

These observations suggest that a preservation implementation should model script instances and scene bindings as explicit state, rather than baking every conversation, trigger, or shop into hard-coded level logic. That is an architectural inference, not a recovered source-level module boundary. Do not implement the named script operations until their dispatch table, operands, and state changes have been traced.

## Combat roster admission

`FUN_00428240` admits an actor into one of two combat rosters after checking that an actor object exists, a related actor-data lookup succeeds, actor flag `0x10000` at `+0x132` is set, and bit 0 at `+0x18` is clear. Its nonzero side parameter selects the ally list; zero selects the enemy list. Each list has a ten-entry limit, and overflow reaches an error path with a side-specific message. The function clears one `0xBE8`-byte slot, stores the actor pointer and supplied value, sets two slot fields to 1, then increments that side's count. These are static roster facts; the meanings of the actor flags and most slot fields, combat turn sequencing, targeting, damage, and victory conditions remain unresolved.

The binary's defined strings also include names such as `PlayerParty`, `EnemyParty`, `AllyParty`, `Enemy1`–`Enemy10`, `Ally1`–`Ally10`, `CanDamage`, `LastAttacker`, `AverageDamageInflicted`, and `AverageDamageRecieved`. In this executable, references from these strings point into a pointer table rather than directly into code, so they are evidence of named data/engine concepts only; they do not establish a script API or behavior for each name.

### Reported post-attack pause (REA static trace, 2026-11-06)

The deeper trace connects the state/script processor `FUN_0043b180` to a candidate actor-action path. Its case `0x11` calls `FUN_0042fa60` with a selected actor and action-table value. The same action routine is also called from `FUN_00430500`. `FUN_0042fa60` either queues an actor/action pair or dispatches to `FUN_0042ee90` / `FUN_0042a310`, depending on global state. The meanings of the case and table fields are not established, so this is a candidate combat-action path rather than proof that it handles the reported attack.

In the `FUN_0042ee90` branch, the code initializes an actor state, checks related animation/state records, sets a state flag, and repeatedly advances it through `FUN_0042eb30` while the flag remains set. `FUN_0042eb30` updates related actors and delegates completion checks to `FUN_0042ad30`; the inspected routines have no direct `Sleep` call. This is consistent with an update-driven animation/state completion wait, rather than an explicit fixed-duration sleep in this path. It does not reveal the elapsed duration or prove that it causes the reported 2–3 second pause. The earlier inventory of `Sleep` callers still applies: renderer synchronization, an audio-state loop, audio command/shutdown routines, and CRT allocation wrappers were found, with no established connection from those sites to attack completion.

**Classification: Unknown.** No behavior change was made. The static trace identifies an animation/state-wait candidate, but a read-only runtime baseline is still needed to correlate it with the reported pause and measure its duration. Evidence for the earlier roster/script trace remains `ev_ee46f6c80961aa7b415c214d75dc9957b47235b96560f920fae9a9081cc64700`, `ev_695c7c815f4b360cfaed8cffb3f3aa8695beaf21857dd53a4c36a06798a8543d`, and `ev_ae50091b1272cfaf0c35b8b1b32cebfd3a67a75d9cc62d8eaa831dc15e3696ad`. New Evidence includes `ev_c18a0b9f21e22434c3a3312aa56dbc44a5e6c9968f634dff0ae74e0a01c2da03` (script/state processor dossier), `ev_57c518f154c988e66a02c644510ebf27f80d8b28ba91a8d20f2418df48415a45` / `ev_cc049c97f5cc8840494d0248323886b254fce496a70f21cf17a9da55b7472bc0` (action routine dossier / pseudocode), `ev_f036872a5a08fa58bbcf58f1a0522b5d4f21f2a0e53988615a62c97ad445f905` / `ev_a46b4e200b277fb9286da14c4fdcc66ef7646c283b604779e5c0c99ede04fbcb` (state setup / wait routine dossier / pseudocode), and `ev_f3b03b395d479b333aac5409938b4de91c298462873ce0974bec52bb0371b2a7` / `ev_d224121777ae914da0ff05cf978367844099eba30afe1f95691783e15bc62e10` (state advancement routine dossier / pseudocode). The 29-record bundle and complete ID index are in the [Evidence manifest](evidence-manifest.md).

### Combat pause follow-up (REA static trace, 2026-11-06)

The action/state path calls `FUN_00428c50` to schedule actor events. Its
`param_2` path adds a duration to a 64-bit clock pair before calling the event
scheduler; a caller in `FUN_0042ad30` supplies `(actor_counter - 2) * 0xfa`
clock units for one animation branch. The clock-unit conversion and counter
semantics are unresolved. The `FUN_0042ee90` path may advance
state synchronously through `FUN_0042eb30` until its completion flag clears.
This provides a plausible source for accumulated animation pacing, but the
counter's semantics, whether this path is the reported attack, and its total
elapsed time remain unestablished.

Classification remains **Unknown**. No timing change was made. New REA
Evidence: `ev_d0da0bc870c8af66a62521c7e7686aad670a2914afcf4f8cd1be2945dfd30885`
(`FUN_00428c50` pseudocode) and
`ev_1c2ca7af2f383bc7712c4ca5ea90f89164f736735cd7e629677c6f263d98c793`
(`FUN_00428c50` assembly). The related action, wait, state-advance, and
completion routines are also exported in the six-record
`septerra-rea-session-20261106-combat-pause-followup.evidence.json` bundle;
its complete ID index is in the [Evidence manifest](evidence-manifest.md).

### Combat scheduling follow-up (REA static trace, 2026-11-19)

REA re-examined `FUN_00428c50` and its helper `FUN_00439b40`. The scheduler
searches a ten-slot actor-event area for an available entry, selects an actor
value according to global mode and the current actor record, and stores event
fields. When `param_2` is nonzero, it adds that value to the global 64-bit
clock pair and stores the resulting due time. The other path clears the due
time and calls `FUN_00439b40`. That helper searches an existing object list
and updates a matching object, or calls `FUN_004331b0` to create one, then
passes it to `FUN_00439520`. These are decompiler-level structural
observations; the field meanings and relation to the reported post-attack
pause remain unknown. No duration, causal connection, or runtime behavior was
established.

Classification remains **Unknown** and no timing change was made. New REA
Evidence IDs are `ev_ad039d629e674b1b5a538f21b048367f8042e1d0ec668e27483d8c9dcddd12c3`
(`FUN_00428c50` dossier), `ev_271ca86904263fbe7efa3bc07006e973c93ffb59cedbad3c61bb33724f2b9e3e`
(`FUN_00439b40` dossier), `ev_e5366a68205f5ccc4e09a69ac53d21e01c8722126d9602be6427bd53cb4631ab`
(summary view), and `ev_0dec7d921a2caa913ca6ebbbdada05019129be9a5a2efb66a48921830927021d`
(`FUN_00439b40` pseudocode view). The four-record bundle is
`runtime-data/evidence/septerra-rea-session-20261119-combat-pause.evidence.json`;
its hash and complete ID index are in the [Evidence manifest](evidence-manifest.md).

### Combat state-path follow-up (REA static trace, 2026-12-02)

REA decompilation of `FUN_0042ad30`, `FUN_0042eb30`, and `FUN_0042ee90`
revisited the state-completion candidate. `FUN_0042ad30` dispatches on an
actor animation/state byte and may schedule one or more actor events through
`FUN_00428c50`; one branch supplies `(actor_counter - 2) * 0xfa` as the
duration argument. The observed callers of `FUN_0042ad30` are
`FUN_0042eb30` and `FUN_0042f170`. This is consistent with update-driven
animation/event pacing, but the state-byte meanings, time-unit conversion,
link to the reported attack, and total elapsed time remain unknown. No
runtime baseline was taken and no timing behavior was changed.

Classification remains **Unknown**. New REA Evidence IDs:
`ev_6336dfab588b857a05ad35ad8123f1282339667c516aa0357f9fe52b13e84760`
(`FUN_0042ad30` pseudocode),
`ev_4e67a9ace43d91bd90748c1a5c712490d61da2c57987db18e1a10c3e874e9c7f`
(`FUN_0042eb30` pseudocode),
`ev_9d74b100e8abfa7c1ef11bd069b4ebc037976dccb04c5b67359c55e82c8cfa2d`
(`FUN_0042ee90` pseudocode), and
`ev_4e56e6d7e8969d93805e94d9abfd74d26494dd45e7d3a18837832a3276b00af4`
(`FUN_0042ad30` callers). They are persisted in
`runtime-data/evidence/septerra-rea-session-20261202-combat-followup.evidence.json`;
the bundle hash and complete ID index are in the [Evidence manifest](evidence-manifest.md).

## Resource payload consumers

Direct callers of the generic key lookup/read helpers show that records are passed through format-specific loaders rather than treated as one undifferentiated database. The loaders below allocate/cache by resource key, validate a four-byte payload tag with `FUN_0040d040`, then interpret relative offsets inside the decoded record.

| Loader | Observed record behavior | What remains unknown |
|---|---|---|
| `FUN_0040f000` | Loads and caches `AM04` animation records. It relocates a series of offsets against the allocation base and passes an internal table to the animation parser. The cache stores a reference count and grows in 0x100-entry increments. | Field names, animation/frame semantics, and release-path ownership. |
| `FUN_0040d1d0` | Loads and caches `TX00` text blocks. The 32-bit word at `+4` controls a table of 0x0c-byte entries beginning at `+0x10`; the first 32-bit word of each entry is rebased against the decoded block base. It also maintains a reference count. | The remaining entry fields, encoding/localization rules, and conversation-level use. |
| `FUN_0040d420` | Loads `IL00` item-list records and rebases 32-bit offsets at `+4` and `+0x0c`. | Item fields, table lengths, and ownership rules. |
| `FUN_0040f5a0` | Loads and caches `CH14` character modules. A field at `+4` can name a nested `TX00` key; multiple offsets through `+0x68` are rebased. The loader creates a character-info array using a count at `+0x0c` and links entries with 0x120-byte records. | Meaning of module tables, character-info fields, and module-specific behavior. |
| `FUN_0040e2a0` | Loads a `GV00` global-variable record. It rebases the header offsets at `+4` and `+0x0c`, then rebases the first field in each 0x10-byte entry in a table whose count is at `+8`. | Variable types, names, initialization, and script-visible mutation semantics. |
| `FUN_0040fdf0` | Loads an `LV25` level record, rebases many header offsets, parses several tables, and initializes level/actor state. A selected 0x0c-byte entry can supply per-party positioning/state. | Semantic names for most fields and exact transition/update behavior. |

The tag checks and pointer rebasing are direct observations; the table meanings above stay deliberately narrow. A preservation reader should keep each decoded record as an owned bounded byte buffer, validate every `(offset, length)` pair, and expose typed views only after each format's schema is understood. In particular, the relative offsets are an input-format property and should not be converted into unchecked host pointers. The loaders' caches also imply that resource lifetime/refcount behavior is part of the engine interface, though a port can choose a safer ownership model if it preserves observable behavior.

## Graphics and audio initialization

The PE import table identifies `DirectDrawCreate` and ordinal 1 from `DSOUND.dll`; the latter is called in the routine at `00464390`. Ghidra call references identify `FUN_00403ea0` as the only direct caller of `DirectDrawCreate` in the analyzed image, and `FUN_00464390` as the caller of the DSOUND ordinal thunk.

`FUN_00403ea0` creates a DirectDraw object, sets cooperative level, creates surfaces, and in the fullscreen branch sets a display mode. Error paths explicitly name 16-bit/65,536-color windowed and fullscreen modes. It reads red/green/blue bit masks and recognizes RGB555 and RGB565 layouts. Thus a modern renderer needs to reproduce the game's 16-bit color and window/fullscreen presentation expectations, even if it stores frames in a modern format internally. The initialization at `FUN_00406090` also creates two surfaces with descriptor dimensions `0x280` by `0x1e0` (640 by 480).

The surface helpers show additional behavior: `FUN_00403b80` builds a DirectDraw surface descriptor and calls the object's `CreateSurface` slot; `FUN_00402710` clears/fills a surface through `Blt`; `FUN_004026b0` checks `IsLost` and calls `Restore` when necessary; `FUN_00402760` checks/recovers a lost surface before calling `Lock`; `FUN_004027b0` unlocks; and `FUN_00402af0` issues rectangle-based surface-to-surface `Blt` operations. These COM slot identifications follow the DirectDraw interface layout and the call argument shapes. In `FUN_004046e0`, the fullscreen path polls the target surface's `GetFlipStatus` slot and yields with `Sleep(0)` while waiting; the renderer also selects between a bulk copy into the target and rectangle blits based on runtime state. The bulk-copy helper `FUN_004059e0` copies twice its third argument in bytes; the call passes `0x4b000`, or 614,400 bytes, which equals a 640x480 16-bit frame. This strongly suggests a full-frame 16-bit copy in that branch. `FUN_00402850` / `FUN_004028e0` pair a nested lock/unlock on another surface and retain its pitch and pixel pointer for drawing helpers. The exact layer semantics and state conditions remain unresolved.

`FUN_00464390` calls DSOUND ordinal 1 (resolved to that DLL by the PE import table), sets the DirectSound cooperative level, creates a sound buffer, and supplies a PCM format structure. The constants decode to PCM format tag 1, 2 channels, 22,050 samples/second, 88,200 average bytes/second, 4-byte block alignment, and 16 bits/sample. This is the observed initialization format; it does not establish every music/effect source format, mixing behavior, or whether all sound paths use the same buffer format.

The audio service is asynchronous around that device layer. `FUN_004642d0` initializes DirectSound, creates a pipe, starts a worker thread at `004661f0`, and schedules a periodic multimedia timer with a `0x14` ms interval. Playback submission in `FUN_00464bb0` allocates a command/object hierarchy under a critical section, writes a command to the pipe, then yields. Shutdown cancels the timer, signals the worker to stop, polls for completion up to 50 times with 10 ms sleeps, and releases DirectSound objects and queued allocations. This supports a modern design with an audio worker/command queue separate from simulation; it does not recover the sound-record schema, exact callback cadence under load, or mixer policy.

## Save/load stream

Ghidra identifies a save writer at `00432600` and loader at `00432870`. The writer initializes the first 32-bit word to `0x47534353`; on-disk little-endian bytes are `53 43 53 47`, ASCII `SCSG`. It writes a revision value (the installed samples contain `1`), invokes several serializers, then writes a 32-bit value `5` at the end. The load routine checks the same magic, accepts revision `1` (or revision `0` only when an old-save flag is enabled), then reads 32-bit section IDs and dispatches IDs 0–4 and 8 to separate deserializers. The normal writer's terminal `5` reaches the loader's post-stream/default path. Other unknown IDs share that path, so malformed/unknown-ID handling still needs closer inspection.

Save path helpers are `00431f20` and `00431eb0`: the former creates a `savedata` directory under the configured game root. The latter constructs names for automatic slots `!WorldMap`, `!QuickSave`, and `!PreCredits`; slot 0 uses a stored/default name. Slot 3 bypasses this automatic naming branch, so its exact caller-selected behavior remains open. The loader opens the selected save read-only. The writer uses create/open modes based on its second argument and deletes a partially written file on failure. Installed filenames and README behavior are consistent with these static paths, but the precise extension-setting global and user-selected slot behavior were not traced.

Read-only checks of three installed saves (`armstrong.scg`, `!QuickSave.scg`, and `!WorldMap.scg`) found the same first four bytes `SCSG`, version word `1`, and final four bytes `05 00 00 00`. The save contents are not copied into this repository. Writer/loader tracing below identifies the high-level section payload shapes; field semantics and version migration behavior remain unresolved.

The writer's error path deletes a file that it has just failed to write. The loader opens a save read-only and reports signature/revision mismatch and unrecoverable section-load failures. These are static call-path observations; no save was created or modified during analysis.

### Save-section structure recovered from writer/loader pairs

Tracing the functions called in sequence by `FUN_00432600` and the matching switch in `FUN_00432870` identifies all six section handlers. The section ID is written by each section writer; revision and payload follow it. This is code-derived structure, not a parse of user save contents.

| Section ID | Writer / loader | Version evidence | Payload shape observed |
|---:|---|---|---|
| 0 | `FUN_00431f50` / `FUN_00432120` | Loader requires general-block revision 4. Writer emits a revision constant. | Global-variable values, level and state fields, several fixed-size state blocks, and a `0xc20`-byte block whose pointer-like values are converted to indices. The field meanings are mostly unknown. |
| 1 | `FUN_00424a00` / `FUN_00424bf0` | Loader accepts actor-block revisions 7–11 and selects older record sizes for earlier revisions; revision 11 uses `0x1c8`-byte records. | Nine fixed actor records plus a count and additional actor records selected from the world actor table. The writer filters those extras using actor flags. |
| 2 | `FUN_0043aad0` / `FUN_0043abf0` | Revision 0. | Counted list of `0x48`-byte active script instances. |
| 3 | `FUN_00434410` / `FUN_004346b0` | Revision 2. | Scene count, `0x78`-byte scene headers, nested `0x120`-byte records, and variable-size per-scene buffers. Loading reconciles entries against current scene/actor tables. |
| 4 | `FUN_0043d190` / `FUN_0043d320` | Loader accepts inventory revisions 0 and 1; the writer emits a revision constant. | Revision-1 path writes a count of nonempty inventory entries, six bytes per entry, then a fixed `0xdc`-byte slot table. Revision 0 has a separate legacy payload path. |
| 8 | `FUN_004324b0` / `FUN_00432540` | Revision 0; the loader reports “Poly block revision mismatch” for other values. | Count plus one 32-bit value per `0x1c`-byte actor-table entry. The loader restores these only when the saved count equals the current actor-table count; otherwise it consumes and discards them. |

This section map now covers the block dispatch and high-level payload shapes, but it is not enough to claim save compatibility. The general-state fields, actor record fields, inventory item/slot semantics, section-8 values, cross-revision migrations, malformed-input handling, and exact autosave triggers still need mapping. The file writer also stages all sections and removes the output file if any section write fails, so a reimplementation should parse/validate a save into temporary state before committing it to live gameplay state.

### Save-writer callers and named slots

Direct Ghidra call-reference and pseudocode inspection identified several callers of `FUN_00432600` (the save writer). These are static code observations, not runtime captures or REA Evidence:

- Slot 0 is saved from `FUN_00418250` after a UI transition helper returns; the caller checks the result. Its filename comes from the stored/default user name. This is consistent with a user-selected save flow, though the exact menu action and slot-3 naming flow are not established.
- Slot 1 (`!WorldMap`) is written by `FUN_00432eb0` after it updates world-map/party position state. The event that invokes this routine and its cadence remain unknown.
- Slot 2 (`!QuickSave`) is written by the window-procedure character-dispatch path for character code `0x74` (`t`) when gameplay-state guards pass; the corresponding `0x77` (`w`) path invokes the slot-2 loader. This describes the code path, not a confirmed runtime key binding.
- Slot 4 (`!PreCredits`) is written by `FUN_00416b60` before it sets the pending level key to `0x61a9`, provided the current level is different. This supports describing it as a pre-credits checkpoint path.

Slot names come from `FUN_00431eb0`; the writer-call relationships and guards come from the analyzed pseudocode/call references. The map narrows the autosave question: the pre-credits checkpoint condition and quicksave/load path are visible, while the WorldMap invocation/cadence, slot-0 UI action, and slot-3 behavior still need tracing.

## Implementation implications

- An asset reader should parse an explicit external root and manifest, then validate each index row before use: known selector, offset within file, stored length within remaining file bytes, and an explicit compression mode.
- Keep resource key lookup independent from file storage. The original index is sorted by key and resolves a key to a file selector plus record metadata.
- Represent logical length and stored length separately. Do not allocate from unchecked index values; apply a project-defined upper bound and report a specific malformed-record error.
- Treat compression selector 0 as stored bytes and selector 1 as LZO1X-compatible compressed bytes, as supported by the native decoder path and successful decompression of all 807 selector-1 records in this installation. Validate every decode against the indexed logical length and keep the original stored bytes external to source control.
- A save importer should validate `SCSG`, revision, section IDs, lengths, and terminator before mutating game state. Keep imported saves outside the repository and test parsers with synthetic data until schemas are documented.
- Store no original index, database, QuickTime movie, or save file in source control. Only this format description and independently authored parser code belong in the repository.
- Preserve active scene/script state in a distinct model layer if reconstructing save compatibility; the observed save loader restores 0x48-byte script instances and resolves actor/script references. Do not claim save compatibility until section schemas and revisions are fully characterized.

## REA reproduction (2026-11-05)

The live REA MCP (`rea-agents` 6.8.0) reported Ghidra 12.1.4 and Java 21 available. `open_binary` selected provider `ghidra` for the installed x86 PE and returned SHA-256 `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a`, matching the documented target. REA `analyze_function` produced dossiers with pseudocode and body/reference facets for the six selected functions:

| Address / function | REA Evidence ID | Verification recorded by dossier |
|---|---|---|
| `0x412b80` `FUN_00412b80` | `ev_b3e3ffc328303828aee76571ab3dd3b8e1309f9bb1dad5ecd8ed76a9c5b3f7f9` | Body `0x412b80–0x41390d`; pseudocode available; startup path and message-loop function inspected. |
| `0x445460` `FUN_00445460` | `ev_6fb75a2a6aa5c165f135eb403e538d6c7bd67ba0fb22e303e73eaccb50f770f4` | Body `0x445460–0x445871`; pseudocode available; manifest/index initialization inspected. |
| `0x445900` `FUN_00445900` | `ev_e703a49efb2b30d3f8266b61c5ade212296b79c41d4c9eb567d63e3b00f18175` | Body `0x445900–0x445a9b`; pseudocode available; key lookup inspected. |
| `0x445c80` `FUN_00445c80` | `ev_45edf27bde81f78b04a5998c4742644a701a32f2d1e8806d276d6d1b64c63bb4` | Body `0x445c80–0x445e17`; pseudocode available; record read/decompression dispatch inspected. |
| `0x432600` `FUN_00432600` | `ev_312b6878632971fe407ed9ff1ef0477c503e72e1c605527b0760962fb33b3258` | Body `0x432600–0x4327a9`; pseudocode available; save writer header and serializer dispatch inspected. |
| `0x432870` `FUN_00432870` | `ev_9336e21f2af6bef37e81e420cbf2593ebebf010d36e07e258483db26ddfff9da` | Body `0x432870–0x432e8a`; pseudocode available; save loader header/revision and section dispatch inspected. |

REA views confirm that startup constructs `septerra.mft` and calls `FUN_00445460`; the manifest initializer reads/parses the manifest and index; lookup operates on 32-byte entries and searches the key field; the reader selects a data file, uses entry offsets/spans, dispatches selector 1 to `FUN_00446260`, and checks the logical output length. The save writer initializes the `SCSG` magic and calls section serializers; the loader checks the same magic and dispatches section readers. These are static shipped-artifact observations, not runtime verification.

Remaining limits: Ghidra pseudocode is decompiler output, not source. The startup dossier has one unresolved call; function relationship edges omit unresolved computed/indirect destinations. Value-flow extraction is truncated for startup and save-loader dossiers. This pass did not fully remap every index field, every save-section payload, startup registry/path helper `FUN_00412a00`, or runtime save triggers. The complete REA Evidence bundle for this session was exported to `runtime-data/evidence/septerra-rea-session-20261105.evidence.json` (36 records); it is outside the repository.

## REA reproduction: paths and decompressor (2026-11-06)

The live REA MCP (`rea-agents` 6.8.0) reported Ghidra 12.1.4 and Java 21. The installed executable was opened read-only through provider `ghidra`; REA and `sha256sum` both reported SHA-256 `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a`. The target was closed after exporting the REA bundle to `runtime-data/evidence/septerra-rea-session-20261106.evidence.json` (20 records, 1,161,046 bytes).

### Path selection and manifest path parsing

REA function dossiers and pseudocode views record the following observations:

| Function | REA Evidence ID | Observed body | Verification |
|---|---|---|---|
| `FUN_00412a00` | `ev_c8230109866ed42159ea6626258cff6d472a090861a97afbe5d37b38e469a2ee` | `0x412a00–0x412b7e` | Full pseudocode view; reads `InstallPath`, then `SourcePath`; fallback branch and volume defaults inspected. |
| `FUN_00431d50` | `ev_9d8094cf10583be96f7dfa952354305fc477b71816bac244ebbef7f18e575bfe` | `0x431d50` | Pseudocode view; registry open/query/close path inspected. |
| `FUN_00446040` | `ev_5ce7cb215f007562ec2a43ba6836f450e40b2b3bff1431687d127f7734841b1b` | `0x446040` | Full pseudocode view (3,502 UTF-16 code units); all parser branches inspected. |

`FUN_00431d50` opens the `HKEY_LOCAL_MACHINE` hive at `SOFTWARE\\Valkyrie Studios\\Septerra Core`, queries the requested value into the caller's buffer (254-byte query capacity in the decompilation), closes the key, and returns success only when the query status is zero. `FUN_00412a00` queries `InstallPath` first and copies it to one global buffer; after that succeeds it queries and copies `SourcePath` to a second buffer. If either required lookup fails, it reads `.`/`septerra.ini` settings and reports “Game has not been properly installed.” The normal path also reads volume settings, defaulting the master/music/FX/speech values to 100 when missing; `volumeMinimum` is copied only when found.

`FUN_00446040` branches case-insensitively on `[OPTION]` and `[LOCAL]`. Ordinary entries are prefixed with the stored `SourcePath`, then the entry suffix is appended; the return value is the selector character at offset 3 minus `'0'`. `[LOCAL]` and `[OPTION]` entries use the stored manifest-directory prefix and append their suffix after the respective marker. `[LOCAL]` returns 0; `[OPTION]` returns -1, which the caller uses as the optional marker. These concatenations do not insert or normalize separators in the inspected helper: the supplied prefixes control separator behavior. This confirms the root rules statically but does not establish absolute-path handling, buffer safety, or runtime retry behavior. The earlier summary that ordinary entries include a selector digit and filename is consistent with this dossier.

### Internal decompressor

| Function | REA Evidence ID | Observed body | Verification |
|---|---|---|---|
| `FUN_00446260` | `ev_9def03229c21a26129dd6f02021aa037efb0860b04c42eda2aba616788aa6bb3` | `0x446260` | Pseudocode view; wrapper/global setup and dispatch inspected. |
| `FUN_004462c0` | `ev_a9034e909c30a1566f273653f29cae28a72e99fef1bf7b60ee6f0e3a9b46b742` | `0x4462c0` | Pseudocode view; input-refill helper inspected. |
| `FUN_00446520` | `ev_4205c221915bb65097b86163164317f3e00b2b00660c49c834ad1399353e5f4f` | `0x446520` | Full pseudocode view (9,185 UTF-16 code units); token decoder inspected. |

The wrapper initializes shared input/output state, calls `FUN_004462c0` to obtain input, then invokes `FUN_00446520` with the supplied buffers and refill callback. The refill helper caps a read to the remaining requested input amount and uses `_fread`. The decoder handles literal runs, length extensions, back-references, and an end marker, with refill calls when the current input span is exhausted. This is consistent with the LZO1X-compatible algorithm already identified from direct Ghidra and independently validated against all 807 compressed records using system `lzo1x_decompress_safe`; the external byte test is not REA Evidence. This pass adds REA-recorded code-path evidence, not runtime execution or malformed-stream safety guarantees.

Limitations: the pseudocode is Ghidra decompiler output, not original source. Pointer arithmetic and calling-convention/type recovery may obscure exact buffer contracts. The functions contain no original source names. Runtime path resolution, buffer overflow behavior, malformed compressed input handling, and decompressor safety have not been verified.

## REA reproduction: resource consumers and save-section pairs (2026-11-05 prior pass)

The live REA MCP reported `rea-agents` 6.8.0 and Ghidra 12.1.4. The installed executable was opened read-only through provider `ghidra`; its SHA-256 matched `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a`. For every function below, `analyze_function` recorded a dossier and `procedure_pseudo_code` recorded a direct pseudocode view through REA. The code observations below come from those REA views, not from unrecorded Ghidra output.

### Format-specific resource consumers

| Function | REA dossier Evidence ID | REA pseudocode Evidence ID | Code observation confirmed |
|---|---|---|---|
| `FUN_0040f000` animation | `ev_260228d4ce58d4a4cb18438690af0800c78736366ab517b271fb54c7aa033bdb` | `ev_041e378cf35d2cfaae9f3eb1e7e32e1ea7142f26352f444bda5b2285850a30aa` | Looks up/reads a record, checks `AM04`, rebases multiple offsets, and keeps a key/refcount cache. |
| `FUN_0040d1d0` text | `ev_f2522db289d9a87fbb40e0e2b7abf25968a03c33e2de8d5dd308bfab6c690abc` | `ev_70e9e8f74a323264462116c569aeb6fbddc4e4873a73b253cea4f1ae70bf6f3d` | Checks `TX00`; prior table walk in the decompiler uses the count at `+4`, 0x0c-byte entries from `+0x10`, and rebases the first entry word. |
| `FUN_0040d420` item list | `ev_292f1c20a39cff1817db19f886a6893ed901b20078e67f352d35076894c6eb74` | `ev_804b33476dbee25ba82dc432a9ce645cc998232d4d0a4643bfe5e3e80be48dbc` | Checks `IL00` and rebases relative offsets at `+4` and `+0x0c`. |
| `FUN_0040f5a0` character module | `ev_e7e9d0f705d6b2547575dc54ca9d17aa5762d4c9a5beb1441d3067c4080c7abc` | `ev_5130b2421a54db23d5adf8797dfe120d018c2c4e7f01309d9bf5d518fce9291c` | Checks `CH14`; the word at `+4` is passed to the `TX00` loader, and the module's offsets/tables are rebased. |
| `FUN_0040e2a0` globals | `ev_c7da8eb743c569e8b271c19a3c2c10b73f7f429200c47f72723cc1fdde3149d7` | `ev_8f2eaf7b86a9eef16be42dbe80bdba73d8ce780909e5ac858ff1e95bf7f268c7` | Checks `GV00`; rebases header offsets and the first word of counted 0x10-byte entries. |
| `FUN_0040fdf0` level | `ev_51312a6546473e1a1ea153945213c281ad4265a88a735d603b64a53932f7f647` | `ev_06f9fe497ef12e39620e337498b585d08c06d84abebd34c4ad1bef207a0e5d91` | Reads a keyed record, checks `LV25`, writes the requested key into the loaded block, then continues through offset rebasing and level initialization. |

This pass confirms consumer-to-generic-reader flow and tag checks. It does not identify the semantic names of most table fields, resource lifetime requirements, script-visible meanings, or the full relationship between nested records. Ghidra pseudocode is not original source; the level dossier's value-flow summary is truncated, and unresolved/indirect flows remain possible.

### Save-section reader/writer pairs

REA dossiers and pseudocode views cover all six section IDs dispatched by the outer save loader. The writers set IDs 0, 1, 2, 3, 4, and 8 in their section records; paired loaders read and dispatch their revisions/payloads. Each row lists both Evidence IDs in `writer dossier / writer pseudocode; loader dossier / loader pseudocode` order.

| Section | Writer Evidence IDs | Loader Evidence IDs | Pair observations confirmed |
|---:|---|---|---|
| 0 general | `ev_5407d163f5e75b3d02454d28fff39d0238e335093ea8320fb85710d6e1714ade` / `ev_2113f250551a253919a8cc8a5ab0f4b1558d634b9c13425605c928e20de74001` | `ev_dd011db7ece2f9a9a4a8f5f6c8c6d813aeac4a87819b17f51827bfb878ba7587` / `ev_15104bd492b72f9eef4a2e3dfe5e97ccbbcb75a227ddb3aff830dd96dbeba98e` | Writer stages fixed state and a 0xc20-byte block with pointer-like entries converted to indices; loader requires revision 4 and restores the general/global state. |
| 1 actors | `ev_3ae1b39a573f6f8d3666331f1eb6b2717ef2c578dce774713a3a8272a3779650` / `ev_f0c1e67ae0004b0cade4274870ec3adc3f3e2a5fbe599cbadd1de81b866c2efd` | `ev_922b2fc09332d00e404cae94c8f7c50030b2a11a7a3580f3651a715315d8f06c` / `ev_890a474a88cf6fae98d000a0af731d3a2e0570556c259a40437b8f590ef9e282` | Writer emits nine fixed actor records plus filtered world actors; loader accepts revisions 7–11 and selects record size by revision (revision 11 uses 0x1c8 bytes). |
| 2 scripts | `ev_deffa11e11e70acee4e987e790dd0352c9a5d5ea18e74a0c9fc0a56dfaeaea47` / `ev_bf45dbe31924da9e661df5772c21a3885aa45b7b113e6708bec4f991cd559f3d` | `ev_148ccb46f5f6610fb2cbda48ebe4babb5205054763b5f81227ddbef3210d2caa` / `ev_55e2ab350f449559f568b36d82921fd0ee91f99ebe6d4f709e63d04af097cf8f` | Writer emits counted 0x48-byte instances; loader requires revision 0, reconstructs actor/script references and adjusts timing/state. |
| 3 scenes | `ev_d3b93b4cf81eb43ebe41cc3ea00248a9e99e8a551441d5f6a443cb575bf7c195` / `ev_a4611a27d40072913f2029dfbc2eb938fb5eedf21a156d38fb856e2ad4576043` | `ev_04757f8b86f2fe8aad42d3c08e8b2a9abad13ec2ee908654c80ca3ffefe6799a` / `ev_0bb63e7ccfdf0ca21a3defbee40fee556531d82eca7c050b97639f466d571ffe` | Writer emits scene headers and nested records including 0x78- and 0x120-byte blocks plus variable buffers; loader reads these and reconciles saved data with current scene/actor tables. |
| 4 inventory | `ev_6c01670e07d458e1063a4d01bef2136d33be847c4bf3d9c9c7911dc00956ad09` / `ev_32f033db655229513bd255237b4a28e97d4bcd5cef57e3d0ac745f132755dc8d` | `ev_6d3f57a4bda8bb9542502c86d9d96e2387d9258d32c644e56df56d4754dec07b` / `ev_2a37420fdb35913581f289865c58971e23a143d20edc1b8cca1d5f612052bf89` | Writer emits counted six-byte entries and a fixed 0xdc-byte slot table; loader supports revisions 0 and 1 with separate legacy/current paths. |
| 8 polygon | `ev_865abc4eae0529feeaa10beed79e119b9ca88f8bf2cd76fb616feea804b4e404` / `ev_363ea81c098507d7bf18f3cb088537ee70efb0d6e2fbf020bbb1770ac485ecde` | `ev_17b6e358371a18920f32c4e42418732d12a8fdf6059d701bca33af375ff4b2a0` / `ev_782b37b5b7df8e398145be9e82bc7f5a9145bfea1245f6c8093acf978336279f` | Writer emits revision 0, count, and one word per 0x1c-byte actor entry; loader requires revision 0 and consumes values, applying them only when the saved/current counts match. |

The save dossier value-flow summaries were available and untruncated; this does not remove decompiler/type uncertainty or establish the meaning of serialized fields. No save file was opened or parsed in this pass. No game execution, save creation, or tests occurred. The 54-record REA evidence bundle was exported to `runtime-data/evidence/septerra-rea-session-20261105-nextwork.evidence.json` (6,803,331 bytes; SHA-256 `117bd6672ddaeaaa2fb4fcfbe369977ba9879514ced6e67b37d54d046432aeb1`) outside the repository, then the binary session was closed. It contains 18 `analyze_function` dossiers, 18 `procedure_pseudo_code` records, and 18 `inspect_analysis_view` summary projections. The table above uses dossier IDs and pseudocode-view IDs; summary projection IDs are not cited as the underlying dossiers.

Remaining save uncertainties include general and actor field semantics, inventory/polygon meaning, revision migration behavior beyond the observed branches, malformed/truncated input behavior, and exact save triggers. The resource schemas likewise remain partial despite confirmed loader and tag paths.

## REA reproduction: save and manifest edge cases (2026-11-05)

The current REA session opened the installed x86 PE through Ghidra 12.1.4; REA reported SHA-256 `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a`. Ghidra 12.1.4 and configured Java 21 passed provider checks. No save file was opened. The new Evidence bundle is `runtime-data/evidence/septerra-rea-session-20261105-save-path.evidence.json` (13 records, 3,552,378 bytes; SHA-256 `613e75eb1939d4217115271f60605182f3a88489bd3e25e1700bc174d584d9ad`). Five new unique IDs from this bundle are indexed in the Evidence manifest; eight records resolve to IDs already indexed in earlier durable bundles.

### Save-section revision and malformed-input behavior

The outer loader `FUN_00432870` accepts stream revision 1, or revision 0 only when its old-save flag is enabled. It reads section IDs and dispatches 0–4 and 8. A failed section reader exits through the unrecoverable-load path. An unrecognized ID takes the same post-load/default path as terminal ID 5, rather than an explicit invalid-ID error. The direct REA pseudocode evidence is `ev_beb10e24bc77ccd07f46dcb3fefdabb2fb9726cc6bf00c5e29037a2628df222e`.

The shared read helper `FUN_00431e20` calls `ReadFile` for the requested byte count and rejects a short read, recording error `0x26`; a failed system read records `GetLastError`. Its null-destination path advances the file pointer and checks that the requested displacement was achieved. This supports exact-read failure handling for truncated fields, but does not establish that partially applied section state is rolled back. Evidence: `ev_e4c091ed28d7822228dd65eff35a21b946cac37a93c8fbd56291b99c17c03de1`.

The actor loader `FUN_00424bf0` accepts revisions 7–11 and adjusts record size and compatibility flags for older revisions; values outside that range take an “Actor block revision mismatch” path. For accepted data it requires the saved actor record size to match the selected size before reading records. The current dossier and pseudocode are `ev_922b2fc09332d00e404cae94c8f7c50030b2a11a7a3580f3651a715315d8f06c` and `ev_890a474a88cf6fae98d000a0af731d3a2e0570556c259a40437b8f590ef9e282`. Existing section-pair evidence remains the source for the other revision gates: general 4, scripts 0, scenes 2, inventory 0/1, and polygon 0 (see the section table above). These are code observations; serialized field meanings and full migration semantics remain unresolved.

### Absolute paths and malformed manifest input

The manifest initializer `FUN_00445460` copies the supplied source root, reads the manifest and index into allocated buffers, and derives index row count as `index_size >> 5`. The inspected path does not validate that the index size is a multiple of 32; a trailing partial row is therefore excluded by the shift. The manifest and index `_fread` results are not checked in this path. The manifest allocation is exactly the reported file length and line processing relies on NUL-terminated text after replacing newline bytes. A final unterminated line has no explicit terminator added in the inspected path; short reads are not detected explicitly (the allocation is zero-initialized), so malformed/truncated behavior remains unverified. The initializer copies each parsed path through a 248-byte local buffer without an observed length check. This is a static bounds concern, not a runtime crash claim. Evidence: `ev_87ad2ccd88e334228de4ae1a94432ebfa1acb783b6c3f91a1a7d89be1631b045` and dossier `ev_f59013e68e0f939463ac63644c88e8142de8bdf94a3c872335ac6c72974701cc`.

`FUN_00446040` recognizes `[LOCAL]` and `[OPTION]` case-insensitively, then concatenates their suffixes to the manifest-directory prefix. Ordinary lines are always prefixed with the configured `SourcePath`, even when the suffix looks absolute; there is no absolute-path override or separator normalization in the observed helper. Ordinary selectors are computed as `line[3] - '0'`; the caller rejects values greater than 1 but does not explicitly reject every negative result. Thus malformed selector characters below `'0'` are not shown to be rejected at this check. The helper writes into the caller’s fixed 248-byte path buffer using unbounded copies in the decompilation; maximum line/path lengths and safety are unresolved. Evidence: `ev_2fb3f39be3ad3e2b0c10cca314c5c6827b35a8a89ad104b689047a1c118cac46` and `ev_5ce7cb215f007562ec2a43ba6836f450e40b2b3bff1431687d127f7734841b1b`.

All observations above are static REA/Ghidra views, not runtime behavior. No manifest or data file was modified, and no malformed input was supplied to the installed game. The Ghidra provider did not confirm cleanup at session close; its temporary workspace and re-derivation plan are recorded in `volatile-artifact-manifest-20261105.tsv` and the session log.

## REA reproduction: PE citation recovery and bounded index sample (2026-11-06)

The installed executable hash again matched `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a`. Through REA 6.8.0, primary records were exported for PE load configuration, PE resources, GNU objdump file/section/symbol views, PE imports, managed classification, and desktop inventory. The import view is complete (7 DLLs, 169 imports); PE resources are complete (11 resources); desktop inventory is complete within the 2,000-entry/64 MiB request bounds (596 entries, 539 file probes, 36,262 bytes read). The managed result is not managed because the PE has no CLI directory. Six citations retain their original IDs; the managed primary dossier is `ev_e99af62bd9ae8e0c0de26042a2795135fb5092cf16406b56585cfba8b9908ad2`, and the replacement desktop inventory is `ev_ce53b7dc616487c2e066c544789a5b83b03c83b6bc2cfd460ea1443f67dc6b85`. Details and superseded IDs are in [the Evidence manifest](evidence-manifest.md).

For a bounded resource observation, REA opened the external index and `text.db` as raw-binary x86 targets and recorded small byte ranges; no extracted file or payload copy was written. Index row 485 at offset `0x3ca0` identifies key `0x05000001`, selector 3, offset 0, logical/stored length `0x1216`, compression selector 0 (`ev_d52791a517cf1f43e9c14d16de9877190356a3d5c3248f5aa0f7950f7e66cf9b`). The first 16 bytes at that resource offset are `54583030d9000000de07000001000000`, beginning with `TX00` (`ev_07d8db301de3a6c190c3ab670ff911cc219014f59fb50d49484433109429f309`). Because this record is uncompressed, its stored and reader-output bytes are identical. The last eight index bytes at `0x361f8` are `007a1f359c15bf01`, yielding the two little-endian words above (`ev_07d88ed99b2b4cebb2b5241e06a2927039853acbd3c80e0775a1cb2d2d9b0c65`). The observed bytes do not establish the opaque fields' meanings or characterize a compressed payload. A first index row sample is also retained as `ev_e66e9c1a057c3f98aa7f01fd47bb35715b5e09c7b3107596fd19ad742acf72fc`.

The three observation bundles are under the durable ignored root `runtime-data/evidence/`; sizes and SHA-256 values are in the manifest. The managed/desktop re-derivation bundle is stored there as well. The raw Ghidra target sessions were closed after export.
