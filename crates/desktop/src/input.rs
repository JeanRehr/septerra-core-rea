//! Desktop-owned physical bindings, Classic profile, and user remap storage.
//! The adapter translates these names to the selected window/controller API.

use septerra_core::input::{
    GameAction, InputFrame, InputRouter, InputSource, PointerIntent, Vec2, apply_radial_deadzone,
    map_pointer_to_game,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;

const HOTKEY_NAMES: [(&str, GameAction); 11] = [
    ("Player1Select", GameAction::PartyMember1),
    ("Player2Select", GameAction::PartyMember2),
    ("Player3Select", GameAction::PartyMember3),
    ("SkillSelect", GameAction::Skill),
    ("CardSelect", GameAction::Card),
    ("ItemSelect", GameAction::Item),
    ("EquipSelect", GameAction::Equipment),
    ("FormPartySelect", GameAction::FormParty),
    ("RunSelect", GameAction::Run),
    ("ExitSelect", GameAction::Exit),
    ("OptionSelect", GameAction::Options),
];

const COMPILED_HOTKEYS: [char; 11] = ['Q', 'A', 'Z', 'W', 'E', 'R', 'T', 'Y', 'Y', 'U', 'X'];
pub const DEFAULT_STICK_DEADZONE: f32 = 0.20;

fn default_deadzone() -> f32 {
    DEFAULT_STICK_DEADZONE
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RemapFile {
    pub version: u32,
    #[serde(default = "default_deadzone")]
    pub stick_deadzone: f32,
    /// Stable adapter-owned names such as `key:Q` or `gamepad:South`.
    /// These strings are deliberately opaque to `core`.
    pub bindings: BTreeMap<String, Vec<String>>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct InputProfile {
    pub bindings: BTreeMap<GameAction, Vec<String>>,
}

impl InputProfile {
    pub fn classic(ini_text: Option<&str>) -> Self {
        let ini = ini_text.map(parse_hotkeys).unwrap_or_default();
        let mut profile = Self::default();
        for (index, (name, action)) in HOTKEY_NAMES.iter().enumerate() {
            let key = ini
                .get(&name.to_ascii_lowercase())
                .copied()
                .unwrap_or(COMPILED_HOTKEYS[index]);
            profile.bind(*action, format!("key:{}", key.to_ascii_uppercase()));
        }
        // T/W are fixed classic shortcuts outside the [HotKeys] table.
        profile.bind(GameAction::QuickSave, "key:T");
        profile.bind(GameAction::QuickLoad, "key:W");
        profile.bind(GameAction::Confirm, "gamepad:South");
        profile.bind(GameAction::Cancel, "gamepad:East");
        profile.bind(GameAction::Secondary, "gamepad:West");
        profile.bind(GameAction::Tertiary, "gamepad:North");
        profile.bind(GameAction::Previous, "gamepad:LeftBumper");
        profile.bind(GameAction::Next, "gamepad:RightBumper");
        profile.bind(GameAction::PreviousPartyMember, "gamepad:LeftTrigger");
        profile.bind(GameAction::NextPartyMember, "gamepad:RightTrigger");
        profile.bind(GameAction::OpenGameMenu, "gamepad:Start");
        profile.bind(GameAction::OpenPartyStatus, "gamepad:Back");
        profile
    }

    pub fn classic_from_install_root(root: &std::path::Path) -> Self {
        let ini_text = fs::read_to_string(root.join("septerra.ini")).ok();
        Self::classic(ini_text.as_deref())
    }

    pub fn bind(&mut self, action: GameAction, binding: impl Into<String>) {
        self.bindings
            .entry(action)
            .or_default()
            .push(binding.into());
    }

    pub fn remap(&mut self, action: GameAction, bindings: Vec<String>) {
        self.bindings.insert(action, bindings);
    }

    pub fn actions_for(&self, binding: &str) -> Vec<GameAction> {
        self.bindings
            .iter()
            .filter_map(|(action, bindings)| {
                bindings
                    .iter()
                    .any(|b| b.eq_ignore_ascii_case(binding))
                    .then_some(*action)
            })
            .collect()
    }

    pub fn to_remap_file(&self) -> RemapFile {
        RemapFile {
            version: 1,
            stick_deadzone: DEFAULT_STICK_DEADZONE,
            bindings: self
                .bindings
                .iter()
                .map(|(action, bindings)| (action_name(*action).to_owned(), bindings.clone()))
                .collect(),
        }
    }

    pub fn apply_remap_file(&mut self, remaps: &RemapFile) -> Result<(), String> {
        if remaps.version != 1 {
            return Err(format!(
                "unsupported input remap version {}",
                remaps.version
            ));
        }
        for (name, bindings) in &remaps.bindings {
            let action =
                parse_action(name).ok_or_else(|| format!("unknown input action {name:?}"))?;
            self.remap(action, bindings.clone());
        }
        Ok(())
    }
}

/// Keeps the installation-derived Classic controls intact while an active
/// profile receives modern user remaps.
#[derive(Clone, Debug, PartialEq)]
pub struct InputProfiles {
    pub classic: InputProfile,
    pub active: InputProfile,
    pub stick_deadzone: f32,
}

impl InputProfiles {
    pub fn from_ini(ini_text: Option<&str>) -> Self {
        let classic = InputProfile::classic(ini_text);
        Self {
            active: classic.clone(),
            classic,
            stick_deadzone: DEFAULT_STICK_DEADZONE,
        }
    }

    pub fn from_install_root(root: &std::path::Path) -> Self {
        let classic = InputProfile::classic_from_install_root(root);
        Self {
            active: classic.clone(),
            classic,
            stick_deadzone: DEFAULT_STICK_DEADZONE,
        }
    }

    pub fn apply_user_remaps(&mut self, remaps: &RemapFile) -> Result<(), String> {
        self.active.apply_remap_file(remaps)?;
        self.set_stick_deadzone(remaps.stick_deadzone);
        Ok(())
    }

    pub fn reset_to_classic(&mut self) {
        self.active = self.classic.clone();
        self.stick_deadzone = DEFAULT_STICK_DEADZONE;
    }

    pub fn user_remap_file(&self) -> RemapFile {
        let mut remaps = self.active.to_remap_file();
        remaps.stick_deadzone = self.stick_deadzone;
        remaps.bindings.retain(|name, bindings| {
            let Some(action) = parse_action(name) else {
                return false;
            };
            self.classic.bindings.get(&action) != Some(bindings)
        });
        remaps
    }

    pub fn set_stick_deadzone(&mut self, value: f32) {
        self.stick_deadzone = if value.is_finite() {
            value.clamp(0.0, 0.99)
        } else {
            DEFAULT_STICK_DEADZONE
        };
    }
}

/// Fixed classic keyboard movement. Key names are interpreted only in this
/// desktop adapter; `core` receives the resulting direction vector.
pub fn keyboard_movement(pressed: &[&str]) -> Vec2 {
    let has = |names: &[&str]| {
        pressed
            .iter()
            .any(|key| names.iter().any(|name| key.eq_ignore_ascii_case(name)))
    };
    let axis = |positive: bool, negative: bool| match (positive, negative) {
        (true, false) => 1.0,
        (false, true) => -1.0,
        _ => 0.0,
    };
    Vec2 {
        x: axis(has(&["ArrowRight", "L"]), has(&["ArrowLeft", "J"])),
        y: axis(has(&["ArrowDown", "K"]), has(&["ArrowUp", "I"])),
    }
}

/// Combines the D-pad with the radial-deadzone left stick. Positive Y is down,
/// matching window-space movement in the desktop adapter.
pub fn gamepad_movement(stick: Vec2, dpad: Vec2, deadzone: f32) -> Vec2 {
    let analog = apply_radial_deadzone(stick, deadzone);
    Vec2 {
        x: analog.x + dpad.x,
        y: analog.y + dpad.y,
    }
}

/// Event-driven desktop adapter. A Bevy/gilrs frontend feeds normalized
/// physical-control names here; no physical or OS types cross into `core`.
#[derive(Clone, Debug)]
pub struct DesktopInputAdapter {
    pub profiles: InputProfiles,
    router: InputRouter,
    keyboard_focused: bool,
    gamepad_connected: bool,
    modal_capture: bool,
    keyboard_held: BTreeSet<String>,
    gamepad_held: BTreeSet<String>,
    stick: Vec2,
    dpad: Vec2,
    pointer: Option<PointerIntent>,
    ui_actions: BTreeSet<GameAction>,
}

impl DesktopInputAdapter {
    pub fn new(ini_text: Option<&str>, remaps: Option<&RemapFile>) -> Result<Self, String> {
        Self::with_profiles(InputProfiles::from_ini(ini_text), remaps)
    }

    pub fn from_install_root(
        root: &std::path::Path,
        remaps: Option<&RemapFile>,
    ) -> Result<Self, String> {
        Self::with_profiles(InputProfiles::from_install_root(root), remaps)
    }

    fn with_profiles(
        mut profiles: InputProfiles,
        remaps: Option<&RemapFile>,
    ) -> Result<Self, String> {
        if let Some(remaps) = remaps {
            profiles.apply_user_remaps(remaps)?;
        }
        let mut router = InputRouter::default();
        router.set_source_active(InputSource::Keyboard, true);
        router.set_source_active(InputSource::Gamepad, true);
        router.set_source_active(InputSource::Pointer, true);
        router.set_source_active(InputSource::Ui, true);
        Ok(Self {
            profiles,
            router,
            keyboard_focused: true,
            gamepad_connected: true,
            modal_capture: false,
            keyboard_held: BTreeSet::new(),
            gamepad_held: BTreeSet::new(),
            stick: Vec2::ZERO,
            dpad: Vec2::ZERO,
            pointer: None,
            ui_actions: BTreeSet::new(),
        })
    }

    pub fn keyboard_event(&mut self, key_name: &str, pressed: bool) {
        let key = key_name.to_ascii_uppercase();
        if pressed {
            if self.keyboard_focused && !self.modal_capture {
                self.keyboard_held.insert(key);
            }
        } else {
            self.keyboard_held.remove(&key);
        }
    }

    pub fn set_keyboard_focus(&mut self, focused: bool) {
        if self.keyboard_focused != focused {
            self.keyboard_focused = focused;
            self.keyboard_held.clear();
            self.router
                .set_source_active(InputSource::Keyboard, focused);
        }
    }

    pub fn gamepad_button_event(&mut self, button_name: &str, pressed: bool) {
        let binding = format!("gamepad:{button_name}");
        if pressed {
            if self.gamepad_connected && !self.modal_capture {
                self.gamepad_held.insert(binding);
            }
        } else {
            self.gamepad_held.remove(&binding);
        }
    }

    pub fn set_gamepad_connected(&mut self, connected: bool) {
        if self.gamepad_connected != connected {
            self.gamepad_connected = connected;
            self.gamepad_held.clear();
            self.stick = Vec2::ZERO;
            self.dpad = Vec2::ZERO;
            self.router
                .set_source_active(InputSource::Gamepad, connected);
        }
    }

    pub fn set_gamepad_movement(&mut self, stick: Vec2, dpad: Vec2) {
        if self.gamepad_connected && !self.modal_capture {
            self.stick = stick;
            self.dpad = dpad;
        }
    }

    pub fn set_modal_capture(&mut self, captured: bool) {
        if self.modal_capture != captured {
            self.modal_capture = captured;
            if captured {
                self.keyboard_held.clear();
                self.gamepad_held.clear();
                self.stick = Vec2::ZERO;
                self.dpad = Vec2::ZERO;
                self.pointer = None;
            }
            self.router.set_modal_capture(captured);
        }
    }

    pub fn set_ui_actions(&mut self, actions: impl IntoIterator<Item = GameAction>) {
        self.ui_actions = actions.into_iter().collect();
    }

    pub fn set_pointer_from_window(
        &mut self,
        position: Vec2,
        window_width: f32,
        window_height: f32,
        primary_pressed: bool,
        secondary_pressed: bool,
    ) {
        self.pointer = if self.modal_capture {
            None
        } else {
            map_pointer_to_game(position, window_width, window_height).map(|position| {
                PointerIntent {
                    position,
                    primary_pressed,
                    secondary_pressed,
                }
            })
        };
    }

    pub fn advance(&mut self) -> &InputFrame {
        let keyboard_actions = self
            .keyboard_held
            .iter()
            .flat_map(|key| self.profiles.active.actions_for(&format!("key:{key}")));
        let gamepad_actions = self
            .gamepad_held
            .iter()
            .flat_map(|binding| self.profiles.active.actions_for(binding));
        self.router
            .set_actions(InputSource::Keyboard, keyboard_actions);
        self.router
            .set_actions(InputSource::Gamepad, gamepad_actions);
        self.router
            .set_actions(InputSource::Ui, self.ui_actions.iter().copied());
        self.router.set_movement(
            InputSource::Keyboard,
            keyboard_movement(
                &self
                    .keyboard_held
                    .iter()
                    .map(String::as_str)
                    .collect::<Vec<_>>(),
            ),
        );
        self.router.set_movement(
            InputSource::Gamepad,
            gamepad_movement(self.stick, self.dpad, self.profiles.stick_deadzone),
        );
        self.router.set_pointer(self.pointer);
        self.router.advance()
    }
}

/// Parse only the eleven `[HotKeys]` characters. Missing individual values
/// keep their executable fallback; an unreadable file is represented by None.
fn parse_hotkeys(text: &str) -> BTreeMap<String, char> {
    let mut in_hotkeys = false;
    let mut values = BTreeMap::new();
    for line in text.lines() {
        let line = line.split([';', '#']).next().unwrap_or("").trim();
        if line.starts_with('[') && line.ends_with(']') {
            in_hotkeys = line[1..line.len() - 1]
                .trim()
                .eq_ignore_ascii_case("HotKeys");
            continue;
        }
        if !in_hotkeys {
            continue;
        }
        if let Some((key, value)) = line.split_once('=') {
            if let Some(ch) = value
                .trim()
                .chars()
                .next()
                .filter(|c| c.is_ascii_alphanumeric())
            {
                values.insert(key.trim().to_ascii_lowercase(), ch.to_ascii_uppercase());
            }
        }
    }
    values
}

fn action_name(action: GameAction) -> &'static str {
    match action {
        GameAction::PartyMember1 => "party_member_1",
        GameAction::PartyMember2 => "party_member_2",
        GameAction::PartyMember3 => "party_member_3",
        GameAction::Skill => "skill",
        GameAction::Card => "card",
        GameAction::Item => "item",
        GameAction::Equipment => "equipment",
        GameAction::FormParty => "form_party",
        GameAction::Run => "run",
        GameAction::Exit => "exit",
        GameAction::Options => "options",
        GameAction::QuickSave => "quick_save",
        GameAction::QuickLoad => "quick_load",
        GameAction::Confirm => "confirm",
        GameAction::Cancel => "cancel",
        GameAction::Secondary => "secondary",
        GameAction::Tertiary => "tertiary",
        GameAction::Previous => "previous",
        GameAction::Next => "next",
        GameAction::PreviousPage => "previous_page",
        GameAction::NextPage => "next_page",
        GameAction::PreviousPartyMember => "previous_party_member",
        GameAction::NextPartyMember => "next_party_member",
        GameAction::OpenGameMenu => "open_game_menu",
        GameAction::OpenPartyStatus => "open_party_status",
    }
}

fn parse_action(name: &str) -> Option<GameAction> {
    Some(match name {
        "party_member_1" => GameAction::PartyMember1,
        "party_member_2" => GameAction::PartyMember2,
        "party_member_3" => GameAction::PartyMember3,
        "skill" => GameAction::Skill,
        "card" => GameAction::Card,
        "item" => GameAction::Item,
        "equipment" => GameAction::Equipment,
        "form_party" => GameAction::FormParty,
        "run" => GameAction::Run,
        "exit" => GameAction::Exit,
        "options" => GameAction::Options,
        "quick_save" => GameAction::QuickSave,
        "quick_load" => GameAction::QuickLoad,
        "confirm" => GameAction::Confirm,
        "cancel" => GameAction::Cancel,
        "secondary" => GameAction::Secondary,
        "tertiary" => GameAction::Tertiary,
        "previous" => GameAction::Previous,
        "next" => GameAction::Next,
        "previous_page" => GameAction::PreviousPage,
        "next_page" => GameAction::NextPage,
        "previous_party_member" => GameAction::PreviousPartyMember,
        "next_party_member" => GameAction::NextPartyMember,
        "open_game_menu" => GameAction::OpenGameMenu,
        "open_party_status" => GameAction::OpenPartyStatus,
        _ => return None,
    })
}

pub fn remap_path() -> Option<PathBuf> {
    let mut base = if cfg!(target_os = "windows") {
        std::env::var_os("APPDATA").map(PathBuf::from)
    } else if cfg!(target_os = "macos") {
        std::env::var_os("HOME").map(|home| PathBuf::from(home).join("Library/Application Support"))
    } else {
        std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
    }?;
    base.push("septerra-core");
    base.push("input.toml");
    Some(base)
}

pub fn load_user_remaps(path: &std::path::Path) -> Result<Option<RemapFile>, String> {
    match fs::read_to_string(path) {
        Ok(text) => toml::from_str(&text)
            .map(Some)
            .map_err(|e| format!("invalid input remap TOML: {e}")),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(format!("could not read input remaps: {error}")),
    }
}

pub fn save_user_remaps(path: &std::path::Path, remaps: &RemapFile) -> Result<(), String> {
    let text = toml::to_string_pretty(remaps)
        .map_err(|e| format!("could not encode input remaps: {e}"))?;
    let parent = path
        .parent()
        .ok_or_else(|| "input remap path has no parent directory".to_owned())?;
    fs::create_dir_all(parent)
        .map_err(|e| format!("could not create input config directory: {e}"))?;
    fs::write(path, text).map_err(|e| format!("could not write input remaps: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classic_uses_ini_values_and_compiled_defaults_per_missing_key() {
        let ini = "[Other]\nPlayer1Select = X\n[HotKeys]\nPlayer3Select = Y\nFormPartySelect = Z\nRunSelect = Z\n";
        let profile = InputProfile::classic(Some(ini));
        assert_eq!(profile.actions_for("key:Q"), vec![GameAction::PartyMember1]);
        assert_eq!(profile.actions_for("key:Y"), vec![GameAction::PartyMember3]);
        assert_eq!(
            profile.actions_for("key:Z"),
            vec![GameAction::FormParty, GameAction::Run]
        );
    }

    #[test]
    fn classic_fallback_includes_fixed_quicksave_and_quickload() {
        let profile = InputProfile::classic(None);
        assert!(
            profile
                .actions_for("key:T")
                .contains(&GameAction::QuickSave)
        );
        assert!(
            profile
                .actions_for("key:W")
                .contains(&GameAction::QuickLoad)
        );
        assert!(
            profile
                .actions_for("key:Z")
                .contains(&GameAction::PartyMember3)
        );
    }

    #[test]
    fn approved_gamepad_defaults_are_distinct_and_stable() {
        let profile = InputProfile::classic(None);
        assert_eq!(
            profile.actions_for("gamepad:LeftTrigger"),
            vec![GameAction::PreviousPartyMember]
        );
        assert_eq!(
            profile.actions_for("gamepad:RightTrigger"),
            vec![GameAction::NextPartyMember]
        );
        assert_eq!(
            profile.actions_for("gamepad:Start"),
            vec![GameAction::OpenGameMenu]
        );
        assert_eq!(
            profile.actions_for("gamepad:Back"),
            vec![GameAction::OpenPartyStatus]
        );
    }

    #[test]
    fn remap_toml_round_trips_without_replacing_the_classic_profile() {
        let mut profiles = InputProfiles::from_ini(None);
        let remaps = RemapFile {
            version: 1,
            stick_deadzone: DEFAULT_STICK_DEADZONE,
            bindings: BTreeMap::from([("quick_save".to_owned(), vec!["key:F5".to_owned()])]),
        };
        let encoded = toml::to_string(&remaps).unwrap();
        let decoded: RemapFile = toml::from_str(&encoded).unwrap();
        profiles.apply_user_remaps(&decoded).unwrap();
        assert_eq!(profiles.stick_deadzone, 0.2);
        assert_eq!(
            profiles.active.actions_for("key:F5"),
            vec![GameAction::QuickSave]
        );
        assert!(
            profiles
                .classic
                .actions_for("key:T")
                .contains(&GameAction::QuickSave)
        );
        profiles.reset_to_classic();
        assert!(
            profiles
                .active
                .actions_for("key:T")
                .contains(&GameAction::QuickSave)
        );
    }

    #[test]
    fn user_remap_file_is_saved_and_loaded_from_a_synthetic_path() {
        let path =
            std::env::temp_dir().join(format!("septerra-input-test-{}.toml", std::process::id()));
        let mut profile = InputProfile::classic(None);
        profile.remap(GameAction::QuickSave, vec!["key:F5".to_owned()]);
        let remaps = profile.to_remap_file();
        save_user_remaps(&path, &remaps).unwrap();
        let loaded = load_user_remaps(&path).unwrap().unwrap();
        assert_eq!(loaded, remaps);
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn fixed_keyboard_movement_and_gamepad_deadzone_are_adapter_mapped() {
        assert_eq!(
            keyboard_movement(&["ArrowUp", "L"]),
            Vec2 { x: 1.0, y: -1.0 }
        );
        assert_eq!(keyboard_movement(&["J", "K"]), Vec2 { x: -1.0, y: 1.0 });
        assert_eq!(
            gamepad_movement(Vec2 { x: 0.1, y: 0.0 }, Vec2 { x: 0.0, y: -1.0 }, 0.2),
            Vec2 { x: 0.0, y: -1.0 }
        );
    }

    #[test]
    fn event_adapter_produces_actions_and_requires_fresh_press_after_focus_loss() {
        let mut adapter = DesktopInputAdapter::new(None, None).unwrap();
        adapter.keyboard_event("Q", true);
        assert!(adapter.advance().action(GameAction::PartyMember1).pressed);
        adapter.set_keyboard_focus(false);
        assert!(adapter.advance().action(GameAction::PartyMember1).released);
        adapter.set_keyboard_focus(true);
        assert!(!adapter.advance().action(GameAction::PartyMember1).held);
        adapter.keyboard_event("Q", true);
        assert!(adapter.advance().action(GameAction::PartyMember1).pressed);
    }

    #[test]
    fn event_adapter_uses_approved_menu_and_party_buttons() {
        let mut adapter = DesktopInputAdapter::new(None, None).unwrap();
        adapter.gamepad_button_event("Start", true);
        adapter.gamepad_button_event("LeftTrigger", true);
        let frame = adapter.advance();
        assert!(frame.action(GameAction::OpenGameMenu).pressed);
        assert!(frame.action(GameAction::PreviousPartyMember).pressed);
        adapter.set_gamepad_connected(false);
        let frame = adapter.advance();
        assert!(frame.action(GameAction::OpenGameMenu).released);
        assert!(frame.action(GameAction::PreviousPartyMember).released);
    }

    #[test]
    fn modal_ui_capture_routes_confirm_without_leaking_gameplay_action() {
        let mut adapter = DesktopInputAdapter::new(None, None).unwrap();
        adapter.gamepad_button_event("South", true);
        assert!(adapter.advance().action(GameAction::Confirm).pressed);

        adapter.set_modal_capture(true);
        adapter.set_ui_actions([GameAction::Confirm]);
        let frame = adapter.advance();
        assert!(frame.action(GameAction::Confirm).released);
        assert!(!frame.action(GameAction::Confirm).held);
        assert!(frame.ui_action(GameAction::Confirm).pressed);

        adapter.set_modal_capture(false);
        adapter.set_ui_actions([]);
        assert!(!adapter.advance().action(GameAction::Confirm).held);
    }

    #[test]
    fn remap_file_defaults_deadzone_for_older_configs_and_clamps_setting() {
        let old: RemapFile = toml::from_str("version = 1\n[bindings]\n").unwrap();
        assert_eq!(old.stick_deadzone, DEFAULT_STICK_DEADZONE);
        let mut profiles = InputProfiles::from_ini(None);
        profiles.set_stick_deadzone(1.0);
        assert_eq!(profiles.stick_deadzone, 0.99);
    }
}
