# Session handoff

## Project goal and installation/asset boundary

Build a source-based reimplementation of Septerra Core that runs on modern
platforms and deliberately improves the experience (bug fixes, modern
controls, quality-of-life changes), using reverse engineering of the
installed game as the evidence base. Faithfulness is the default; every
deliberate change is a logged divergence, never an accident of the port. The
end goal is a source-available revival with clear QoL improvements.

- Workspace: `/home/jeanr/programming/septerra-core-rea` (Git initialized).
- Installation: `/data/SteamLibrary/steamapps/common/Septerra Core/`.
- `.gitignore` excludes `/assets/`, `/original-install/`, `/runtime-data/`,
  `/savedata/`, and `*.scg`.
- Do not modify the installed game, copy/extract assets into this repository,
  or place saves in source control. Do not read, create, or modify user saves
  without explicit approved need.
- Running the original read-only for baseline observation is allowed when it
  does not modify the install and does not touch user saves; say so when done.
- Direct Ghidra output is supplementary only; it is not REA Evidence without
  an REA-recorded Evidence ID.

## Established facts

- `septerra.exe` is an x86 PE with SHA-256
  `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a`. It is
  native Windows code using DirectDraw, DirectSound, and WinMM; no managed
  runtime was detected. Exact compiler/toolchain remains unresolved.
- The native resource index has 32-byte records. REA and static traces
  identify key, file selector, offset, logical length, compression selector,
  and stored length. All 807 selector-1 entries previously decoded as
  LZO1X-compatible; the internal refill/token-decoder path was reproduced
  through REA. The all-record byte validation is an external-byte check, not
  REA Evidence.
- The final two index words are recorded by REA as `0x351f7a00` and
  `0x01bf159c`; their meanings remain unknown. One selector-0 text record
  (key `0x05000001`) was sampled through REA and begins with `TX00`;
  compressed payload schemas remain unresolved.
- The `.scg` stream has `SCSG`, sections 0–4 and 8, with partially mapped
  serializers/loaders. Field semantics, migrations, and some save triggers
  remain unresolved.
- REA dossiers cover startup/path setup, manifest/index initialization,
  lookup and record reads, decompression, six typed resource consumers, the
  outer save writer/loader, and all six section reader/writer pairs. Details,
  IDs, and limitations are in
  [code and format findings](reverse-engineering/code-and-format-findings.md);
  all exported records are indexed in the
  [Evidence manifest](reverse-engineering/evidence-manifest.md).
- The save loader requires exact-size reads; short reads set error `0x26`,
  and failed section loads reach an unrecoverable-load path. Unknown section
  IDs use the same post-load/default path as terminal ID 5. Actor section
  revisions 7–11 select older record sizes. Manifest paths are direct
  prefix-plus-suffix concatenations; absolute-looking suffixes are not
  recognized specially. The manifest/index read path has no observed `_fread`
  result checks, index row count is `size >> 5`, and the parser uses a
  248-byte path buffer without an observed length check. These are static
  observations; see the current-session section in code and format findings.
- The eight previously unresolved PE/inventory citations are now durable or
  replaced in current findings. The managed primary dossier is
  `ev_e99af62bd9ae8e0c0de26042a2795135fb5092cf16406b56585cfba8b9908ad2`; the
  replacement desktop inventory is
  `ev_ce53b7dc616487c2e066c544789a5b83b03c83b6bc2cfd460ea1443f67dc6b85`.
- The combat roster routine `FUN_00428240` uses separate ten-slot ally and
  enemy lists; eligibility depends on actor flags (`0x10000` set, bit 0 at
  `+0x18` clear). Its caller `FUN_0043b180` and resolved Sleep callers were
  inspected, but static evidence does not explain the reported post-attack
  pause; classification remains Unknown.
- A deeper 2026-11-06 trace found a candidate action/state path: case `0x11`
  in `FUN_0043b180` calls `FUN_0042fa60`; one branch enters
  `FUN_0042ee90`, which repeatedly advances an actor state through
  `FUN_0042eb30` until its completion flag clears. This is update-driven and
  contains no direct `Sleep` in the inspected path, but does not prove it is
  the reported attack pause or reveal elapsed time. Classification remains
  Unknown. Details and Evidence IDs are in code-and-format findings.
