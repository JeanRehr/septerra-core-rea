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

- At the start of every REA-dependent session, call REA `binary_session` and
  confirm the MCP responds, cleanup is clear, and the required provider is
  available. Tool-list presence alone is not a connection check. If REA is
  unavailable or the status call fails, report that blocker and stop
  REA-dependent work. Do not open a target just to check connectivity.
- On 2026-12-18, `binary_session(refresh_candidates=true)` responded from REA
  `rea-agents` 6.9.0 with `open=false`, `cleanup_pending=false`, and Ghidra
  available; no target was opened. Ghidra 12.1.4 remains the last locally
  verified version from `application.properties`; it was not run this session
  and no Ghidra launcher was on `PATH`. Shell Java is OpenJDK 27.0.1.1.
  Configured REA Java 21.0.13.1 was reported by the prior provider check and
  was not rechecked. Rust/Cargo 1.99.0 were rechecked. The installed
  `septerra.exe` was hashed read-only and matches
  `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a`.
- Only
  `x86_64-unknown-linux-gnu` is installed locally. The Linux host has FFmpeg 9.1
  development/runtime libraries (`libavcodec` 63.24.100, `libavformat`
  63.16.100, `libavutil` 61.19.100, `libswscale` 10.5.100, and
  `libswresample` 7.6.100). The local host lacks MinGW, Windows FFmpeg
  libraries, and the macOS SDK/FFmpeg libraries; local cross-compilation is
  not maintained because native GitHub Actions runners now provide the
  platform build checks.

## Last session

Date: 2026-12-18. Two tasks were completed in handoff order (both
handoff-recommended): wire gamepad input into the desktop adapter, then route
modal input through a focus-managed UI. The first adds Bevy gamepad button,
axis, and connection event handling, approved control mappings, stick/D-pad
movement, and focus/disconnect clearing. The second adds a Gooey pause dialog
opened by Escape in the non-movie shell or by the approved Start action; its
Resume and Cancel actions close it. Modal capture clears gameplay input, and
movie controls are gated while the modal is open. The user approved upgrading
the pinned framework to Bevy 0.20.1 and adding Gooey 0.66.0 after the selected
UI libraries were found incompatible with the previous Bevy 0.18 pin.

`cargo check --locked -p desktop`, `cargo test --locked -p desktop` (11
passed), `cargo fmt --all -- --check`, and `git diff --check` passed. Tests
use synthetic inputs. No physical controller, interactive UI runtime, or
cross-platform CI run was performed after the Bevy upgrade. No new REA
Evidence IDs were created. The approved modern remapping, gamepad, and modal
focus capabilities are recorded as an Intended divergence using the existing
input Evidence IDs. The prior 2026-12-18 CI/REA session record remains in the
session log once; it is not duplicated here.

The REA status response is ephemeral and re-derivable with
`binary_session`; no target was opened. The executable identity was hashed
read-only and matched the recorded SHA-256. Build output is under ignored,
workspace-local `target/` and regenerable from `Cargo.lock`; the synthetic
temporary TOML file was removed by its test. Test and command output is
re-derivable from the checks above. No REA bundle or raw game artifact was
created, and no volatile artifact remains at risk.

No install files were written, no assets were copied or extracted, and no
user saves were read, created, or modified. The original executable was not
run.

## Divergences / intended changes

Each deliberate change from original behavior is recorded here once it has
been classified (see below). Until classified, an issue stays in the backlog,
not here. Rationale must cite Evidence IDs or a recorded baseline; a
"classic vs modern" toggle is preferred where feasible, with the default
stated.

| # | Behavior | Classification | Rationale / evidence | Toggle? | Default | Status |
|---|---|---|---|---|---|---|
| 1 | Modern remapping, gamepad controls, and modal UI focus navigation | Intended | Deliberate modern input capability; original input paths are documented by REA Evidence `ev_ab17eb75ac5d23f9e52b24d90fb9c6b4bb7badf9bcd99af3bc5b6b0cbb21bc62`, `ev_b9fcb9783ddb38c1538d1c66ad305292cc8be63ce17ec2e46bb881cb77ca796e`, and `ev_fef48aa94d85e0cd45b13b3f7a274a2694d907307bfda8405896f538e4a9ebca`; modern behavior is defined in the approved `docs/input-acceptance-criteria.md` | Yes; Classic profile remains available | Classic keyboard profile; gamepad/UI controls available when present | Implemented in desktop adapter; hardware and interactive runtime verification remain open |

