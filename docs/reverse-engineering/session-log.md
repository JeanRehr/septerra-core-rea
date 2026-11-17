# Session log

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

## 2026-11-17 — first-light acceptance recorded

After the first-light re-verification closeout, the user confirmed that the
checkpoint and acceptance criteria were good. The handoff now records the
criteria as user-reviewed and accepted. Documentation only; no implementation,
tests, install files, assets, or saves were changed or accessed in this update.

## 2026-11-17 — first-light acceptance re-verification

Selected one task: first-light acceptance re-verification, user-directed and
first in the handoff backlog. No second task was started. Re-ran
`cargo test --workspace`:
all 11 core tests passed, including synthetic lowercase `m2.db` resolving to
uppercase `M2.DB`. Ran the inspector against the shipped external install;
it reported 19 manifest entries, 6,928 index records, first/last keys
`0x00000065` / `0x67814061`, `text.db` at 364,482 bytes, TX00 key
`0x05000001` at 4,630 decoded bytes, and 807 decoded selector-1 records.
The user reviews acceptance criteria; these checks are verification, not REA
Evidence. No implementation changes or new Evidence IDs were produced.

Live REA `binary_session` reported version 6.9.0, `open=false`, and
`cleanup_pending=false`; Ghidra 12.1.4 and configured Java 21.0.13 were
available. No analysis occurred. Rust/Cargo are 1.99.0 and shell Java is
OpenJDK 27.0.1. The external install was read only; nothing was written there
and no assets were copied. No saves were read, created, or modified; the
original was not run. Existing tests ran against synthetic fixtures; their
source and fixtures were not modified.

Durability check found no `/tmp/septerra-*` artifact or new REA bundle.
`target/` is ignored but durable within the workspace and regenerable with
`cargo test --workspace`; Cargo's external cache is regenerable from the
tracked lockfile. Synthetic fixture scratch directories were cleaned up.
No Evidence IDs need persistence or re-derivation. Previous completion
records remain below.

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