- Input is event-driven through window procedure `FUN_00411730`; arrow keys
  and I/J/K/L set directional state. `GetAsyncKeyState` checks Shift in two
  gameplay routines. `FUN_00442bf0` loads `[HotKeys]` bindings consumed by
  mode-sensitive dispatcher `FUN_0040a8d0`. Fixed T/W character paths perform
  quick-save/load in gameplay state. The loader uppercases the first
  character of each INI entry. Initialized executable bytes establish
  defaults Q/A/Z/W/E/R/T/Y/Y/U/X in HotKeys order; the duplicate Y keys are
  distinct context-sensitive bindings. The dispatcher produces internal
  event values by mode. Details and Evidence IDs are in
  [code and format findings](reverse-engineering/code-and-format-findings.md).
- A fresh static combat trace found `FUN_00428c50` schedules actor events by
  adding values to a 64-bit clock pair; one animation branch supplies
  `(actor_counter - 2) * 0xfa` clock units. Unit conversion and counter
  semantics remain unresolved. This may contribute to cumulative pacing,
  but does not establish that it is the reported post-attack pause or its
  duration. Classification remains Unknown.

**Install observations (user-reported filesystem/log facts; not REA Evidence).**

- `septerra.mft` is 387 bytes and consists only of `[LOCAL]` entries (19
  entries after the header). Ordinary and `[OPTION]` parser branches are not
  exercised by this install. Every asset resolves from the manifest's parent;
  `SourcePath` does not affect this install.
- Manifest paths use lowercase names such as `m2.db`, while disk files use
  uppercase names such as `M2.DB`. Wine masks this case difference; native
  Linux does not. The core filesystem resolves case-insensitively and reports
  missing or ambiguous paths clearly.
- The installed executable's initialized HotKeys defaults are
  `Q/A/Z/W/E/R/T/Y/Y/U/X` in action order; a fresh REA read at `0x4a43f8`
  returned `QAZWERTYYUX1` (Evidence
  `ev_428d7aeeeab488c73e8c99d7e21e01c3157932dbd56559c9bb82cf19ed57da50`).
  The shipped INI overrides three entries with `Player3Select = Y`,
  `FormPartySelect = Z`, and `RunSelect = Z`, yielding
  `Q/A/Y/W/E/R/T/Z/Z/U/X`. Whether the difference is a deliberate INI
  override or a recording error remains unresolved. REA's 2026-12-03 trace
  of `FUN_00442bf0` confirms that each initialized global is used as the
  `GetPrivateProfileStringA` fallback, then the returned first character is
  uppercased and stored. New Evidence is
  `ev_f9746ff0947c30b579f220526246d76e2d78932dc98a16c0f32f0cc1873ef7f2`;
  fallback bytes remain supported by
  `ev_428d7aeeeab488c73e8c99d7e21e01c3157932dbd56559c9bb82cf19ed57da50`.
  The 2026-11-28 byte-identical read added no new Evidence and was not
  repeated. The INI values remain user-reported filesystem observations, not
  REA Evidence; intent remains unresolved. See code-and-format findings and
  the durable Evidence bundle.
- Both `savedata/` and `Game/savedata/` exist; runtime save root is unknown.
  Do not resolve this without an approved save-related task.
- The original executable runs under Wine on the user's machine; the earlier
  crash was from a forced close. Read-only runtime observation is permitted
  when it leaves the install unchanged and does not touch saves.

## Current REA/Ghidra/environment state

- On 2026-12-17, live `binary_session` reported REA `rea-agents` 6.9.0,
  `open=false`, `cleanup_pending=false`, and Ghidra available. No target was
  opened this session. The installed Ghidra headless executable is
  present at
  `/home/jeanr/programming/mcp/ghidra/ghidra_12.1.4_PUBLIC/support/analyzeHeadless`;
  its `application.properties` reports version 12.1.4. Shell Java is
  OpenJDK 27.0.1.1; the prior live provider check reported configured REA
  Java 21.0.13.1. That configured Java was not rechecked in this turn.
  Ghidra was not run. The installed
  `septerra.exe` was hashed
  read-only and matches SHA-256
  `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a`.
