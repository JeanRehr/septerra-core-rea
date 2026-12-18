## 2026-12-18 — gamepad input, Gooey modal, and Bevy upgrade

Two tasks were completed in handoff order, both handoff-recommended: wire
gamepad events into the desktop input adapter, then route modal input through
a focus-managed UI. Gamepad button, axis, and connection events now map to the
approved controls, including stick/D-pad movement and focus/disconnect
clearing. A Gooey pause dialog opens by Escape in the non-movie shell or the
approved Start action; Resume and Cancel close it. Modal capture clears
gameplay input and gates movie controls. The user approved Bevy 0.20.1 and
Gooey 0.66.0 after review of the UI crate compatibility constraints.

`cargo check --locked -p desktop`, `cargo test --locked -p desktop` (11
passed), `cargo fmt --all -- --check`, and `git diff --check` passed. Tests
use synthetic inputs. Physical controller behavior, interactive UI runtime,
and cross-platform CI after the upgrade remain unverified. No new REA Evidence
IDs were created; the implemented modern remapping/gamepad/modal behavior is
the Intended divergence recorded in the handoff with its existing input
Evidence references.

Changed source and docs are durable in the workspace. `Cargo.lock` SHA-256:
`19f50c454888593f4fba25c7ccaf48a94124b2969a23e83da40c3c34ab7c01de`.
Build output is ignored under workspace `target/` and regenerable; the
temporary synthetic TOML test file was removed. No required volatile artifact
remains. REA 6.9.0 reported no open target and no pending cleanup; no target
was opened. The installed executable was hashed read-only and matched its
recorded identity, but was not run. Nothing was written to the install, no
assets were copied or extracted, and no user saves were read, created, or
modified. The preceding 2026-12-18 CI/REA record remains below once.

## 2026-12-18 — native CI and REA session-check handoff update

One user-directed documentation task was completed: audit the handoff against
recent CI commits, the user-reported GitHub Actions result, the approved input
criteria, and current REA/Ghidra status. Recent commits add native Linux
x86_64, Windows x86_64 MSVC, macOS arm64, and macOS x86_64 jobs. Each builds
the desktop crate and probes FFmpeg with a synthetic clip. The user reports
all jobs are green; Actions logs were not independently queried or retained in
this session. This is not REA Evidence. The CI checkpoint is complete, while
Steam Deck device behavior remains unverified; no runner changes are
currently planned.

The input criteria are approved and explicitly cover focus/modal capture and
routing modal UI input through the UI focus layer. The implementation path is
documented in `docs/preservation-architecture.md`, so gamepad capture and
modal focus routing are implementation work rather than missing user
decisions.

REA `binary_session(refresh_candidates=true)` responded with REA 6.9.0,
`open=false`, `cleanup_pending=false`, and Ghidra available. No target was
opened, no Evidence IDs or divergences were created, and no tests were run.
Ghidra 12.1.4 and shell Java 27.0.1.1 were checked locally; configured REA
Java was not rechecked. The status response is ephemeral and re-derivable
with `binary_session`; no required volatile artifact remains. No project
source or test files changed. The install was not accessed or modified, no
assets were copied or extracted, and no user saves were read, created, or
modified.

## 2026-12-17 — FFmpeg portability blocker and Bevy keyboard wiring

First-light was complete. The exact handoff recommendations were audited
against the current handoff and session log. FFmpeg portability was selected
first (handoff-recommended); the subsequent desktop input wiring item was
selected second (handoff-recommended). The older input-approval and codec
discovery recommendations were already completed, and combat pause remains a
conditionally deferred item because no combat state machine exists.

Task 1 remains blocked. `cargo build -p desktop` compiled and linked on Linux
x86_64 with the host FFmpeg 9.1 libraries; this is the Steam Deck target
triple, not a Steam Deck runtime check. `cargo check` for
`x86_64-pc-windows-gnu` and `x86_64-apple-darwin` failed because the Rust
targets (their `core`/`std` libraries) are not installed. Only
`x86_64-unknown-linux-gnu` is installed. MinGW, Windows FFmpeg libraries, and
the macOS SDK/FFmpeg libraries are unavailable. Do not repeat these checks
until prerequisites change. No backend change was made.

Task 2 reached the bounded keyboard-input checkpoint. Bevy keyboard and
window-focus messages now feed `DesktopInputAdapter`; the app initializes its
Classic profile from the explicit install root and retains its latest logical
`InputFrame`. Gilrs/gamepad capture and modal UI focus remain open.
`cargo check -p desktop`, `cargo build -p desktop`,
`cargo fmt --all -- --check`, and `git diff --check` passed. No project tests
or runtime input checks were run. No REA Evidence IDs or divergences were
created.

The source is durable at `crates/desktop/src/main.rs` (SHA-256
`9d9a2f8724cda3629900b0785708bd2217b3b87d26a7b060f460aeff16e98860`). Build
output under ignored workspace `target/` is regenerable from `Cargo.lock`;
cross-target dependency downloads in the external Cargo cache are likewise
regenerable. No temporary artifact or new Evidence bundle was created.

