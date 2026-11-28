# Input acceptance criteria

Status: **Approved by the user on 2026-11-28** for future implementation
planning. No Input behavior is implemented by this document.

These criteria turn the approved design in
[preservation architecture](preservation-architecture.md#input-design-proposal--approved-2026-11-18-revised-2026-11-18)
into observable checks. Tests must use synthetic inputs and run headlessly;
they are verification, not REA Evidence.

## Criteria

1. **Core boundary:** `core` exposes device-independent logical actions in
   pressed, held, and released states, movement intent, and optional pointer
   intent. Bevy, operating-system types, and physical key/controller types do
   not enter `core`.
2. **Classic keyboard profile:** Classic is initially selected. When the
   installation INI is readable, its HotKeys are Q/A/Y/W/E/R/T/Z/Z/U/X in
   action order. When the INI is absent or unreadable, compiled defaults are
   Q/A/Z/W/E/R/T/Y/Y/U/X. The INI is read-only. Reset-to-Classic restores the
   INI values when readable and otherwise restores the compiled defaults.
   Original movement remains on the arrow keys and I/J/K/L.
3. **Remapping and persistence:** A user can remap keyboard and gamepad
   actions, including the classic T quick-save and W quick-load shortcuts.
   T/W remain independent of the original `[HotKeys]` table. Modern remaps
   persist as TOML in the operating system's user configuration directory,
   outside the installation. The Classic profile remains available after a
   remap.
4. **Gamepad layout and movement:** The left stick and D-pad provide
   movement. South/A is confirm, east/B is cancel, west/X is secondary
   action, north/Y is tertiary action, bumpers are previous/next, triggers
   serve page/party actions, and Start/Back serve menu actions. The left
   stick uses an adjustable radial deadzone whose initial value is 0.20.
5. **Multiple input sources:** Simultaneous keyboard and gamepad actions
   merge with logical OR. Releasing one source does not emit a logical
   release while another source still holds that action. Directional inputs
   combine and the resulting movement vector is clamped to unit length.
6. **Focus and capture:** Focus loss, gamepad disconnect, and overlay or
   modal capture clear that source's held state. After focus returns, held
   actions require a fresh press before they become active again.
7. **UI and pointer routing:** Modal UI input is routed through the UI focus
   layer before gameplay input. Pointer coordinates map through the
   letterboxed 640x480 viewport; positions in the black bars do not target
   the game view.
8. **Verification fixtures:** Headless tests use synthetic input events and
   settings only. They do not read original game assets or user saves.

## Open mapping detail

The approved layout specifies the categories served by the triggers and
Start/Back, but does not assign each individual button to a specific
page/party or menu action. That mapping remains open for a later user
decision; implementation must not infer it from this document.