- Rust/Cargo 1.99.0 were rechecked this session (`rustc` and `cargo` 1.99.0).
  Only `x86_64-unknown-linux-gnu` is installed. The Linux host has FFmpeg 9.1
  development/runtime libraries (`libavcodec` 63.24.100, `libavformat`
  63.16.100, `libavutil` 61.19.100, `libswscale` 10.5.100, and
  `libswresample` 7.6.100). No MinGW compiler, Windows FFmpeg libraries, or
  macOS SDK/FFmpeg libraries were available. Linux x86_64 build/link passed;
  Windows and macOS cross-target verification is blocked on those missing
  prerequisites.

## Last session

Date: 2026-12-17. First-light was complete. Task 1 was handoff-recommended:
verify FFmpeg portability. `cargo build -p desktop` built and linked on Linux
x86_64 with the installed FFmpeg 9.1 libraries, the target triple shared by
Steam Deck. This does not establish Steam Deck runtime behavior. Checks for
`x86_64-pc-windows-gnu` and `x86_64-apple-darwin` stopped because their Rust
`core`/`std` targets are not installed. Only the Linux target is installed;
MinGW and platform FFmpeg libraries/SDKs are also absent. Task 1 remains
blocked until those prerequisites are supplied; do not repeat the same checks
before the environment changes.

Task 2 was handoff-recommended and reached its bounded keyboard-input
checkpoint. The desktop app now forwards Bevy `KeyboardInput` and
`WindowFocused` messages to `DesktopInputAdapter`, initializes the adapter
from the explicit install root, and retains the latest logical `InputFrame`.
`cargo check -p desktop`, `cargo build -p desktop`, `cargo fmt --all -- --check`,
and `git diff --check` passed. No project tests or runtime input checks were
run. Gilrs/gamepad event capture and modal UI focus integration remain open.
No new REA Evidence IDs or divergences were created.

The source change is durable in `crates/desktop/src/main.rs` (SHA-256
`9d9a2f8724cda3629900b0785708bd2217b3b87d26a7b060f460aeff16e98860`). Build
output is under ignored, workspace-local `target/` and is regenerable from
`Cargo.lock`. Cross-target Cargo dependency downloads are in the external
Cargo cache and are regenerable from the lockfile. Command output was not
retained and can be re-derived with the closeout commands. No temporary
artifact or new REA Evidence bundle was created.

REA 6.9.0 reported `open=false`, `cleanup_pending=false`, and Ghidra available;
no target was opened. Ghidra 12.1.4 is installed. Shell Java is OpenJDK
27.0.1.1; configured REA Java 21.0.13.1 was reported by the prior provider
check and was not rechecked this turn. Cargo and rustc are 1.99.0. The
executable hash matches its recorded identity. The five install-context facts
remain recorded above. The original executable was not run; only its hash was
read. No assets were copied or extracted, nothing was written to the install,
and no user saves were read, created, or modified.

## Divergences / intended changes

Each deliberate change from original behavior is recorded here once it has
been classified (see below). Until classified, an issue stays in the backlog,
not here. Rationale must cite Evidence IDs or a recorded baseline; a
"classic vs modern" toggle is preferred where feasible, with the default
stated.

| # | Behavior | Classification | Rationale / evidence | Toggle? | Default | Status |
|---|---|---|---|---|---|---|

No implemented divergences are recorded yet. The user-approved Classic
profile uses this installation's INI values when readable and falls back to
compiled defaults only when the INI is absent or unreadable; reset-to-classic
restores those same values. The INI values' intent remains **Unknown**. This
implementation follows the approved INI/fallback behavior, so no divergence
row is needed. Compiled fallback values are supported by
`ev_428d7aeeeab488c73e8c99d7e21e01c3157932dbd56559c9bb82cf19ed57da50`
(initialized bytes at `0x4a43f8`, 2026-11-17); controls-design context is
`ev_ab17eb75ac5d23f9e52b24d90fb9c6b4bb7badf9bcd99af3bc5b6b0cbb21bc62`.
Configurable remapping and gamepad support are implemented in the input
profile/adapter layer as **Intended** new capabilities, not bug fixes.
Modern remaps are stored as TOML in the modern OS user configuration
directory, outside the game installation.