REA 6.9.0 reported `open=false`, `cleanup_pending=false`, and Ghidra available;
no target was opened. Ghidra 12.1.4 is installed. Shell Java is OpenJDK
27.0.1.1; configured REA Java 21.0.13.1 was reported by the prior provider
check and not rechecked this turn. Cargo and rustc are 1.99.0. The installed
executable was hashed read-only and matched its recorded identity; the game
was not run. No assets were copied or extracted, the install was not written,
and no user saves were read, created, or modified.

## 2026-12-17 — desktop boot and integrated movie playback

First-light was already complete. The first two items in the handoff's
Recommended next work section were selected in order; both were user-directed.
The desktop placeholder was replaced with a Bevy app using a 640×480
presentation surface and an explicit external `--root`. Its read-only run
against the install reported 19 manifest entries, 6,928 index records, and
keys `0x00000065`–`0x67814061`.

The core `VideoPlayer` port and a desktop `ffmpeg-next` 9.1 adapter were
implemented. The host compatibility spike compiled against FFmpeg 9.1. M1.DB
played with audio and visible video; the user confirmed pause, seek, and quit
controls and confirmed the corrected video presentation. Cross-platform FFmpeg
linking and integrated playback of other titles remain unverified.
`cargo check -p desktop` and `git diff --check` passed. No project tests were
run. No new REA Evidence IDs or divergences were created.

The source changes are durable in `Cargo.toml`, `Cargo.lock`,
`crates/core/src/{assets.rs,lib.rs,ports.rs}`, and `crates/desktop/`. Cargo
build output is under ignored, workspace-local `target/` and is regenerable.
Runtime console output was not retained and can be re-derived with the
closeout commands. REA reported `open=false`, `cleanup_pending=false`; Ghidra
12.1.4 was available and no target was opened. Shell Java was OpenJDK 27.0.1;
configured REA Java 21.0.13.1 was available; Rust/Cargo 1.99.0 were not
revalidated.
No original executable was run, no assets were copied or extracted, nothing
was written to the install, and no user saves were read, created, or modified.

# Session log

## 2026-12-17 — FFmpeg seeking and combat-pause deferral

First-light was already complete. The first two unfinished items in the
handoff's exact Recommended next work list were selected in order; both were
handoff-recommended. Task 1 continued movie-backend evaluation through FFmpeg
9.1. Its decoder list includes `svq1` and `adpcm_ima_qt`; a read-only `-ss 5
-t 2` seek/decode pass completed with exit status 0 for all 13 indexed movies.
Interactive FFplay keyboard seeking could not be verified: the sandbox could
not connect to its X11 display, and the escalated attempt returned no captured
status or playback log. Task 1 remains blocked before its full checkpoint.
Task 2 confirmed that combat-pause runtime observation remains deferred until
the reimplementation has a suitable combat state machine; none exists under
`crates/core/src`. No original-game runtime observation or combat change was
made. The pause remains Unknown. No new REA Evidence IDs or divergences were
created.

The FFmpeg result and re-derivation commands are durable in
`docs/reverse-engineering/movie-backend-evaluation.md` (SHA-256
`df60028dc89a050106ec5b5c4dfa23af66354852210f5f14de0211e6887a26d6`). FFmpeg
console output was not retained and can be re-derived there. The interactive
attempt produced no captured log; it is explicitly unverified and has a
re-derivation plan in that document. No other volatile artifact remains at
risk.

REA 6.9.0 reported `open=false`, `cleanup_pending=false`, and Ghidra available.
No target was opened. Ghidra 12.1.4 is installed; shell Java is OpenJDK 27.0.1,
and configured REA Java 21.0.13.0.3 was not revalidated. The installed
executable hash matches its recorded identity. The five install-context facts
remain in the handoff. FFmpeg read installed movies directly; no game
executable was run, no movies were copied or extracted, nothing was written
to the install, and no user saves were read, created, or modified. No project
tests were run. The previous 2026-12-03 movie-presentation record was already
present below and was not duplicated.

## 2026-12-03 — FFplay movie presentation and seek checkpoint

First-light was already complete. The combat-pause deferral checkpoint had
been completed in the preceding session and was not selected again; the
workspace still has no combat state machine suitable for runtime comparison.
The sole unfinished item in the handoff's exact Recommended next work list
was handoff-recommended movie presentation, A/V synchronization, and seeking
through FFmpeg. FFplay n9.0.2 opened one installed movie read-only at a
five-second offset, played a three-second segment through SDL video/audio,
and exited 0. Its status showed both queues active and the A/V clock
difference settling within approximately 70 ms of zero. FFprobe read stream
metadata for all 13 installed movies. This is a representative player smoke
check; interactive keyboard seeking, all-title presentation, game-loop
handoff, and Rust binding/backend compatibility remain unverified. No REA
Evidence IDs or divergences were created.

