# Septerra Core — Source Reimplementation

A source-based reimplementation of *Septerra Core: Legacy of the Creator* that
runs on modern platforms, with deliberate, logged improvements over the original
rather than accidental ones. Faithfulness is the default; every divergence is
classified and justified before it becomes code.

The installed game is treated as **read-only evidence** for reverse engineering.
No game binaries, assets, or saves are committed to this repository. All game
behavior claims are anchored to recorded REA Evidence IDs, not to decompiler
output pasted into issues or comments.

## Status

- **Phase:** foundation implementation and cross-platform validation. The
  workspace, asset readers, inspection tool, desktop shell, and FFmpeg movie
  path exist; the game itself is not yet reimplemented.
- **Target executable:** `septerra.exe`, SHA-256
  `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a`
  (native x86 PE, DirectDraw / DirectSound / WinMM, no managed runtime).
- **Language/framework:** Rust + Bevy 0.20.1, Gooey 0.66.0, Cargo workspace,
  ports-and-adapters with a headless `core`.
- **Input status:** approved keyboard/gamepad mappings, controller event
  wiring, and a Gooey modal focus path are implemented in `desktop`; physical
  controller behavior and interactive UI runtime remain unverified.
- **Open user-prioritized items:** the reported post-attack combat pause
  (classification Unknown; runtime comparison deferred until a combat state
  machine exists).

## What this repository is

- A **reverse-engineering notebook** (`docs/reverse-engineering/`) with an
  indexed Evidence manifest, format findings, and open questions.
- An **architecture plan and implementation** (`docs/preservation-architecture.md`
  and `crates/`) covering ports, crate boundaries, compatibility targets, and
  the test strategy.
- A **session ledger** (`docs/session-handoff.md`, `docs/session-log.md`)
  recording what was traced, what Evidence was produced, and what remains
  unknown.

## What this repository is not

- Not a decompilation dump. Direct Ghidra output is supplementary and is only
  treated as evidence once REA has recorded an Evidence ID.
- Not a home for game data. `.db`, `.DB`, `.idx`, `.mft`, `.scg`, `.jpg`,
  `.png`, `.gif`, `.mp3`, QuickTime movies, and DirectX/Wine-prefix files
  stay outside the workspace.
- Not a port of the shipped binary. The goal is a clean source implementation
  driven by evidence, not a re-bundling of the original.

## Preserving the original

- The Steam installation under `/data/SteamLibrary/steamapps/common/Septerra
  Core/` is not modified, executed for baseline observation without
  justification, or used as test data.
- User saves are never read, created, or modified without an explicit,
  approved need. Save analysis uses synthetic or reimplementation-generated
  fixtures.
- `.gitignore` excludes `/assets/`, `/original-install/`, `/runtime-data/`,
  `/savedata/`, and `*.scg` as defense in depth. That is a safety net, not a
  substitute for keeping real data outside the repo.

## Development model

This project is **heavily AI-assisted**, so the process is deliberately rigid
about what counts as evidence:

- **The LLM writes implementations and analysis notes.**
- **The user authors or independently reviews acceptance criteria.** Tests
  and implementations produced from the same prompt are not accepted as
  verification.
- **Tests verify behavior; tests are not Evidence.** A test cites the
  establishing REA Evidence ID or recorded baseline in a comment or name.
- **REA Evidence is durable and indexed.** Every code-level finding cites an
  Evidence ID from `docs/reverse-engineering/evidence-manifest.md`; the raw
  bundles live under the git-ignored `runtime-data/evidence/`.
- **Known-unknowns stay known-unknowns.** Combat timing, most payload field
  meanings, and save migrations are explicitly classified, not guessed at.

The correctness strategy is TDD with Rust tooling: `cargo test`,
`proptest` for parser invariants, `insta` for approval snapshots, a virtual
`Clock` port for timing, and optional `cargo-mutants` once parsers stabilize.

## Architecture

Cargo workspace with a hard boundary between platform and game logic:

```
crates/
  core/      # headless file, manifest, index, asset, and input logic
  desktop/   # Bevy app shell and FFmpeg movie playback
  tools/     # headless install inspection; depends on core only
```