Classification values:

- **Bug** — clearly wrong or unsafe: crash, lost input, broken state, dead
  wait, unreachable code path.
- **Intended** — original design pacing or feel. Changing it is an
  enhancement, not a fix.
- **Hardware-dependent** — timing or limits that were fine in 1999 and are
  wrong now: fixed sleeps, frame-count waits, CPU-speed or resolution
  assumptions.
- **Unknown** — needs a baseline or more tracing before any change.

## Correctness and test strategy

Use TDD as the correctness strategy:

- **Discovery:** immediately after an REA-established format fact, write a
  characterization test against an independently authored synthetic fixture
  (test-after-discovery). The user authors or independently reviews
  acceptance criteria. Cite the establishing Evidence ID or runtime baseline
  in a test comment or name. Tests are verification, not Evidence.
- **Known-spec logic:** classic test-first red-green-refactor.
- **Save compatibility:** snapshot/approval tests plus round-trip tests for
  user-approved expected representations. Use the `insta` crate for
  snapshot/approval artifacts. Use synthetic or reimplementation-generated
  fixtures unless a specific save is approved for analysis.
- **Parsers:** `proptest` (or `quickcheck`) property tests on synthetic
  inputs, including bounds, malformed values, and round-trip invariants where
  understood. Run headlessly under `cargo test`.
- **Timing:** virtual time behind the `Clock` port trait so combat can be
  verified without real waits or a display.
- **Mutation testing (optional, once parsers stabilize):** `cargo-mutants`
  to check that tests actually constrain behavior rather than just
  executing it.

The LLM writes implementations; the user authors or independently reviews
acceptance criteria. Do not accept tests and implementation produced from the
same prompt: tests that merely mirror LLM-written code are not verification.
No real game bytes, decoded payloads, or user saves belong in the repository.
Tests and test results never receive or substitute for REA Evidence IDs.

## Chosen language, architecture, and compatibility target

- **Language/framework:** Rust with **Bevy 0.18+** (pin the minor version;
  Bevy is pre-1.0 and API churn is real). The dialogue-heavy, turn-based RPG
  at 640×480 is not performance-bound; the language choice is driven by
  correctness under AI-assisted development, not performance. Rust's borrow
  checker and ownership model reject a large class of memory-safety and
  concurrency hallucinations at compile time, which complements the test
  harness and Evidence discipline. Use `bevy_talks` for branching dialogue
  graphs, `bevy_ui_actions` for Morrowind-style dialogue-box interaction,
  and `bevy_gooey` for menus, focus navigation, settings, and save-name
  fields. Use the `steamworks` crate (formerly `steamworks-rs`) for Steam
  Deck detection, cloud saves, and overlay support. The dialogue/UI layer is
  the known cost of this choice for this genre; accept it as a managed risk,
  not a surprise.
- **Known risk (Bevy UI):** Bevy's UI layer is the weakest fit for a
  dialogue-heavy RPG. Mitigations: `bevy_talks` (dialogue graphs),
  `bevy_ui_actions` (Morrowind-style dialogue interaction), `bevy_gooey`
  (focus, skins, gamepad navigation, save-name fields). If UI assembly
  becomes the bottleneck, the framework is swappable at the presentation
  layer while `core` remains the correctness layer.