The structural result and re-derivation command are durable in
`docs/reverse-engineering/movie-backend-evaluation.md` (SHA-256
`a7a5690507160e3ca9b7eabd3517d8e3f0909d60ac115fee61c802bc6a97eea`). FFplay's
full console output was not retained and can be re-derived with the documented
command; REA's live status output was not persisted and can be queried again.
REA 6.9.0 reported `open=false`, `cleanup_pending=false`, and Ghidra available.
Ghidra's launcher path was present but not run; shell Java was OpenJDK 27.0.1.
FFprobe and FFplay read installed movie files directly. No game executable was
run, no assets were copied or extracted, nothing was written to the install,
and no user saves were read, created, or modified. No project tests were run.

## 2026-12-03 — combat defer checkpoint and FFmpeg movie decode

Both selected tasks were handoff-recommended, in listed order. Task 1
confirmed the combat-pause runtime comparison must remain deferred: no combat
state machine exists under `crates/core/src`, so there is no reimplementation
state to compare. No combat behavior was changed. Task 2 ran FFmpeg n9.0.2
against all 13 installed movie files, decoding both streams from each to null
output with exit status 0. This verifies demuxing and decoding, not frame/audio
presentation, synchronization, seeking, game-loop playback, or Rust binding
compatibility. No new REA Evidence IDs or divergences were created.

The decode result and re-derivation command are durable in
`docs/reverse-engineering/movie-backend-evaluation.md` (SHA-256
`8b1169dc51d960feb30533ecc6551a00f524d8b0b5f91f01919c8a4eebee9eaf`). FFmpeg
console output was not retained and can be re-derived with that command. No
other volatile artifact remains at risk. REA 6.9.0 reported no open target,
clean cleanup, and Ghidra available. No target was opened. The standalone
Ghidra launcher version probe attempted to create a user-home config directory
and failed; the REA provider remained available. The executable was hashed
read-only and matched its recorded identity. FFmpeg read the installed movie
files directly; no assets were copied or extracted. Nothing was written to
the installation, and no user saves were read, created, or modified. No tests
or original-game runtime observation were performed.

## 2026-12-03 — Input implementation and combat-pause deferral

Task 1 was handoff-recommended: implement Input using the reviewed criteria.
The user resolved the open controller assignments before implementation:
LB/RB cycle targets or selections, LT/RT cycle party members, Start opens the
in-game menu, and Back opens party/status. Core now provides logical action
edges and source merging, focus/modal capture behavior, movement aggregation
and radial deadzone processing, and 640x480 pointer mapping. Desktop owns the
Classic profile/INI fallback, fixed T/W shortcuts, the approved gamepad
bindings, remappable active profiles, and TOML config persistence. The
normalized event adapter is not yet wired to physical Bevy/gilrs polling or
the Bevy UI focus layer. The user-approved mapping is recorded in
`docs/input-acceptance-criteria.md` and `docs/preservation-architecture.md`.

`cargo test --workspace --offline` passed 9 desktop tests and 17 core tests;
the tools and doc-test targets also completed. Tests use synthetic inputs and
configuration and are verification, not REA Evidence. No new Evidence IDs
or Divergences were introduced. Task 2 was handoff-recommended: defer
combat-pause observation until a suitable combat state machine exists. It
remains deferred/infeasible because no such model exists in the workspace.
No alternate task was selected.

The Input implementation is durable in workspace files. SHA-256:
`crates/core/src/input.rs`
`cd93598109ccb46cf13d4a22801ada266c087a054e076f048df17fa50317cffd`;
`crates/desktop/src/input.rs`
`c3ec69e3518ed7c3cd4ab3e3091828141a27637c2d7957e5707ebfd896f5054b`;
`docs/input-acceptance-criteria.md`
`7de84c71f941e9b69e21b874768d12031cdc59a8079adaa8b7673605ca4ba7e4`;
`docs/preservation-architecture.md`
`a50e21e5dc235e6873e5a0de03e3fa017b93df7645f1d27c75c170d407d0965e`;
`Cargo.lock`
`9e59914ecb36877dd3b7729e7b0d6c8e02a2813ff7687a5597bcc06486ca704c`.
Build output is under ignored, regenerable `target/`; the synthetic TOML
test file was removed. No other volatile artifact remains at risk.

REA 6.9.0 reports no open target and no pending cleanup; Ghidra 12.1.4 is
available. Shell Java is 27.0.1; configured REA Java 21.0.13.0.3 was not
revalidated during this session. The installed executable was hashed
read-only and matches its recorded identity, but was not opened through REA
or run. Nothing was written to the install, no assets were copied, and no
user saves were read, created, or modified. Tests touched no install data or
saves. The prior HotKeys fallback completion record follows below.

## 2026-12-03 — HotKeys fallback and Input blocker

Task 1 was handoff-recommended: re-check the HotKeys fallback through REA.
REA/Ghidra 12.1.4 opened the verified x86 executable read-only (SHA-256
`dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a`) and
reproduced `FUN_00442bf0`. Each initialized HotKeys global is passed as the
`GetPrivateProfileStringA` fallback; the first returned character is
uppercased and stored. The fallback character bytes remain supported by
existing Evidence `ev_428d7aeeeab488c73e8c99d7e21e01c3157932dbd56559c9bb82cf19ed57da50`;
that identical read was not repeated. New Evidence
`ev_f9746ff0947c30b579f220526246d76e2d78932dc98a16c0f32f0cc1873ef7f2`
records the loader trace. The installed INI values are user-reported
filesystem observations, not REA Evidence. The loader behavior is clear,
but the reason those values differ from the compiled defaults remains
Unknown. The INI was not read or modified.

