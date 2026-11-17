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
- The shipped INI sets `Player3Select = Y`, `FormPartySelect = Z`, and
  `RunSelect = Z`; the recorded executable fallback is
  `Q/A/Z/W/E/R/T/Y/Y/U/X`. Whether this is an INI override or a recording
  error remains unresolved. Re-check the fallback through REA before Input
  design; this session did not investigate it.
- Both `savedata/` and `Game/savedata/` exist; runtime save root is unknown.
  Do not resolve this without an approved save-related task.
- The original executable runs under Wine on the user's machine; the earlier
  crash was from a forced close. Read-only runtime observation is permitted
  when it leaves the install unchanged and does not touch saves.

## Current REA/Ghidra/environment state

- Live `binary_session` on 2026-11-17 reports REA `rea-agents` 6.9.0,
  `open=false`, and `cleanup_pending=false`. Ghidra is an available provider
  candidate; this session did not open the target or perform analysis.
- Ghidra 12.1.4 headless executable is present at
  `/home/jeanr/programming/mcp/ghidra/ghidra_12.1.4_PUBLIC/support/analyzeHeadless`.
  Shell Java is OpenJDK 27.0.1; REA's configured Java version was not
  exposed/reconfirmed during this session.
- Rust and Cargo are 1.99.0. The installed `septerra.exe` was hashed
  read-only and matches SHA-256
  `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a`.

## Last session

Date: 2026-11-17. One task selected: **first-light**, prioritized directly by
this session's user instruction and already listed as completed in the
backlog. No second task was started.

1. **First-light checkpoint completed and verified.** Tightened ordinary
   manifest selectors to the statically observed supported values 0 and 1;
   added a synthetic test citing REA Evidence
   `ev_2fb3f39be3ad3e2b0c10cca314c5c6827b35a8a89ad104b689047a1c118cac46`.
   `cargo test --workspace` passed all 11 core tests, including synthetic
   lowercase `m2.db` to uppercase `M2.DB` lookup. The read-only inspector
   reported 19 manifest entries, 6,928 index records, first/last keys
   `0x00000065` / `0x67814061`, `text.db` size 364,482 bytes, TX00 key
   `0x05000001` with 4,630 decoded bytes, and all 807 selector-1 records
   decoded successfully. This selector rule follows existing REA Evidence;
   the tests are verification only, not new Evidence.

Durable implementation paths are `Cargo.toml`, `Cargo.lock`, `crates/core/`,
`crates/tools/`, and `crates/desktop/`. `crates/core/src/assets.rs` SHA-256 is
`37b0d9a7072cdec7736a74b46d328b1d34670f373179f7415b50ff195e61ef4e`;
`Cargo.lock` SHA-256 is
`d82767a672b9df1647ddb46c5983e6497c9b5928bf1c35276a0b40bbe0f617e2`.
The decoder binds the host `liblzo2` safe API; packaging for Windows and
macOS remains unresolved.

REA was available (6.9.0), with Ghidra candidate available, no target open,
and cleanup clear. No REA analysis or new Evidence IDs were produced. The
install manifest, index, `text.db`, and indexed resource ranges were read
only; no install file was written. No user saves were read, created, or
modified. Tests used synthetic fixtures. The original executable was hashed
but not run. No runtime observation was performed.

Persistence check: no required artifact was left only in volatile storage.
No `/tmp` artifact or REA evidence bundle was created. Test temporary
fixture directories were removed by test cleanup. Cargo build output is in
ignored but durable workspace `target/` and can be regenerated by
`cargo test --workspace`; Cargo cache is outside the workspace and
regenerable from the durable lockfile.

## Divergences / intended changes

Each deliberate change from original behavior is recorded here once it has
been classified (see below). Until classified, an issue stays in the backlog,
not here. Rationale must cite Evidence IDs or a recorded baseline; a
"classic vs modern" toggle is preferred where feasible, with the default
stated.

| # | Behavior | Classification | Rationale / evidence | Toggle? | Default | Status |
|---|---|---|---|---|---|---|

No implemented divergences are recorded yet.
The modern-controls proposal is classified **Intended** (classic scheme
preservation plus new remap/gamepad capability) but is not implemented and
therefore is not yet a divergence entry. Its rationale cites the input
Evidence IDs in code-and-format findings and the Evidence manifest.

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
- **Known media/platform risks:** the Rust FFmpeg binding ecosystem is
  fragmented (`ffmpeg-next` is maintenance-only; `rsmpeg` has recent gaps;
  `ffmpeg-the-third` is a fork of a fork). Verify shipped `.mov` codecs
  before choosing among FFmpeg bindings or a platform-native `VideoPlayer`.
  Steam Deck audio-device change detection and native-Linux lag belong in
  `desktop` adapters, never `core`.
- **Current LZO binding:** first-light links to the host `liblzo2` safe API.
  The library was available on the development host; packaging/provisioning
  it for Windows and macOS remains to be designed before those targets build.

## User-prioritized backlog

The user is the source of "better". Session task selection draws from this
list first, then from analysis backlog further down. Items remain user-stated
intent; use their Evidence and classification status below before making any
behavior change.

1. **First-light: runnable tool against the shipped install — completed
   2026-11-17.** The read-only inspector and
   headless workspace are in place; see Last session for current verification.
   No divergence — this is core implementation, not a change from original
   behavior.