`core` currently reads the manifest, 32-byte index, and indexed records, with
LZO1X decoding and normalized input types. Game systems such as world,
combat, dialogue, actors, inventory, scripts, and save handling remain planned.
The port traits define the boundary between headless logic and platform code.

`desktop` is the only crate that uses Bevy or FFmpeg. It currently provides a
fixed 640×480 window, keyboard input handling, and FFmpeg-backed movie video
and audio playback. Game rendering and gameplay systems are not implemented
yet.

Compatibility target: Linux x86_64, Windows x86_64, macOS Apple Silicon and
Intel, and Steam Deck. Internal resolution 640×480; source RGB555/RGB565 is
converted at load with an optional quantization shader.

## Divergences from the original

Every deliberate change is classified before it is implemented:

- **Bug** — clearly wrong or unsafe: crash, lost input, broken state.
- **Intended** — original pacing or feel; enhancement, not a fix.
- **Hardware-dependent** — fixed sleeps, CPU-speed or resolution assumptions.
- **Unknown** — needs a baseline or more tracing before any change.

The divergence log lives in `docs/session-handoff.md`. Nothing is recorded
there until behavior actually changes. A "classic vs modern" toggle is
preferred wherever feasible, with the default stated.

## Repository layout

```
docs/
  preservation-architecture.md         # ports, crates, compatibility, test strategy
  session-handoff.md                   # current state, backlog, divergences, blockers
  session-log.md                       # reverse-engineering and design session ledger
  reverse-engineering/
    current-findings.md                # target identity and high-level findings
    code-and-format-findings.md        # function-level and format-level findings
    open-questions.md                  # prioritized unknowns and next evidence needed
    evidence-manifest.md               # tracked index of every Evidence ID
    volatile-artifact-manifest-*.tsv   # historical REA temp workspace inventories
runtime-data/evidence/                 # git-ignored; durable REA bundles
```

The Cargo workspace contains `crates/core`, `crates/desktop`, and
`crates/tools`.

## Reverse-engineering tooling

- REA MCP `rea-agents` 6.8.0 with **Ghidra 12.1.4** and configured Java
  21.0.13; provider checks must pass and the executable hash must match before
  any analysis.
- Ghidra output is supplementary. Findings promote to Evidence only after REA
  has recorded an Evidence ID and the ID is indexed in the Evidence manifest.
- Bundles are stored under `runtime-data/evidence/`, hashed, and indexed by
  record. The manifest is the authoritative map from a finding to a
  reproducible artifact.

## Getting started

For project context and development:

1. `docs/session-handoff.md` — the current state, what was last worked on,
   and the user-prioritized backlog.
2. `docs/preservation-architecture.md` — the selected language, framework,
   crate boundaries, and correctness strategy.
3. `docs/reverse-engineering/code-and-format-findings.md` — what is actually
   established about the executable and data formats, with Evidence IDs.
4. `docs/reverse-engineering/open-questions.md` — what is still unknown and
   what evidence would answer it.

To build the workspace, install Rust stable and the native FFmpeg development
libraries for your platform, then run:

```sh
cargo build --locked --workspace
```

The inspection tool reads a separately installed game directory; it does not
write to that directory or access saves:

```sh
cargo run --locked -p tools -- inspect --root "/path/to/Septerra Core"
```

The desktop app also reads a user-supplied installation directory and opens a
window:

```sh
cargo run --locked -p desktop -- --root "/path/to/Septerra Core"
```

GitHub Actions builds the desktop crate on Linux x86_64, Windows x86_64,
macOS Apple Silicon, and macOS Intel. Each job then runs the existing
`--probe-movie` path against a one-second synthetic clip created in the
runner's temporary directory. This checks FFmpeg runtime loading and basic
video/audio decoding without game assets or saves. It does not exercise the
window, graphics, or physical audio output. The workflow is
`.github/workflows/platform-build.yml`.

If you are asked to implement something, check first whether it appears in
the divergence log with an accepted classification and an Evidence ID.
Unknown or unclassified items stay in the backlog.

## Licensing and legal

No Septerra Core assets, save files, or extracted content are included in
this repository. The reimplementation is intended to run against a
user-supplied, legally obtained installation. Reverse-engineering notes
describe the formats and code paths observed in the shipped executable and
do not redistribute its contents.