Task 2 was handoff-recommended: implement Input using the reviewed criteria.
It was selected but blocked before implementation because the exact trigger
and Start/Back action assignments remain a user decision. No Input code or
tests were added.

The one-record Evidence bundle is durable at
`runtime-data/evidence/septerra-rea-session-20261203-hotkeys-recheck.evidence.json`
(7,626 bytes; SHA-256
`02a5c2cd1cef8f73f446639d8a4522b1af8929a06069894daceb6de248905bb5`) and is
indexed in `docs/reverse-engineering/evidence-manifest.md`. REA 6.9.0 closed
with `open=false`, `cleanup_pending=false`; configured Java was 21.0.13.0.3.
No other volatile artifact remains at risk.

No tests were run and no Divergences were introduced. Only the executable
was read through REA; nothing was written to the install, no game assets
were copied, and no user saves were read, created, or modified. The original
game was not run. The five install-context observations were already present
in the handoff and remain unchanged.

## 2026-12-02 — combat state trace and movie codec recheck

The user accepted two completed tasks after a task-selection clarification;
they are recorded as user-directed. Task 1 continued static tracing of the
combat state-path candidate. REA/Ghidra inspected `FUN_0042ad30`,
`FUN_0042eb30`, `FUN_0042ee90`, and callers of `FUN_0042ad30`. One branch
schedules actor events through `FUN_00428c50` using
`(actor_counter - 2) * 0xfa`. The state-byte semantics, clock-unit
conversion, relation to the reported post-attack pause, and elapsed time
remain unknown. Classification remains Unknown; no runtime baseline or
timing change was made. Evidence IDs:
`ev_6336dfab588b857a05ad35ad8123f1282339667c516aa0357f9fe52b13e84760`,
`ev_4e67a9ace43d91bd90748c1a5c712490d61da2c57987db18e1a10c3e874e9c7f`,
`ev_9d74b100e8abfa7c1ef11bd069b4ebc037976dccb04c5b67359c55e82c8cfa2d`,
and `ev_4e56e6d7e8969d93805e94d9abfd74d26494dd45e7d3a18837832a3276b00af4`.

Task 2 re-read metadata from all 13 indexed movie files using FFprobe n9.0.2
and checked the current FFmpeg n9.0.2 decoder listing. Each file reported
SVQ1 video (`SVQ1`, 320 pixels wide, 15 fps) and stereo QuickTime IMA ADPCM
audio (`ima4`, 44,100 Hz); both decoder entries are available. This did not
test frame decoding/playback or select a Rust binding/backend. The updated
summary is durable in `docs/reverse-engineering/movie-backend-evaluation.md`.

The four-record REA Evidence bundle is durable at
`runtime-data/evidence/septerra-rea-session-20261202-combat-followup.evidence.json`
(34,214 bytes; SHA-256
`d82991509191c49b5c10396a9ba1b2643aaeb80ce20663ba0fcf3c0c08358e51`) and
indexed in `docs/reverse-engineering/evidence-manifest.md`. The combat note
is in `docs/reverse-engineering/code-and-format-findings.md`. FFprobe and
FFmpeg console output was not persisted; the metadata and decoder checks
are re-derivable from the external installation with the documented
metadata-only commands. The ephemeral Ghidra database was closed; REA reports
`open=false`, `cleanup_pending=false`. No other volatile artifact remains
at risk.

No tests were run and no Divergences were introduced. The executable and
movie metadata were read only; nothing was written to the install, no assets
were copied, and no user saves were read, created, or modified. The original
game was not run. The five install-context facts were already recorded in
the handoff and remain unchanged.

## 2026-11-28 — Input acceptance criteria and HotKeys read

Two tasks were selected from `session-handoff.md` Recommended next work:
the HotKeys fallback re-check and independent review of Input acceptance
criteria. The current user prompt explicitly said not to act on the HotKeys
re-check this session. It was nevertheless selected and performed; this was
a task-selection/process deviation. The read-only REA/Ghidra read at
`0x4a43f8` returned 12 bytes, `QAZWERTYYUX1`, matching the existing
observation. It did not inspect or modify the INI and did not resolve its
intent. REA reused Evidence ID
`ev_428d7aeeeab488c73e8c99d7e21e01c3157932dbd56559c9bb82cf19ed57da50`;
no new Evidence ID was created.

The Input acceptance criteria were independently reviewed and approved by
the user on 2026-11-28. They are recorded in
`docs/input-acceptance-criteria.md`; no Input behavior or tests were
implemented. Exact trigger and Start/Back action assignments remain open.
The five install-context facts supplied for the session were already in the
handoff and were left intact.