The user-approved Classic profile uses this installation's INI values when readable and falls back to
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

- **Language/framework:** Rust with **Bevy 0.20.1** pinned and
  **bevy_gooey 0.66.0** pinned for desktop UI focus/navigation. Bevy is
  pre-1.0 and API churn is real. The dialogue-heavy, turn-based RPG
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
  `bevy_ui_actions` (Morrowind-style dialogue interaction, once a compatible
  Bevy 0.20 release is available), and `bevy_gooey` 0.66.0 (focus, skins,
  gamepad navigation, save-name fields). If UI assembly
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
- **Compatibility:** Bevy 0.20.1 desktop targets — Linux x86_64, Windows
  x86_64, macOS Apple Silicon and Intel, and Steam Deck (SteamOS/Linux
  x86_64). Internal resolution 640×480 with letterboxing and integer
  scaling. Convert RGB555/RGB565 source pixels to 32-bit at load; an
  optional quantization shader can preserve their look. Resample original
  stereo 16-bit 22,050 Hz PCM to the playback device rate; keep asynchronous
  worker/command-queue semantics behind `Audio`, not Combat.
- **Known media/platform risks:** `ffmpeg-next` 9.1 is selected and works
  with the host's FFmpeg 9.1. The user reports green native Linux, Windows,
  and macOS CI builds and synthetic FFmpeg decode probes. This does not verify
  Steam Deck hardware behavior. Keep the binding behind `VideoPlayer`; if a
  target-platform build fails, gather evidence before changing the backend.
  Steam Deck audio-device change detection and native-Linux lag belong in
  `desktop` adapters, never `core`.
- **Current LZO binding:** `core` uses pinned pure-Rust `lzo` 0.1.4 with no
  native library requirement. Native Windows and macOS builds are reported
  green in CI.
- **Current UI pins:** Bevy 0.20.1 and Gooey 0.66.0 compile on the local
  Linux target. The available `bevy_ui_actions` 0.3.x line targets Bevy 0.19;
  keep it out of the workspace until a Bevy 0.20-compatible version is
  confirmed. Cross-platform CI for the new pin remains unverified.

## User-prioritized backlog

The user is the source of "better". Session task selection draws from this
list first, then from analysis backlog further down. Items remain user-stated
intent; use their Evidence and classification status below before making any
behavior change.

The initial first-light checkpoint (runnable headless inspector, 32-byte
index reader, case-insensitive filesystem, and portable LZO decoder) was
completed and accepted on 2026-11-17. Native Windows and macOS builds and the
synthetic FFmpeg smoke probe are reported green in GitHub Actions; this is
cross-platform build/runtime smoke verification, not Steam Deck hardware
verification. This is core implementation, not a divergence from original
behavior.

1. **Bevy 0.20 compatibility:** run the native CI matrix after the approved
   Bevy 0.20.1/Gooey 0.66.0 upgrade. Confirm compatible releases of
   `bevy_talks` and `bevy_ui_actions` before adding those dialogue adapters;
   the available `bevy_ui_actions` 0.3.x targets Bevy 0.19.
2. **Headless game-session milestone:** implement the first deterministic
   `GameSession`/clock boundary and a synthetic movement transition in
   `core`, keeping Bevy types in `desktop`. Define its acceptance criteria
   against the ports-and-adapters architecture before implementation.
3. **HotKeys intent (Unknown):** the executable fallback and INI loader
   behavior are now established through REA. Why the user-reported installed
   INI values differ from the compiled defaults remains unknown. Do not
   repeat the identical fallback-byte read or change the INI.
4. **Combat pause (~2–3 s), Unknown — deferred:** do not pursue a runtime
   baseline until the reimplementation has enough of a combat state machine
   to compare against. Static tracing of the candidate action/update path may
   continue opportunistically; do not change combat timing before
   classification.
5. **FFmpeg portability:** the Linux, Windows, and macOS native CI build and
   synthetic decode smoke checkpoint is complete. Leave the runner matrix as
   configured unless concrete incompatibility evidence justifies a change.
   Steam Deck device/runtime behavior remains unverified.