- **Architecture:** Cargo workspace with ports-and-adapters and a headless
  `core` crate:
  - `crates/core` — library crate with no Bevy, winit, gilrs, cpal, FFmpeg,
    or OS references. Contains asset readers (manifest, 32-byte index, LZO,
    `LV25`/`TX00`/`AM04`/`CH14`/`IL00`/`GV00`), the `.scg` parser/writer and
    revision migration, world/combat/dialogue/actor/inventory/script-instance
    state, and port traits `Renderer`, `Audio`, `Input`, `Clock`,
    `FileSystem`, `VideoPlayer`.
  - `crates/desktop` — binary crate; the only crate that references Bevy
    (and its transitive crates: winit, gilrs, cpal, rodio). Implements the
    ports: Bevy `Camera2d` rendered to a 640×480 offscreen target with
    integer scaling; audio via `bevy_audio`/rodio/cpal (or a
    `cpal`+ring-buffer adapter if the original worker/command/timer
    semantics require it); input via Bevy input resources plus `gilrs` with
    a remapping layer; `std::time::Instant` or `bevy_time` monotonic clock;
    `std::fs` read-only external-root filesystem; FFmpeg (via `ffmpeg-next`,
    `rsmpeg`, or a platform-native backend) behind `VideoPlayer`.
  - `crates/tools` — binary crate; headless asset inspection, format
    validation, save round-trips against synthetic fixtures. Depends on
    `core` only.
  - `crates/core` integration tests — headless `cargo test`; no display, no
    window.
  - Hard rule: Bevy, winit, gilrs, cpal, FFmpeg, and OS types must not leak
    into `core`. Gameplay and persistence logic must be testable without a
    window.
- **Compatibility:** Bevy 0.18+ desktop targets — Linux x86_64, Windows
  x86_64, macOS Apple Silicon and Intel, and Steam Deck (SteamOS/Linux
  x86_64). Internal resolution 640×480 with letterboxing and integer
  scaling. Convert RGB555/RGB565 source pixels to 32-bit at load; an
  optional quantization shader can preserve their look. Resample original
  stereo 16-bit 22,050 Hz PCM to the playback device rate; keep asynchronous
  worker/command-queue semantics behind `Audio`, not Combat.
- **Known media/platform risks:** `ffmpeg-next` 9.1 is selected and works
  with the host's FFmpeg 9.1, but it is maintenance-only and cross-platform
  linking remains unverified. Keep it behind the `VideoPlayer` port; if a
  target-platform build fails, gather evidence before changing the backend.
  Steam Deck audio-device change detection and native-Linux lag belong in
  `desktop` adapters, never `core`.
- **Current LZO binding:** `core` uses pinned pure-Rust `lzo` 0.1.4 with no
  native library requirement. Windows/macOS cross-target compilation has not
  yet been verified.

## User-prioritized backlog

The user is the source of "better". Session task selection draws from this
list first, then from analysis backlog further down. Items remain user-stated
intent; use their Evidence and classification status below before making any
behavior change.

The initial first-light checkpoint (runnable headless inspector, 32-byte
index reader, case-insensitive filesystem, and portable LZO decoder) was
completed and accepted on 2026-11-17. Cross-target Windows/macOS builds remain
unverified. This is core implementation, not a divergence from original
behavior.

1. **HotKeys intent (Unknown):** the executable fallback and INI loader
   behavior are now established through REA. Why the user-reported installed
   INI values differ from the compiled defaults remains unknown. Do not
   repeat the identical fallback-byte read or change the INI.
2. **Combat pause (~2–3 s), Unknown — deferred:** do not pursue a runtime
   baseline until the reimplementation has enough of a combat state machine
   to compare against. Static tracing of the candidate action/update path may
   continue opportunistically; do not change combat timing before
   classification.
3. **FFmpeg portability:** build/link the selected adapter against the
   frozen Windows, macOS, and Steam Deck targets; do not change backend
   selection without presenting concrete incompatibility evidence.
4. *(Reserved)* "Sea of others" — the user has additional QoL/bug items not
   yet itemized. Ask the user to enumerate and prioritize before adding them.

Analysis backlog retained from the prior handoff, lower priority than the
above but not dropped:

- Resolve save-root uncertainty (`savedata/` vs `Game/savedata/`) before
  save-format work; do not do so during first-light.
- Save-field semantics, actor-record migrations, and rollback after partial
  section reads.
- Manifest/path edge cases beyond the static observations already recorded.
- Resource payload schemas for `LV25`, `TX00`, `AM04`, `CH14`, `IL00`,
  `GV00`, `VSSF`.
- Steam Deck audio-device change detection and native-Linux lag are known
  risks; address them only in `desktop` platform/audio adapters if
  encountered.