The REA export is durable at
`runtime-data/evidence/septerra-rea-session-20261128-hotkeys-recheck.evidence.json`
(1 record, 4,777 bytes; SHA-256
`b2eb262a99b7fcfb792f86ae1e90e6cdb3243e0694bb3dce27518e93830daf9f`),
byte-identical to the 2026-11-17 export. The criteria document SHA-256 is
`b25a122fd50463302254b1ecfa6f3a2cbfe5cb39fbcc721de8ac829d6b3b10fd`.
REA 6.9.0 opened the verified x86 target with Ghidra 12.1.4 and configured
Java 21.0.13.0.3; it closed with `open=false`, `cleanup_pending=false`.
The direct shell Ghidra version probe could not create a user config
directory in the sandbox, but REA provider checks and target analysis
succeeded. Its console output was not persisted and can be re-derived via
REA provider diagnostics. No other volatile artifact remains at risk.

No tests were run. The install and executable were read only; no game
assets were copied, no user saves were read/created/modified, and the
original executable was not run. No game behavior divergence was
introduced.

## 2026-11-19 — combat trace and movie decoder availability

Two tasks were completed from the older recommendation list in
`preservation-architecture.md`, rather than the next two items in
`session-handoff.md`; this selection-order deviation is recorded. Task 1
continued static analysis of the combat scheduling candidate. REA inspected
`FUN_00428c50` and helper `FUN_00439b40`; the trace did not establish the
reported pause's cause or duration. Classification remains Unknown and no
timing change was made. Evidence IDs:
`ev_ad039d629e674b1b5a538f21b048367f8042e1d0ec668e27483d8c9dcddd12c3`,
`ev_271ca86904263fbe7efa3bc07006e973c93ffb59cedbad3c61bb33724f2b9e3e`,
`ev_e5366a68205f5ccc4e09a69ac53d21e01c8722126d9602be6427bd53cb4631ab`,
and `ev_0dec7d921a2caa913ca6ebbbdada05019129be9a5a2efb66a48921830927021d`.

Task 2 checked installed FFmpeg 9.0.2 decoder registration and found
`svq1` and `adpcm_ima_qt`. This establishes decoder availability only; no
movie playback test or Rust backend choice was made. The report is durable at
`docs/reverse-engineering/movie-backend-evaluation.md`, SHA-256
`fa29f60d5bc7995f5264519e0dbccca48385cbe7d57c6b421c546979062aa4e7`.

The REA bundle is durable at
`runtime-data/evidence/septerra-rea-session-20261119-combat-pause.evidence.json`
(4 records, 291,666 bytes; SHA-256
`941c0affbea9566df2f88d5f4ebae93aefecd7acd0a170cd6914ec660bdc158b`), and
the Evidence IDs are indexed in `evidence-manifest.md`. The bundle contains
the complete analysis/view records. REA closed cleanly (`open=false`,
`cleanup_pending=false`); Ghidra 12.1.4 and configured Java 21.0.13 were
available. The executable hash matched its recorded SHA-256. Rust/Cargo are
1.99.0 and shell Java is 27.0.1. FFmpeg console output is re-derivable; no
volatile artifact remains at risk.

No tests were run and no Divergences were introduced. The installation and
executable were read only; no assets were copied, no saves were read,
created, or modified, and the original game was not run. At the user's
direction, the handoff-recommended HotKeys fallback re-check and Input
acceptance criteria are deferred to the next session.

## 2026-11-18 — Input policy review and movie metadata

Task 1 was the handoff-recommended Input design review. The user approved the
proposal with two edits: selecting compiled defaults for the Classic profile
is an Intended divergence from this install's INI behavior, and the direct
initialized-byte Evidence ID is cited. No controls behavior or acceptance
tests were implemented. The installed INI intent versus a possible recording
error remains unresolved; a backlog item requests an executable-fallback
re-check through REA. Existing Evidence `ev_428d7aeeeab488c73e8c99d7e21e01c3157932dbd56559c9bb82cf19ed57da50`
is durable; no new REA Evidence was created.

Task 2 inspected metadata for all 13 indexed movie files using read-only
FFprobe n9.0.2. All were recognized as QuickTime-family containers with
SVQ1 video (320x192 or 320x240 at 15 fps) and stereo IMA4 audio at 44,100 Hz.
This was Recommended next work item 3; item 2, combat pause correlation, was
skipped, a task-selection order deviation. No backend was selected and no
decode/playback test was performed. The metadata report is durable at
`docs/reverse-engineering/movie-metadata-findings.md`, SHA-256
`0d6892e5bf2ddd4a124da2884ae502293559e1509ffb96370461c5b88ff888a0`.
Console output is re-derivable from the external installation; no volatile
artifact remains at risk.

REA 6.9.0 reports `open=false`, `cleanup_pending=false`; Ghidra 12.1.4 and
configured Java 21.0.13 are available. The executable hash matches the
recorded identity. Rust/Cargo are 1.99.0 and shell Java is 27.0.1. The
installation was read only; no movie data was copied or extracted, no saves
were read/created/modified, no tests were run, and the original game was not
run. No implemented divergences were introduced. The approved Input
divergence remains a design decision pending implementation.

## 2026-11-17 — HotKeys resolution and indexed data summaries

