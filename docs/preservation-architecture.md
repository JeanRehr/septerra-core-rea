# Preservation architecture: evidence-led proposal

This is implementation guidance for a future source-based reimplementation. It is not a description of recovered original source code. The shipped executable is a native 32-bit Windows PE with DirectDraw, DirectSound, and WinMM imports; the install also contains proprietary data formats, QuickTime movies, and save files. Several container and save-section layouts are partially mapped, while the internal engine structure and many payload field meanings remain unknown. See [current findings](reverse-engineering/current-findings.md) for evidence IDs and limits.

## Repository and asset boundary

- Keep the Steam installation and all original assets outside this Git repository.
- Accept an explicit external install/data directory at runtime. Validate required files and report missing, unknown, or unsupported versions without modifying the supplied files.
- Keep path selection configurable: startup reads `InstallPath` and `SourcePath` from `HKEY_LOCAL_MACHINE\\SOFTWARE\\Valkyrie Studios\\Septerra Core`; `InstallPath` locates `septerra.mft`, ordinary manifest file entries use the `SourcePath` prefix, and `[LOCAL]`/`[OPTION]` entries resolve from the manifest directory. Separator handling and absolute-path edge cases remain open. A modern preservation build should accept the roots explicitly instead of requiring registry edits.
- Keep original save files outside source control as well. Test data in this repository should be independently authored, synthetic, or created by the reimplementation.
- Record filenames, version tags, and hashes in local diagnostic output only when useful; do not silently copy assets into build or test directories.

The existing `.gitignore` excludes `/assets/`, `/original-install/`, `/runtime-data/`, `/savedata/`, and `*.scg` as defense in depth. It does not replace keeping the real installation outside the workspace.

## Chosen implementation architecture

The implementation language is **Rust**. This dialogue-heavy, turn-based RPG
targets 640×480 and is not performance-bound; the language choice is driven
by correctness under AI-assisted development, not performance. Rust's
borrow checker and ownership model reject a large class of memory-safety and
concurrency mistakes at compile time, which complements the test harness and
Evidence discipline. The compiler is still not a substitute for verification,
and the correctness strategy below governs behavioral correctness.

Use **Bevy 0.20.1** pinned as the cross-platform presentation framework with
desktop targets for Linux, Windows, macOS, and Steam Deck. The desktop UI
focus/navigation layer uses pinned `bevy_gooey` 0.66.0. Use `bevy_talks` for
branching dialogue graphs and `bevy_ui_actions` for Morrowind-style
dialogue-box interaction when compatible releases are available; use Gooey
for menus, focus navigation, settings, and save-name fields. Use the
`steamworks` crate (formerly `steamworks-rs`) for
Steam Deck detection, cloud saves, and overlay. Bevy's UI layer is the
known weak fit for a dialogue-heavy RPG; treat that as a managed risk (see
Known risks), not a surprise. If Bevy UI becomes the bottleneck, the
presentation framework is swappable while `core` remains the correctness
layer.

Use ports-and-adapters with a headless core, laid out as a Cargo workspace:

- **`crates/core`** is a library crate with zero Bevy, winit, gilrs, cpal,
  FFmpeg, or OS references. It owns asset readers (manifest, 32-byte index,
  LZO, LV25/TX00/AM04/CH14/IL00/GV00), the `.scg` parser/writer and revision
  migration, world/combat/dialogue/actor/inventory/script-instance state,
  and the port traits `Renderer`, `Audio`, `Input`, `Clock`, `FileSystem`,
  and `VideoPlayer`.
- **`crates/desktop`** is a binary crate and the only crate that references
  Bevy (and its transitive crates). It implements the ports with Bevy
  `Camera2d` rendered to a 640×480 offscreen target with integer scaling;
  audio via `bevy_audio`/rodio/cpal (or a `cpal`+ring-buffer adapter if the
  original worker/command/timer semantics require it); input via Bevy input
  resources plus `gilrs` with a remapping layer; `std::time::Instant` or
  `bevy_time` monotonic clock; `std::fs` read-only external-root filesystem;
  and FFmpeg (via `ffmpeg-next`, `rsmpeg`, or a platform-native backend)
  behind the `VideoPlayer` trait.