2. **Post-attack combat pause (~2–3 s), Unknown.** Runtime observation is now
   possible (original runs under Wine on the user's machine). Suggested
   approach: capture a baseline pause duration from a controlled original
   run before proposing any change; then correlate with the static
   `(actor_counter - 2) * 0xfa` branch. Do not alter combat timing before
   classification. A read-only runtime baseline must not modify the install
   or touch user saves.
3. **Modern controls.** Design produced, awaiting user approval. **Blocked
   on the HotKeys discrepancy** (see Established facts): resolve whether
   the executable fallback is `Q/A/Z/W/E/R/T/Y/Y/U/X` or whether the shipped
   INI's `Q/A/Y/W/E/R/T/Z/Z/U/X` is authoritative. Once resolved, review
   Classic profile retention, simultaneous-source merging, focus/capture
   rules, pointer mapping, T/W remappability, and the proposed 0.20 radial
   deadzone default; user authors or reviews acceptance criteria before
   implementation; classification is Intended for both classic preservation
   and new remap/gamepad capability.
4. *(Reserved)* "Sea of others" — the user has additional QoL/bug items not
   yet itemized. Ask the user to enumerate and prioritize before drawing
   from this list beyond items 1–3.

Analysis backlog retained from the prior handoff, lower priority than the
above but not dropped:

- **Re-check executable HotKeys fallback via REA** to resolve the Y/Z
  discrepancy before Input design approval.
- Resolve save-root uncertainty (`savedata/` vs `Game/savedata/`) before
  save-format work; do not do so during first-light.
- Save-field semantics, actor-record migrations, and rollback after partial
  section reads.
- Manifest/path edge cases beyond the static observations already recorded.
- Resource payload schemas for `LV25`, `TX00`, `AM04`, `CH14`, `IL00`,
  `GV00`, `VSSF`.
- QuickTime codec inspection before committing to an FFmpeg binding or a
  native movie backend.
- Steam Deck audio-device change detection and native-Linux lag are known
  risks; address them only in `desktop` platform/audio adapters if
  encountered.

## Evidence durability

Status: **Prior Evidence bundles are durable; no new REA Evidence was
produced.** Live REA status on 2026-11-17 was `open=false`,
`cleanup_pending=false`; no target was opened.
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
`docs/reverse-engineering/evidence-manifest.md`. This session created no
Evidence bundle. Synthetic test directories were transient under the system
temp directory and removed by test cleanup; no required artifact remains
there. Build outputs are under ignored workspace `target/` and regenerable
with `cargo test --workspace`; Cargo's external crate cache is regenerable
from the durable `Cargo.lock`. There are no new Evidence IDs requiring
re-derivation. The historical 2026-11-05
provider inventory remains at
`docs/reverse-engineering/volatile-artifact-manifest-20261105.tsv` (162
entries; SHA-256
`b0576c670c3fa62657afe5c2d30e9ee3852ef39c763d4862d645875258bcad22`); its
previously observed temporary executable/cache are no longer present and no
current artifact is at risk. If needed, re-derive by reopening the verified
executable through REA after confirming cleanup is clear.

## Blockers, open questions, and limits

- REA was available on 2026-11-17 (version 6.9.0); Ghidra was an available
  provider candidate. No analysis was performed, and configured Java was not
  reconfirmed. No active REA/Ghidra session or cleanup blocker remains.
- **HotKeys discrepancy (open):** shipped INI says
  `Q/A/Y/W/E/R/T/Z/Z/U/X`; recorded executable fallback says
  `Q/A/Z/W/E/R/T/Y/Y/U/X`. Resolve via REA before Input design approval.
- **Save-root uncertainty (open):** both `savedata/` and `Game/savedata/`
  exist; runtime save root unconfirmed. Resolve before save-format work.
- The inspector decoded all 807 selector-1 records to their indexed lengths,
  but this is an external-byte compatibility check, not REA Evidence; payload
  schemas remain uncharacterized. The last two words' meanings remain unknown.
- REA static code views do not establish runtime behavior. Decompiler output
  is not original source; indirect calls and value-flow summaries may be
  incomplete.
- Combat pause remains Unknown: static tracing found a candidate animation
  wait with a data-derived clock-unit branch but did not establish its units,
  causality or duration. Do not change combat timing until classified. A
  read-only runtime baseline is permitted (original runs under Wine on the
  user's machine) provided it does not modify the installation or touch
  saves.
- Remaining technical uncertainty: absolute-path edge cases; malformed
  manifest and compressed-input behavior; save-field semantics and revision
  migrations; runtime save triggers/autosave cadence; resource payload schema
  meanings; runtime input behavior; combat action-completion flow.
- No save file was opened or parsed. Resource-consumer and save-section
  observations are static code paths, not runtime observations.

## Recommended next work

1. Continue first-light with a portability checkpoint for the host `liblzo2`
   dependency; establish provisioning/build behavior for Windows and macOS
   without changing the frozen language, framework, architecture, or targets.
2. Re-check the executable HotKeys fallback through REA before Input design
   approval; keep the shipped INI's Y/Z discrepancy unresolved until then.
3. Correlate the candidate animation/state wait with the reported combat
   pause using read-only runtime observation only if the install remains
   unchanged and saves untouched. Do not change timing before classification.
4. Verify shipped `.mov` codecs before choosing a video backend.

## Boundary and test confirmation

The inspector read `septerra.mft`, `septerra.idx`, `text.db`, and indexed
resource ranges from the external install. It wrote nothing to the install
and copied no assets into the workspace. No user saves were read, created,
or modified. Workspace tests ran against synthetic fixtures and passed; the
original executable was hashed read-only but not run. No runtime observation
or REA analysis was performed in this task. The install boundary and save
boundary were respected.