Two handoff-recommended tasks were selected and completed. First, REA/Ghidra
12.1.4 read 12 initialized executable bytes at `0x4a43f8`, yielding
`QAZWERTYYUX1` and confirming the executable HotKeys defaults
Q/A/Z/W/E/R/T/Y/Y/U/X. Evidence ID
`ev_428d7aeeeab488c73e8c99d7e21e01c3157932dbd56559c9bb82cf19ed57da50` is
persisted in
`runtime-data/evidence/septerra-rea-session-20261117-hotkeys.evidence.json`.
The shipped INI was read for three entries and overrides Player3/FormParty/Run
to Y/Z/Z. This resolves the executable-vs-INI discrepancy as an override;
whether those values were intentional remains unknown.

Second, `crates/tools/src/main.rs` now prints bounded summaries for up to
three additional selector-3 TX00 records and the indexed selector-6 M2
entry. The inspector reported keys `0x05000002`–`0x05000004` as TX00 and key
`0x02000001` as an uncompressed 13,978,922-byte M2 entry. Payload bytes are
not printed or persisted. Running the inspector against the install also
reconfirmed 19 manifest entries, 6,928 index records, key bounds
`0x00000065` / `0x67814061`, `text.db` size 364,482, and 807 validated
selector-1 records. These are verification observations, not REA Evidence;
payload schemas remain unknown.

REA 6.9.0 ended with `open=false` and `cleanup_pending=false`; the installed
executable hash matched the recorded identity. A standalone Ghidra version
probe could not create the user config directory, but REA opened the target
and completed the byte read. Shell Java is 27.0.1; the configured Java was
not independently verified. Rust/Cargo are 1.99.0. No tests were added or
run. The changed Rust source passed `rustfmt --check`; workspace-wide format
check reports an existing difference in unchanged `crates/core/src/assets.rs`.
`git diff --check` passed.

The Evidence bundle is durable and indexed in `evidence-manifest.md`: 4,777
bytes, SHA-256
`b2eb262a99b7fcfb792f86ae1e90e6cdb3243e0694bb3dce27518e93830daf9f`.
The updated tools source is durable in the workspace; Cargo build output is
under ignored, regenerable `target/`. Console output can be re-derived with
the inspector command. No other volatile artifact remains at risk. The
install was read only; no assets were copied; no user saves were read,
created, or modified; and the original game was not run. No divergence was
introduced. The user approved the review package before these handoff and
log updates.

## 2026-11-17 — first-light acceptance re-verification

Selected one task: first-light acceptance re-verification, user-prioritized
and taken from the handoff's Recommended next work. No second task was
started. The workspace implementation was already present; no source or test
files changed. `cargo test --workspace` passed all 11 core tests, including
synthetic manifest/index checks, LZO fixtures, and lowercase `m2.db` resolving
to uppercase `M2.DB`. The read-only inspector reported 19 manifest entries,
6,928 index records, first/last keys `0x00000065` / `0x67814061`, `text.db`
at 364,482 bytes, TX00 key `0x05000001` at 4,630 bytes, and 807 decoded
selector-1 records. These checks are verification, not REA Evidence; no new
Evidence IDs were created.

Live REA 6.9.0 reported `open=false` and `cleanup_pending=false`; Ghidra
12.1.4 and configured Java 21.0.13 passed provider checks. Shell Java is
OpenJDK 27.0.1 and Rust/Cargo are 1.99.0. The installed executable's
read-only hash matches the recorded SHA-256. No target was opened, no REA
analysis ran, and no Evidence was exported. The inspector read the external
manifest, index, `text.db` metadata, and indexed resource ranges only. The
install was not written, assets were not copied, no user saves were read,
created, or modified, and the original executable was not run.

Durability check: no source or fixture changed. `Cargo.toml`, `Cargo.lock`,
crate manifests, and source remain durable workspace files. Cargo output is
ignored but workspace-local under `target/` and regenerable from the lockfile;
synthetic test directories were cleaned up. Test/inspector output and the REA
status response are re-derivable from the closeout commands and a
`binary_session` status check. No temporary Ghidra artifact or new REA bundle
was created, and no new Evidence ID requires persistence. No divergences were
introduced. The prior completion record remains below.

## 2026-11-17 — first-light acceptance re-verification

Selected one task: the user-directed first-light priority task. No second
task was started. `cargo test --workspace` passed all 11 core tests,
including synthetic manifest/index bounds, synthetic LZO fixtures, and
lowercase `m2.db` resolving to uppercase `M2.DB`. The read-only inspector
reported 19 manifest entries, 6,928 index records, first/last keys
`0x00000065` / `0x67814061`, `text.db` at 364,482 bytes, TX00 key
`0x05000001` at 4,630 bytes, and 807 decoded LZO1X records. Results are
verification, not REA Evidence; no new Evidence IDs were created.

The user approved the pre-handoff review package before this record was
written into the handoff and session log.