- **`crates/tools`** is a binary crate and depends on `core` only. It
  provides headless asset inspection, format validation, and save
  round-trips against synthetic fixtures.
- **`crates/core` integration tests** run headlessly under `cargo test`
  and create no display or window.

Hard rule: Bevy, winit, gilrs, cpal, FFmpeg, and OS types must not leak into
`core`. Combat, dialogue, save, and actor logic must be testable without a
window.

Known risks for this architecture:

- **Bevy pre-1.0:** API churn is real; pin `bevy` and the ecosystem crates
  (`bevy_talks`, `bevy_ui_actions`, `bevy_gooey`) to specific minor versions
  and record upgrade tests.
- **UI crate compatibility:** the selected `bevy_gooey` 0.66.0 is built for
  Bevy 0.20. The available `bevy_ui_actions` 0.3.x line targets Bevy 0.19;
  do not add that incompatible line to this workspace. Verify a compatible
  release or use Gooey/Bevy UI for dialogue-box interaction when that slice
  is implemented.
- **Bevy UI for a dialogue-heavy RPG:** the most expensive part of this
  framework for this genre. Mitigation: use `bevy_talks` (dialogue graphs),
  a Bevy 0.20-compatible dialogue interaction crate if available, and
  `bevy_gooey` (focus, skins, gamepad navigation, save-name fields) rather than building UI from
  primitives. If this still dominates cost, evaluate swapping the
  presentation layer while keeping `core` unchanged.
- **FFmpeg binding fragmentation:** `ffmpeg-next` is maintenance-only,
  `rsmpeg` has recent gaps, `ffmpeg-the-third` is a fork-of-fork. Choose
  after verifying the codecs in the shipped `.mov` files.

## Compatibility target

Support Linux x86_64, Windows x86_64, macOS on Apple Silicon and Intel, and
Steam Deck (Linux x86_64 on SteamOS), via Bevy 0.20.1 desktop targets. Use a
640×480 internal resolution rendered to an offscreen target with
letterboxing and integer scaling. Convert source RGB555/RGB565 pixels to
32-bit at load, with an optional 555/565 quantization shader to preserve the
original look. Resample original stereo 16-bit PCM at 22,050 Hz to the
device rate at playback; model the original asynchronous worker/command-queue
semantics behind the `Audio` trait, never inside Combat.

## Domain responsibilities inside the chosen solution

The top-level crates and platform boundary are decided above. The table
below describes domain responsibilities, not recovered original modules;
implementation details and data-format claims remain evidence-led. Device
and operating-system code belongs in `desktop`; game rules and state belong
in `core`.

| Area | Crate boundary | Responsibility | Evidence still needed before detailed implementation |
|---|---|---|---|
| Input, clock, filesystem, rendering, audio, video | `core::ports` traits; `desktop` adapters | Platform-neutral contracts in `core`; Bevy/OS implementations in `desktop` | Trace device lifecycle and resolve media codecs; do not let platform types enter `core` |
| Asset IO | `core` | Read-only manifest/index/container/media readers | Establish payload schemas and compatibility rules |
| World, dialogue, actors, combat, inventory, scripts | `core` | Headless game state and rules | Trace data records, dispatch, state transitions, and unresolved timing |
| Presentation and UI | `desktop` over `core` ports | Rendering, UI composition, interaction widgets | Preserve 640×480 behavior and validate Bevy integration during implementation |
| Persistence | `core` | `.scg` parser/writer and revision migration | Establish field semantics, migration behavior, and safe staged apply |
| Inspection and validation | `tools` | Headless diagnostics reusing `core` | Synthetic fixtures and documented external-root behavior |
| Tests | `crates/core` tests (`cargo test`) | Headless verification without display/window | User-authored or independently reviewed criteria, citing Evidence |

The top-level crate boundaries are selected; detailed parser and gameplay
contracts still follow evidence. Do not assume every lower-case `.db` is a
single database: observed `AM04`, `LV25`, `TX00`, `CH14`, and `VSSF`
signatures differ, and uppercase `.DB` files inspected so far are QuickTime
movies.