## Evidence durability

Status: **Prior Evidence bundles, the HotKeys byte observation, the
2026-11-19 combat trace, the 2026-11-28 byte-identical re-export, the
2026-12-02 combat follow-up, and the 2026-12-03 HotKeys loader trace are
durable.** Live REA status after close on 2026-12-03 was `open=false`,
`cleanup_pending=false`.
The 2026-12-17 FFmpeg command-line decode checks and this session's app/build
checks are not REA Evidence. The CLI findings and re-derivation commands are
durable in `docs/reverse-engineering/movie-backend-evaluation.md` (SHA-256
`df60028dc89a050106ec5b5c4dfa23af66354852210f5f14de0211e6887a26d6`). This
session's console output was not retained; re-derive with the closeout
commands. No new Evidence IDs were produced.
Durable root: `runtime-data/evidence/` (ignored by Git). Tracked manifest:
`docs/reverse-engineering/evidence-manifest.md`. It indexes all prior REA
bundles and IDs.

- `septerra-rea-session-20261106-combat-controls.evidence.json` — 59
  records, 12,843,961 bytes, SHA-256
  `b16bfdc40dfad6bb9143430ea44be2112cbfffd35a16875dd6d102648409686c`.
- `septerra-rea-session-20261106-combat-action.evidence.json` — 29
  records, 4,897,205 bytes, SHA-256
  `8e6a166488097a040c6ae98140290147cf24877ca0cca77e03495e5cfa70cf1a`.
- `septerra-rea-session-20261106-controls-design.evidence.json` — 4
  records, 63,076 bytes, SHA-256
  `99b8cc48b817b408a9ff5f5a52d32b0bbe6b83ce50e042c95063c58993f94a22`.
- `septerra-rea-session-20261106-combat-pause-followup.evidence.json` — 6
  records, 46,067 bytes, SHA-256
  `421cf4a999ee6ad9f848f14fd81e6e0b2f3aab303c32df7b6e8123a50b23729a`.

All earlier bundles remain indexed in
`docs/reverse-engineering/evidence-manifest.md`. The 2026-11-17 session
created the following one-record REA bundle:
`septerra-rea-session-20261117-hotkeys.evidence.json` — 1 record, 4,777
bytes, SHA-256
`b2eb262a99b7fcfb792f86ae1e90e6cdb3243e0694bb3dce27518e93830daf9f`.
Its Evidence ID is
`ev_428d7aeeeab488c73e8c99d7e21e01c3157932dbd56559c9bb82cf19ed57da50`.
No synthetic test directories were created. Build outputs are under ignored
workspace `target/` and regenerable with the documented `cargo run`; Cargo's
external crate cache is regenerable from the durable `Cargo.lock`. Console
output can be re-derived with the closeout commands. The ephemeral Ghidra
database was closed after Evidence export; re-derive by opening the verified
executable through REA and reading initialized bytes at `0x4a43f8`. The
historical 2026-11-05
provider inventory remains at
`docs/reverse-engineering/volatile-artifact-manifest-20261105.tsv` (162
entries; SHA-256
`b0576c670c3fa62657afe5c2d30e9ee3852ef39c763d4862d645875258bcad22`); its
previously observed temporary executable/cache are no longer present and no
current artifact is at risk. If needed, re-derive by reopening the verified
executable through REA after confirming cleanup is clear.

The 2026-11-18 FFprobe metadata summary is durable at
`docs/reverse-engineering/movie-metadata-findings.md`, SHA-256
`0d6892e5bf2ddd4a124da2884ae502293559e1509ffb96370461c5b88ff888a0`.
FFprobe console output is not retained and can be re-derived from the external
installation without extracting streams. No volatile artifact remains at
risk.