REA 6.9.0 reported `open=false` and `cleanup_pending=false`, with Ghidra
available. Its 12.1.4 headless executable was present. The prior direct
version probe failed while trying to create
`~/.config/ghidra/ghidra_12.1.4_PUBLIC`; the directory remains absent.
Configured Java 21.0.13 is from an earlier provider check and was not
independently verified; shell Java is OpenJDK 27.0.1. Rust/Cargo are 1.99.0.
The installed executable hash matches the recorded SHA-256. No target was
opened, no REA analysis ran, and no Evidence was exported. The inspector read
the install manifest, index, `text.db`, and indexed ranges only. Nothing was
written to the install; no assets were copied; no user saves were read,
created, or modified. The original executable was not run.

Durability check: no code or test fixture changed. Source and lockfile remain
in the workspace; Cargo output is under ignored, regenerable `target/` and
the external cache is regenerable from `Cargo.lock`. Synthetic test
directories were removed. Command output is re-derivable using the closeout
commands; no temporary Ghidra artifact or new REA bundle exists. No new
Evidence ID requires persistence or re-derivation. The previous completion
record remains below.

## 2026-11-17 — backlog reprioritized

The user set the next-work order to: resolve the HotKeys discrepancy through
REA; extend first-light reading to additional `text.db` content and the
indexed `m2.db`/on-disk `M2.DB` entry; then inspect movie codecs as a
low-priority static task. Combat-pause runtime observation is deferred until
the reimplementation has a state machine suitable for comparison; static
tracing may continue opportunistically. Planning update only: no code,
tests, install files, assets, or saves were accessed or changed.

## 2026-11-17 — first-light acceptance confirmed

The user confirmed the first-light acceptance criteria in an earlier review.
This records that decision; implementation and verification details are in
the dated task entries above and below. No code, tests, install files, assets,
or saves were changed or accessed in that documentation-only update.

## 2026-11-17 — first-light portable LZO decoder

Selected one task: the first-light portability follow-up from the handoff's
Recommended next work. No second task was started. Replaced the host
`liblzo2` FFI with pinned pure-Rust `lzo` 0.1.4. `cargo test --workspace`
passed all 11 existing core tests. The read-only inspector reported 19
manifest entries, 6,928 index records, first/last keys `0x00000065` /
`0x67814061`, `text.db` size 364,482 bytes, TX00 key `0x05000001` with
4,630 decoded bytes, and 807 decoded selector-1 records. The user-provided
acceptance criteria have not yet been reviewed for this session. Tests and
inspector results are verification, not REA Evidence. No new Evidence IDs
were created.

Only `x86_64-unknown-linux-gnu` is installed, so Windows/macOS builds remain
unverified. REA 6.9.0 reported `open=false`, `cleanup_pending=false`; Ghidra
12.1.4 and configured Java 21.0.13 were available. Shell Java is OpenJDK
27.0.1; Rust/Cargo are 1.99.0. The installed executable hash matches the
recorded SHA-256. The inspector read only from the external install; no files
were written there and no assets copied. No user saves were read, created,
or modified. The original executable was not run. Tests used existing
synthetic fixtures; no test source or fixture was modified.

Durability check: no required artifact remains only in volatile storage and
no temporary or REA Evidence bundle was created. `Cargo.lock`,
`crates/core/Cargo.toml`, and `crates/core/src/assets.rs` are tracked/durable
and have hashes in `docs/session-handoff.md`. `target/` is ignored but
workspace-local and regenerable; the external Cargo crate cache is
regenerable from the lockfile. The previous first-light acceptance
re-verification record remains immediately below this entry.

## 2026-11-17 — first-light acceptance and manifest selector correction

Selected one task: first-light, prioritized directly by the user and listed
in the handoff backlog. No second task was started. Restricted ordinary
manifest selectors to the statically observed supported values 0 and 1 in
`crates/core/src/assets.rs`; added a synthetic characterization test citing
existing REA Evidence `ev_2fb3f39be3ad3e2b0c10cca314c5c6827b35a8a89ad104b689047a1c118cac46`.
No new REA Evidence was generated. `cargo test --workspace` passed all 11
core tests. The read-only inspector against the external install reported 19
manifest entries, 6,928 index records, first/last keys `0x00000065` /
`0x67814061`, `text.db` at 364,482 bytes, a 4,630-byte TX00 record for key
`0x05000001`, and 807 decoded selector-1 records.

REA 6.9.0 was available; `binary_session` reported no open target and clean
cleanup. Ghidra was an available provider candidate; its 12.1.4 headless
executable was present. Shell Java was OpenJDK 27.0.1; REA's configured Java
was not reconfirmed. Rust/Cargo were 1.99.0 and the installed executable hash
matched the recorded SHA-256. The install was read only and not written. No
user saves were read, created, or modified; the original was not run. Test
fixtures were synthetic. Cargo output is under regenerable workspace
`target/`; temporary test directories were removed. No required artifacts
were left in volatile storage. There are no new Evidence IDs to persist or
re-derive.

## 2026-11-17 — first-light checkpoint verification