Direct Ghidra pseudocode now confirms the reader's 32-byte stride and the key, file selector, offset, logical length, compression selector, and stored length fields; whole-index range checks match all 18 manifest data/media files. All 807 selector-1 records also decode successfully with `lzo1x_decompress_safe`, exactly matching their indexed output sizes. REA Evidence now also records the internal wrapper, refill callback, and LZO1X-style token/back-reference decoder. A read-only index inspector can implement those fields with strict bounds checks and a bounded LZO1X decoder. The final two index words are recorded as `0x351f7a00` and `0x01bf159c`; keep their meanings opaque and every index-to-file reference scoped to the external asset root.

REA Evidence also confirms the registry root lookup and manifest path branches: ordinary entries concatenate with `SourcePath`; `[LOCAL]` and `[OPTION]` use the manifest directory; the parser does not normalize separators. Treat this as static behavior evidence and keep absolute-path, malformed-entry, and buffer-safety questions open.

The loader call sites confirm separate payload readers for `AM04` animation records, `TX00` text blocks, `IL00` item lists, `CH14` character modules, `GV00` global variables, and `LV25` levels. Several fields are relative offsets into their own record, and `CH14` can reference a nested `TX00` resource by key. The manifest also distinguishes ordinary, `[LOCAL]`, and `[OPTION]` files; optional open failures are tolerated, while required-file failures produce a CD prompt/retry path. Keep that required/optional metadata in the external asset catalog and report missing optional content separately from startup-blocking content. Keep the generic index/decompression layer separate from these typed format readers. They should return bounded views into owned decoded buffers; the original engine's mutable pointer rebasing and reference-counted caches need not be copied as implementation techniques.

One combat roster routine uses separate ten-slot ally and enemy lists and filters actors by flags before insertion. Keep roster capacity and admission policy explicit in the combat model while tracing other entry paths; the meanings of its flag bits and record fields are still unknown.

The level loader checks an `LV25` tag, then rebases many 32-bit relative offsets in the loaded level buffer before initializing separate tables; one parser builds Win32 polygon regions from level points and bounds. In portable code, preserve the format's relative-offset model with checked `(offset, length)` slices into an owned buffer. Avoid converting file offsets into unchecked host pointers. Exact table meanings and the simulation update cadence remain open.

Save code has been traced at the section level. The outer stream uses `SCSG`, general revision 1, section IDs 0–4 and 8, and terminal ID 5. Writer/loader pairs establish high-level payloads for global/general state, actors, script instances, scene instances, inventory, and polygon state. The actor loader accepts revisions 7–11; script, scene, inventory, and polygon loaders check revisions 0, 2, 0/1, and 0 respectively. Keep parsing staged: validate the header and each bounded section into temporary state, then apply it only after the complete stream passes validation. The exact field semantics, older-version migrations, malformed-input behavior, slot-3 naming, and autosave triggers are still open, so imported-save compatibility is not yet established.

Static call-site analysis finds a DirectDraw path with 640x480 surfaces, 16-bit RGB555/RGB565 output, windowed/fullscreen setup, surface-to-surface rectangle blits, pixel locking, and lost-surface recovery. One rendering branch waits for flip status; another copies 614,400 bytes, consistent with a 640x480x16-bit frame. DirectSound initializes stereo 16-bit PCM at 22,050 Hz. The audio subsystem also uses a worker thread, pipe-based commands, and a periodic 20 ms multimedia timer. Keep these behind the `Renderer` and `Audio` port traits; model asynchronous audio commands explicitly while preserving ordering and shutdown behavior as further traces clarify them. Do not make the whole game core depend on DirectDraw or DirectSound types.

## Portability approach

1. Keep game rules and state transitions independent of operating-system APIs.
2. Put rendering, audio output, input, timing, and path selection behind small platform interfaces (traits in `core::ports`; adapters in `desktop`).
3. Make asset readers bounded and read-only. Validate lengths, offsets, tags, and version fields before allocating or seeking.
4. Treat original formats as inputs. Do not require users to repack or rewrite their installation to run the preservation build.
5. Preserve visible behavior from supplied documentation as a set of explicit scenarios, but label each scenario as documented, statically confirmed, or runtime verified.
6. Apply the correctness and test strategy below. Fixtures must be synthetic, independently authored, or created by the reimplementation; do not include copyrighted game assets or user saves without explicit authorization.