The 2026-11-19 combat REA bundle is durable at
`runtime-data/evidence/septerra-rea-session-20261119-combat-pause.evidence.json`
(4 records, 291,666 bytes, SHA-256
`941c0affbea9566df2f88d5f4ebae93aefecd7acd0a170cd6914ec660bdc158b`) and is
indexed in `docs/reverse-engineering/evidence-manifest.md`. Its Evidence IDs
are listed in the last-session record above. The Ghidra session was closed;
reanalyze the verified executable through REA to reproduce the static trace.
The FFmpeg decoder availability note is durable at
`docs/reverse-engineering/movie-backend-evaluation.md`, SHA-256
`fa29f60d5bc7995f5264519e0dbccca48385cbe7d57c6b421c546979062aa4e7`;
decoder output can be re-derived from the installed FFmpeg without opening
movie files.

The 2026-11-28 one-record REA bundle is durable at
`runtime-data/evidence/septerra-rea-session-20261128-hotkeys-recheck.evidence.json`
(4,777 bytes, SHA-256
`b2eb262a99b7fcfb792f86ae1e90e6cdb3243e0694bb3dce27518e93830daf9f`). It
is byte-identical to the 2026-11-17 HotKeys bundle and reuses Evidence ID
`ev_428d7aeeeab488c73e8c99d7e21e01c3157932dbd56559c9bb82cf19ed57da50`;
the Evidence ID index already resolves that ID. The reviewed criteria are
durable at `docs/input-acceptance-criteria.md` (SHA-256
`b25a122fd50463302254b1ecfa6f3a2cbfe5cb39fbcc721de8ac829d6b3b10fd`).
The failed direct shell probe left no required file; rerun REA's
`binary_session` diagnostics to verify the provider instead of relying on
that sandbox-blocked command.

The 2026-12-02 combat follow-up bundle is durable at
`runtime-data/evidence/septerra-rea-session-20261202-combat-followup.evidence.json`
(4 records, 34,214 bytes; SHA-256
`d82991509191c49b5c10396a9ba1b2643aaeb80ce20663ba0fcf3c0c08358e51`). Its
four Evidence IDs are indexed in `docs/reverse-engineering/evidence-manifest.md`.
The Ghidra analysis database was closed after export. The 2026-12-02 FFprobe
and FFmpeg console output was not retained; codec metadata is summarized in
`docs/reverse-engineering/movie-backend-evaluation.md` and can be re-derived
from the external installation with metadata-only FFprobe queries and the
recorded decoder-list command. No raw movie data or user saves were persisted.

The 2026-12-03 HotKeys loader trace bundle is durable at
`runtime-data/evidence/septerra-rea-session-20261203-hotkeys-recheck.evidence.json`
(1 record, 7,626 bytes; SHA-256
`02a5c2cd1cef8f73f446639d8a4522b1af8929a06069894daceb6de248905bb5`). Its
Evidence ID is `ev_f9746ff0947c30b579f220526246d76e2d78932dc98a16c0f32f0cc1873ef7f2`.
The Ghidra analysis database was closed after export. No other volatile
artifact remains at risk.

The 2026-12-03 Input implementation is durable in the workspace. SHA-256:
`crates/core/src/input.rs`
`cd93598109ccb46cf13d4a22801ada266c087a054e076f048df17fa50317cffd`;
`crates/desktop/src/input.rs`
`c3ec69e3518ed7c3cd4ab3e3091828141a27637c2d7957e5707ebfd896f5054b`;
`docs/input-acceptance-criteria.md`
`7de84c71f941e9b69e21b874768d12031cdc59a8079adaa8b7673605ca4ba7e4`;
`docs/preservation-architecture.md`
`a50e21e5dc235e6873e5a0de03e3fa017b93df7645f1d27c75c170d407d0965e`;
and `Cargo.lock`
`9e59914ecb36877dd3b7729e7b0d6c8e02a2813ff7687a5597bcc06486ca704c`.
`cargo test --workspace --offline` output is re-derivable. Its temporary
synthetic TOML file was removed; build output remains under ignored,
workspace-local `target/` and is regenerable from the lockfile. No REA bundle
or raw game artifact was created for Input, and no volatile artifact remains
at risk.

## Blockers, open questions, and limits

- REA 6.9.0 reports `open=false`, `cleanup_pending=false`, and Ghidra
  available. The installed Ghidra version is 12.1.4. Shell Java is 27.0.1.1;
  configured REA Java 21.0.13.1 was reported by the prior provider check and
  was not rechecked this turn. This session did not open a REA target or
  create a cleanup blocker.