Selected one task from the user's priority: verify the existing first-light
checkpoint (user-directed; no second task selected). `cargo test --workspace`
passed all 10 core tests, including the synthetic case-insensitive lookup
fixture. The read-only inspector against the external install reported 19
manifest entries, 6,928 index records, first/last keys `0x00000065` /
`0x67814061`, `text.db` at 364,482 bytes, a 4,630-byte TX00 record for key
`0x05000001`, and 807 decoded selector-1 records. No source implementation
changes were made. No REA Evidence IDs were created.

REA MCP tools were not registered in this session; REA version, provider
checks, configured Java, and cleanup state could not be queried. Ghidra's
12.1.4 headless executable was present. Shell Java was OpenJDK 27.0.1; Rust
and Cargo were 1.99.0. The installed `septerra.exe` SHA-256 matched the
recorded value. This is the setup blocker for further REA-dependent work.

The install manifest/index, `text.db`, and indexed ranges were read only; no
install files were written. The original executable was hashed, not run. No
user saves were read, created, or modified. Tests used synthetic fixtures.
No volatile session artifacts were created. `target/` is ignored but durable
under the workspace and regenerable; the Cargo cache is outside the workspace
and regenerable from `Cargo.lock`. No new Evidence IDs require persistence or
re-derivation. Prior completion record: 2026-11-12 first-light implementation
below.

## 2026-11-12 — first-light implementation

Selected first-light from the user priority and the handoff's recommended
work. The Cargo workspace, headless asset readers, case-insensitive file
lookup, and inspection CLI reached a runnable checkpoint. `cargo test
--workspace` passed 10 tests. The read-only inspector reported 19 manifest
entries, 6,928 index records, first/last keys `0x00000065` / `0x67814061`,
`text.db` at 364,482 bytes, the 4,630-byte decoded `TX00` record for key
`0x05000001`, and 807 successful LZO1X decodes.

No REA analysis or runtime observation was performed and no Evidence IDs were
created. The installed game files were read only; nothing in the installation
was written. The executable itself was not run. No saves were read, created,
or modified. Source artifacts are under the workspace root and `crates/`;
Cargo.lock SHA-256 is
`d82767a672b9df1647ddb46c5983e6497c9b5928bf1c35276a0b40bbe0f617e2`.
The LZO binding currently requires host `liblzo2`. `target/` and Cargo's
external crate cache are regenerable; no volatile artifact is required.

## 2026-11-12 — install observation note (before implementation)

The user reported filesystem/log observations, not REA Evidence: the 387-byte
manifest contains only `[LOCAL]` entries (19 after its header), all asset
paths resolve from the manifest parent, and lowercase manifest media names
such as `m2.db` correspond to uppercase disk files such as `M2.DB`. The shipped
INI's Player3/FormParty/Run keys are Y/Z/Z, differing from the recorded
executable fallback Q/A/Z/W/E/R/T/Y/Y/U/X; this remains unresolved and needs
an REA re-check before Input design. Both `savedata/` and `Game/savedata/`
exist, with runtime save root unknown. The original executable is reported to
run under Wine; an earlier crash was a forced close. The handoff recorded
these facts and elevated first-light. No files were opened or modified for
this documentation-only note.

## 2026-11-06 — combat pause and controls analysis

Two tasks were completed. The combat pause follow-up traced
`FUN_00428c50` event scheduling; a branch schedules
`(actor_counter - 2) * 0xfa` clock units. Counter semantics, unit conversion,
connection to the reported pause, and total duration remain unknown. No
timing change or runtime baseline was made. Evidence IDs:
`ev_d0da0bc870c8af66a62521c7e7686aad670a2914afcf4f8cd1be2945dfd30885`,
`ev_1c2ca7af2f383bc7712c4ca5ea90f89164f736735cd7e629677c6f263d98c793`.

The controls design pass traced WndProc events, fixed arrow/I/J/K/L movement,
Shift-only `GetAsyncKeyState` polling, mode-sensitive `[HotKeys]` dispatch,
and T/W quick-save/load paths outside that INI table. The recorded executable
defaults are Q/A/Z/W/E/R/T/Y/Y/U/X; the shipped INI discrepancy was discovered
later. An `Input` design preserving Classic bindings and adding remaps,
gamepad/deadzone support, simultaneous-source handling, focus/capture
recovery, and letterboxed pointer mapping was recorded for user review. No
behavior changed. Evidence IDs:
`ev_ab17eb75ac5d23f9e52b24d90fb9c6b4bb7badf9bcd99af3bc5b6b0cbb21bc62`,
`ev_b9fcb9783ddb38c1538d1c66ad305292cc8be63ce17ec2e46bb881cb77ca796e`,
`ev_fef48aa94d85e0cd45b13b3f7a274a2694d907307bfda8405896f538e4a9ebca`.

The language/framework decision formerly recorded as C# + MonoGame was
superseded on 2026-11-09 by the user's Rust + Bevy decision. Current frozen
decisions are in the handoff. REA opened the executable read-only through
Ghidra 12.1.4 with configured Java 21.0.13; the target hash matched and the
session closed cleanly. The two Evidence bundles are durable under
`runtime-data/evidence/` and indexed in `evidence-manifest.md`. No tests were
run. No game execution, save access, asset copying, or install modification
occurred.