6. *(Reserved)* "Sea of others" — the user has additional QoL/bug items not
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
The 2026-12-17 FFmpeg command-line decode checks and 2026-12-17 app/build
checks, and the 2026-12-18 desktop input checks, are not REA Evidence. The
CLI findings and re-derivation commands are
durable in `docs/reverse-engineering/movie-backend-evaluation.md` (SHA-256
`df60028dc89a050106ec5b5c4dfa23af66354852210f5f14de0211e6887a26d6`). This
console output was not retained; re-derive with the closeout commands. No new
Evidence IDs were produced. The 2026-12-18 user-reported CI status and REA
status response are recorded in the dated session entry; no Actions log was
retained, and REA status can be re-derived with `binary_session`.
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
The failed direct shell probe from 2026-11-28 left no required file. Live
REA connectivity was confirmed again with `binary_session` on 2026-12-18.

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

The 2026-12-18 desktop input implementation is durable in `Cargo.toml`,
`Cargo.lock`, `README.md`, `crates/desktop/Cargo.toml`,
`crates/desktop/src/input.rs`, `crates/desktop/src/main.rs`, and
`docs/preservation-architecture.md`; the current `Cargo.lock` SHA-256 is
`19f50c454888593f4fba25c7ccaf48a94124b2969a23e83da40c3c34ab7c01de`.
Synthetic tests and formatting/diff checks are verification, not REA Evidence;
no new Evidence IDs or bundles were created. Their output can be re-derived
with the commands in the session closeout. The temporary synthetic TOML test
file was removed; ignored workspace `target/` output is regenerable. No
volatile artifact remains at risk.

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

- REA 6.9.0 reported `open=false`, `cleanup_pending=false`, and Ghidra
  available on 2026-12-18. Ghidra 12.1.4 is installed; shell Java is
  27.0.1.1. Configured REA Java 21.0.13.1 was reported by the prior provider
  check and was not rechecked on 2026-12-18. No target was opened and no
  cleanup blocker was created.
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
  two words' meanings remain unknown. Native Linux, Windows, and macOS CI
  builds and synthetic FFmpeg decode probes are reported green. Steam Deck
  hardware/runtime behavior remains unverified.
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
  confirmed for M1.DB on Linux. Other-title integration remains unverified;
  platform CI probes check runtime loading and basic synthetic decoding.
- Remaining technical uncertainty: absolute-path edge cases; malformed
  manifest and compressed-input behavior; save-field semantics and revision
  migrations; runtime save triggers/autosave cadence; resource payload schema
  meanings; physical-controller and interactive UI runtime behavior; combat
  action-completion flow. Cross-platform CI after the Bevy 0.20.1 upgrade is
  also unverified.
- No save file was opened or parsed. Resource-consumer and save-section
  observations are static code paths, not runtime observations.

## Recommended next work

The prior recommendations to wire gamepad input and route modal input through
the UI focus layer are complete at their stated synthetic-checkpoint. The
first next task is user-directed by the revival goal and the now-approved
framework change: run the native CI matrix with Bevy 0.20.1/Gooey 0.66.0 and
confirm all configured targets build. Then implement the first deterministic
headless `GameSession`/clock boundary and a synthetic movement transition in
`core`, with acceptance criteria defined against the ports-and-adapters
architecture. Keep Bevy out of `core`. Dialogue integrations remain gated
only on finding compatible Bevy 0.20 releases of `bevy_talks` and
`bevy_ui_actions`; do not add the known-incompatible `bevy_ui_actions` 0.3.x.

Combat-pause runtime observation remains deferred until the reimplementation
has a state machine suitable for comparison. Static tracing has not
established causality or duration; do not change timing before classification.

The existing native runner matrix and synthetic FFmpeg probe were reported
green before the Bevy 0.20.1 upgrade. Re-run the matrix for this material
compatibility-target change; do not otherwise alter runner configuration
unless a runner fails.

## Boundary and test confirmation

The install was accessed only to hash the executable read-only; it matched the
recorded identity and was not run. No install files were written, no assets
were copied or extracted, and no user saves were read, created, or modified.
Synthetic desktop tests and formatting/diff checks were run; they used no game
data or saves. The install and save boundaries were respected.