## Input design proposal — approved 2026-11-18; revised 2026-12-03

This is the approved controls design; implementation status is tracked in the
session handoff.
`core` owns device-independent `GameAction` identifiers and an `Input` port
trait (pressed/held/released actions, movement intent, optional pointer
intent). `desktop` owns physical-device polling, Bevy input and `gilrs`
integration, binding persistence, focus/capture handling, and translation
from keyboard/gamepad/mouse events to logical actions. The adapter emits
actions and movement intent; it never mutates World or Combat state.

Classic means this installation's INI values, initially selected:
`Q/A/Y/W/E/R/T/Z/Z/U/X` in action order. The compiled defaults
`Q/A/Z/W/E/R/T/Y/Y/U/X` are fallback values only when the INI is absent or
unreadable; reset-to-classic restores the INI values when available and uses
the compiled defaults as fallback otherwise. Whether the INI overrides were
deliberate or a recording error remains **Unknown**. The compiled defaults
were directly read at `0x4a43f8` on 2026-11-17 (REA Evidence
`ev_428d7aeeeab488c73e8c99d7e21e01c3157932dbd56559c9bb82cf19ed57da50`;
controls-design context: `ev_ab17eb75ac5d23f9e52b24d90fb9c6b4bb7badf9bcd99af3bc5b6b0cbb21bc62`).

- Keep a **Classic** keyboard profile available and initially selected. The
  original fixed movement bindings remain arrows plus I/J/K/L. Classic
  `[HotKeys]` values are Player1Select Q, Player2Select A, Player3Select Y,
  SkillSelect W, CardSelect E, ItemSelect R, EquipSelect T, FormPartySelect Z,
  RunSelect Z, ExitSelect U, OptionSelect X. In the compiled fallback,
  Player3Select and FormPartySelect are both Y and are context-sensitive in
  the original dispatcher. T/W quick-save/load remain classic shortcuts,
  independent of `[HotKeys]`, and should be remappable in the new
  configuration.
- Store modern remaps in a separate TOML file under the modern operating
  system's user configuration directory, outside the game installation.
  Read the original INI as input/reference; never edit it. Preserve the
  Classic profile even after a remap, and provide a reset-to-classic path.
- Add gamepad bindings and analog movement with an adjustable radial
  deadzone (initial default 0.20, adjustable). Use the standard layout:
  left stick and D-pad for movement; south/A for confirm, east/B for cancel,
  west/X for secondary action, north/Y for tertiary action, LB/RB for
  previous/next target or selection, LT/RT for previous/next party member,
  Start to open the in-game menu, and Back to open party/status. The user
  approved these assignments on 2026-12-03. Analog movement uses the left
  stick X/Y axes. Merge simultaneously held
  keyboard and gamepad actions with logical OR. Combine directional vectors,
  clamp to unit length, and avoid a false release/press when one device
  releases while another still holds the same action. These policies and
  the initial deadzone and standard gamepad layout were approved by the user
  on 2026-11-18; the specific LB/RB, LT/RT and Start/Back assignments were
  approved on 2026-12-03.
- On focus loss, gamepad disconnect, or overlay/modal capture, clear that
  source's held state. On focus regain, require a fresh press before
  re-arming held actions. Route modal UI input through the Bevy UI focus
  layer (`bevy_ui_actions` / `bevy_gooey`) before gameplay actions. Map
  pointer coordinates through the letterboxed 640×480 viewport; pointer
  positions in black bars do not target the game view.
- Expose logical pressed/held/released actions, movement intent, and
  optional pointer intent to `core`. Keep physical key codes, Bevy and
  `gilrs` types, and platform focus details in `desktop`.

Classification if/when implemented: using the installed INI values for
Classic preserves this installation's recorded behavior; the fallback uses
compiled defaults when the INI is absent or unreadable. Configurable remapping
and gamepad support are **Intended** new capabilities, not bug fixes. No
implemented divergence entry is made until behavior is implemented.
Implementation should log configurability, default profile, and
user-approved acceptance criteria then.

## Correctness and test strategy

Use test-driven development as the project's correctness strategy, with the method matched to how well the behavior is understood:

- **Discovery:** immediately after an REA-established format fact, write a
  characterization test against an independently authored synthetic fixture
  (test-after-discovery). Acceptance criteria are authored or independently
  reviewed by the user. Tests help verify an interpretation; they are not
  REA Evidence. Cite the establishing REA Evidence ID or recorded runtime
  baseline in a test comment or name.
- **Known-spec logic:** use classic red-green-refactor TDD: define the expected behavior, add a failing test, implement the smallest change, and refactor while the tests remain green.
- **Save compatibility:** use snapshot/approval tests for user-approved
  expected save representations plus round-trip tests. Use the `insta`
  crate for snapshot/approval artifacts and hand-rolled round-trip checks
  on synthetic fixtures. Keep original saves outside source control; use
  synthetic or reimplementation-generated fixtures unless a specific save
  has been explicitly approved for analysis. Approval artifacts are
  verification references, not REA Evidence.
- **Parsers:** use `proptest` (or `quickcheck`) property-based tests over
  synthetic inputs to exercise bounds, invariants, malformed values, and
  round-trip invariants where the format is understood. Do not treat
  generated tests as evidence that the original game behaves the same way.
- **Timing:** put a virtual clock behind the `Clock` port trait so combat
  timing can be tested without real waits or a display.
- **Mutation testing (optional, once parsers stabilize):** `cargo-mutants`
  to check that the tests actually constrain behavior, not just execute it.

The LLM writes implementations. The user authors or independently reviews
acceptance criteria. Do not accept tests and their implementation produced
from the same prompt; LLM-written tests that merely mirror LLM-written code
are not verification. Test runs verify accepted criteria and cite supporting
Evidence IDs, but tests and test results never receive or substitute for REA
Evidence IDs. Record runtime observations through REA when they are needed as
Evidence. Fixtures are synthetic or independently authored: no real game
bytes, decoded payloads, or user saves in the repository. Runtime
observations, if used, are recorded separately with hashes and structural
assertions only.

## Decisions still open

- FFmpeg playback backend: verify codecs in shipped `.mov` files before
  choosing among `ffmpeg-next`, `rsmpeg`, `ffmpeg-the-third`, or a
  platform-native backend behind the `VideoPlayer` trait.
- Bevy 0.20.1 and Gooey 0.66.0 are pinned and compile on the local Linux
  target. Verify the new pin on Windows and macOS native CI runners. Confirm
  Bevy 0.20-compatible versions of `bevy_talks` and `bevy_ui_actions` before
  wiring those dialogue integrations; keep all Bevy-dependent UI code in
  `desktop`.
- Steam Deck has known rough edges with audio-device change detection and
  occasional lag on native Linux builds. Keep any resulting handling in
  `desktop` `Input`/`Audio` adapters or other platform code, never `core`.
- Which files are required versus optional: determine from file-open and resource-loading paths, not folder presence alone.
- The last two `septerra.idx` words and the payload schemas for level, text, sound, and animation records remain unknown.
- Save compatibility and migration: high-level section shapes are known, but field semantics, slot-3 path behavior, and autosave triggers remain to be traced before supporting imported saves.
- Exact gameplay update order, simulation timing, and RNG: trace or observe the original before claiming behavioral equivalence.

## Recommended next work

REA MCP 6.8.0, Ghidra 12.1.4, and configured Java 21.0.13 are available. The save read-failure/revision paths, manifest path/malformed-input edge cases, combat pause candidates, and keyboard input path have been traced through REA and documented in [code and format findings](reverse-engineering/code-and-format-findings.md). The latest target session closed cleanly with `open=false`, `cleanup_pending=false`. The combat pause cause remains Unknown; the input path is mapped statically. The 59-record bundle is indexed in the Evidence manifest.

1. Review and approve the proposed `Input` semantics, especially the
   0.20 radial-deadzone starting default, action merging, focus/capture rules,
   and remappability of T/W quick-save/load.
2. Correlate the candidate animation/state wait with the reported post-attack
   pause using a read-only runtime baseline if it can avoid installation
   changes and saves; otherwise continue static tracing. Do not change combat
   timing until classified.
3. Verify codecs in shipped `.mov` files before committing to a specific
   FFmpeg binding or a platform-native `VideoPlayer` backend.