- **HotKeys intent (Unknown):** the durable REA byte observation records
  executable fallback defaults `Q/A/Z/W/E/R/T/Y/Y/U/X`; the shipped INI has
  Player3/FormParty/Run values that produce `Q/A/Y/W/E/R/T/Z/Z/U/X`. The
  approved Classic profile uses the readable INI values and uses compiled
  defaults only when it is absent or unreadable. Whether the overrides were
  deliberate or a recording error remains unresolved. The loader's per-key
  fallback behavior is supported by
  `ev_f9746ff0947c30b579f220526246d76e2d78932dc98a16c0f32f0cc1873ef7f2`;
  compiled defaults are supported by
  `ev_428d7aeeeab488c73e8c99d7e21e01c3157932dbd56559c9bb82cf19ed57da50`.
- **Save-root uncertainty (open):** both `savedata/` and `Game/savedata/`
  exist; runtime save root unconfirmed. Resolve before save-format work.
- The inspector decoded all 807 selector-1 records to their indexed lengths
  with the pure-Rust decoder, but this is an external-byte compatibility
  check, not REA Evidence; payload schemas remain uncharacterized. The last
  two words' meanings remain unknown. Linux x86_64 FFmpeg build/link passed;
  Windows/macOS checks are blocked because their Rust targets and native
  FFmpeg prerequisites are not installed. Re-derive only after the toolchain
  environment changes.
- REA static code views do not establish runtime behavior. Decompiler output
  is not original source; indirect calls and value-flow summaries may be
  incomplete.
- Combat pause remains Unknown: static tracing found a candidate animation
  wait and a scheduler branch with data-derived clock units, but did not
  establish the unit conversion, causality or duration. Runtime observation
  is deferred until the reimplementation has a combat state machine suitable
  for comparison. Do not change combat timing until classified.
- Movie metadata confirms SVQ1 video and QuickTime IMA ADPCM audio in all 13
  indexed movies; CLI seek/decode checks passed for all 13. Integrated
  `ffmpeg-next` 9.1 playback, audio, video presentation, and controls were
  confirmed for M1.DB on Linux. Other-title integration and cross-platform
  FFmpeg linking remain unverified.
- Remaining technical uncertainty: absolute-path edge cases; malformed
  manifest and compressed-input behavior; save-field semantics and revision
  migrations; runtime save triggers/autosave cadence; resource payload schema
  meanings; runtime input behavior; combat action-completion flow. The
  Bevy keyboard and window-focus events now reach the desktop adapter; gilrs
  gamepad capture and modal UI-focus integration remain to be wired.
- No save file was opened or parsed. Resource-consumer and save-section
  observations are static code paths, not runtime observations.

## Recommended next work

The desktop root slice and the integrated M1.DB movie slice are complete.
The user accepted `ffmpeg-next` 9.1 for this integration; the maintenance-only
status and target-platform linking remain material follow-up risks.

1. **Resume FFmpeg portability checks only after prerequisites change:** Linux
   x86_64 build/link is verified. Windows and macOS checks are blocked by
   missing Rust targets and native FFmpeg toolchains/SDKs. Do not repeat the
   same cross-target checks until those prerequisites are installed. Do not
   change backend selection without concrete incompatibility evidence and
   user review.
2. **Continue desktop input integration:** Bevy keyboard and window-focus
   messages now feed the normalized adapter. Add gilrs gamepad capture and
   route modal UI input through the Bevy UI focus layer; keep gameplay logic
   headless in `core`.

Combat-pause runtime observation remains deferred until the reimplementation
has a state machine suitable for comparison. Static tracing has not
established causality or duration; do not change timing before classification.

## Boundary and test confirmation

This session hashed `septerra.exe` read-only; no installed manifest, index,
movie, or save was opened. The original executable was not run. No install
files were written, no assets were copied or extracted, and no user saves
were read, created, or modified. Linux `cargo check` and `cargo build` passed;
Windows/macOS cross-checks stopped at missing Rust targets. No project tests
were run. The install and save boundaries were respected.
