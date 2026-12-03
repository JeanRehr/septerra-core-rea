//! Device-independent input state and viewport mapping.
//!
//! Physical keys, controller button codes, window focus, and UI frameworks
//! belong in the desktop adapter. This module accepts logical actions and
//! normalized movement/pointer intent only.

use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum GameAction {
    PartyMember1,
    PartyMember2,
    PartyMember3,
    Skill,
    Card,
    Item,
    Equipment,
    FormParty,
    Run,
    Exit,
    Options,
    QuickSave,
    QuickLoad,
    Confirm,
    Cancel,
    Secondary,
    Tertiary,
    Previous,
    Next,
    PreviousPage,
    NextPage,
    PreviousPartyMember,
    NextPartyMember,
    OpenGameMenu,
    OpenPartyStatus,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}

impl Vec2 {
    pub const ZERO: Self = Self { x: 0.0, y: 0.0 };

    fn clamp_unit(self) -> Self {
        let length = self.x.hypot(self.y);
        if length > 1.0 {
            Self {
                x: self.x / length,
                y: self.y / length,
            }
        } else {
            self
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PointerIntent {
    pub position: Vec2,
    pub primary_pressed: bool,
    pub secondary_pressed: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ActionState {
    pub pressed: bool,
    pub held: bool,
    pub released: bool,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum InputSource {
    Keyboard,
    Gamepad,
    Pointer,
    Ui,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct InputFrame {
    actions: BTreeMap<GameAction, ActionState>,
    ui_actions: BTreeMap<GameAction, ActionState>,
    pub movement: Vec2,
    pub pointer: Option<PointerIntent>,
}

impl InputFrame {
    pub fn action(&self, action: GameAction) -> ActionState {
        self.actions.get(&action).copied().unwrap_or_default()
    }

    /// Modal UI input is kept separate so it cannot trigger gameplay actions.
    pub fn ui_action(&self, action: GameAction) -> ActionState {
        self.ui_actions.get(&action).copied().unwrap_or_default()
    }
}

#[derive(Clone, Debug, Default)]
struct SourceState {
    actions: BTreeSet<GameAction>,
    movement: Vec2,
    pointer: Option<PointerIntent>,
    active: bool,
}

/// Merges logical input sources and emits edges from the aggregate state.
#[derive(Clone, Debug, Default)]
pub struct InputRouter {
    sources: BTreeMap<InputSource, SourceState>,
    previous_actions: BTreeSet<GameAction>,
    previous_ui_actions: BTreeSet<GameAction>,
    frame: InputFrame,
    captured: bool,
}

impl InputRouter {
    pub fn set_source_active(&mut self, source: InputSource, active: bool) {
        let state = self.sources.entry(source).or_default();
        if state.active != active {
            state.active = active;
            if !active {
                state.actions.clear();
                state.movement = Vec2::ZERO;
                state.pointer = None;
            }
        }
    }

    /// Captured input is routed through the UI focus layer. Enabling capture
    /// drops held gameplay state so it cannot leak through the modal.
    pub fn set_modal_capture(&mut self, captured: bool) {
        if captured {
            for (source, state) in &mut self.sources {
                if *source != InputSource::Ui {
                    state.actions.clear();
                    state.movement = Vec2::ZERO;
                    state.pointer = None;
                }
            }
        }
        self.captured = captured;
    }

    pub fn set_actions(
        &mut self,
        source: InputSource,
        actions: impl IntoIterator<Item = GameAction>,
    ) {
        let state = self.sources.entry(source).or_default();
        if state.active && (!self.captured || source == InputSource::Ui) {
            state.actions = actions.into_iter().collect();
        }
    }

    pub fn set_movement(&mut self, source: InputSource, movement: Vec2) {
        let state = self.sources.entry(source).or_default();
        if state.active && !self.captured {
            state.movement = movement.clamp_unit();
        }
    }

    pub fn set_pointer(&mut self, pointer: Option<PointerIntent>) {
        let state = self.sources.entry(InputSource::Pointer).or_default();
        if state.active && !self.captured {
            state.pointer = pointer;
        }
    }

    /// Recompute logical action edges and merged intent once per input tick.
    pub fn advance(&mut self) -> &InputFrame {
        let current_ui = self
            .sources
            .get(&InputSource::Ui)
            .map(|source| source.actions.clone())
            .unwrap_or_default();
        let current: BTreeSet<_> = self
            .sources
            .iter()
            .filter(|(source, _)| **source != InputSource::Ui)
            .map(|(_, state)| state)
            .flat_map(|source| source.actions.iter().copied())
            .collect();
        let actions = action_edges(&self.previous_actions, &current);
        let ui_actions = action_edges(&self.previous_ui_actions, &current_ui);
        let movement = self
            .sources
            .values()
            .fold(Vec2::ZERO, |sum, state| Vec2 {
                x: sum.x + state.movement.x,
                y: sum.y + state.movement.y,
            })
            .clamp_unit();
        let pointer = self
            .sources
            .get(&InputSource::Pointer)
            .and_then(|s| s.pointer);
        self.previous_actions = current;
        self.previous_ui_actions = current_ui;
        self.frame = InputFrame {
            actions,
            ui_actions,
            movement,
            pointer,
        };
        &self.frame
    }
}

fn action_edges(
    previous: &BTreeSet<GameAction>,
    current: &BTreeSet<GameAction>,
) -> BTreeMap<GameAction, ActionState> {
    previous
        .union(current)
        .copied()
        .map(|action| {
            let was_held = previous.contains(&action);
            let held = current.contains(&action);
            (
                action,
                ActionState {
                    pressed: held && !was_held,
                    held,
                    released: was_held && !held,
                },
            )
        })
        .collect()
}

/// Applies a radial deadzone and rescales the remaining stick range to [0, 1].
pub fn apply_radial_deadzone(stick: Vec2, deadzone: f32) -> Vec2 {
    let deadzone = deadzone.clamp(0.0, 0.99);
    let raw_magnitude = stick.x.hypot(stick.y);
    if raw_magnitude == 0.0 {
        return Vec2::ZERO;
    }
    let magnitude = raw_magnitude.min(1.0);
    if magnitude <= deadzone {
        return Vec2::ZERO;
    }
    let scaled = (magnitude - deadzone) / (1.0 - deadzone);
    Vec2 {
        x: stick.x / raw_magnitude * scaled,
        y: stick.y / raw_magnitude * scaled,
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

/// Maps a window point through a centered, aspect-preserving 640x480 viewport.
/// Points in the letterbox bars return `None`.
pub fn map_pointer_to_game(window: Vec2, window_width: f32, window_height: f32) -> Option<Vec2> {
    if !window_width.is_finite()
        || !window_height.is_finite()
        || window_width <= 0.0
        || window_height <= 0.0
        || !window.x.is_finite()
        || !window.y.is_finite()
    {
        return None;
    }
    let scale = (window_width / 640.0).min(window_height / 480.0);
    let viewport = Rect {
        x: (window_width - 640.0 * scale) * 0.5,
        y: (window_height - 480.0 * scale) * 0.5,
        width: 640.0 * scale,
        height: 480.0 * scale,
    };
    if window.x < viewport.x
        || window.y < viewport.y
        || window.x >= viewport.x + viewport.width
        || window.y >= viewport.y + viewport.height
    {
        return None;
    }
    Some(Vec2 {
        x: (window.x - viewport.x) / scale,
        y: (window.y - viewport.y) / scale,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn logical_actions_merge_across_sources_without_false_release() {
        let action = GameAction::Confirm;
        let mut router = InputRouter::default();
        router.set_source_active(InputSource::Keyboard, true);
        router.set_source_active(InputSource::Gamepad, true);
        router.set_actions(InputSource::Keyboard, [action]);
        assert!(router.advance().action(action).pressed);
        router.set_actions(InputSource::Gamepad, [action]);
        router.advance();
        router.set_actions(InputSource::Keyboard, []);
        assert!(!router.advance().action(action).released);
        router.set_actions(InputSource::Gamepad, []);
        assert!(router.advance().action(action).released);
    }

    #[test]
    fn focus_loss_clears_state_and_regain_requires_a_new_event() {
        let action = GameAction::Confirm;
        let mut router = InputRouter::default();
        router.set_source_active(InputSource::Keyboard, true);
        router.set_actions(InputSource::Keyboard, [action]);
        router.advance();
        router.set_source_active(InputSource::Keyboard, false);
        assert!(router.advance().action(action).released);
        router.set_source_active(InputSource::Keyboard, true);
        assert!(!router.advance().action(action).held);
    }

    #[test]
    fn digital_and_analog_movement_clamps_to_unit_length() {
        let mut router = InputRouter::default();
        router.set_source_active(InputSource::Keyboard, true);
        router.set_source_active(InputSource::Gamepad, true);
        router.set_movement(InputSource::Keyboard, Vec2 { x: 1.0, y: 1.0 });
        router.set_movement(InputSource::Gamepad, Vec2 { x: 1.0, y: 0.0 });
        let movement = router.advance().movement;
        assert!((movement.x.hypot(movement.y) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn radial_deadzone_suppresses_small_stick_and_rescales_full_range() {
        assert_eq!(
            apply_radial_deadzone(Vec2 { x: 0.1, y: 0.0 }, 0.2),
            Vec2::ZERO
        );
        let full = apply_radial_deadzone(Vec2 { x: 1.0, y: 0.0 }, 0.2);
        assert!((full.x - 1.0).abs() < 1e-6);
        assert_eq!(apply_radial_deadzone(Vec2 { x: 0.0, y: 1.0 }, 0.2).x, 0.0);
    }

    #[test]
    fn pointer_uses_640_by_480_viewport_and_rejects_letterbox_bars() {
        assert_eq!(
            map_pointer_to_game(Vec2 { x: 50.0, y: 400.0 }, 1280.0, 800.0),
            None
        );
        assert_eq!(
            map_pointer_to_game(Vec2 { x: 640.0, y: 400.0 }, 1280.0, 800.0),
            Some(Vec2 { x: 320.0, y: 240.0 })
        );
    }

    #[test]
    fn modal_capture_clears_gameplay_state() {
        let action = GameAction::Confirm;
        let mut router = InputRouter::default();
        router.set_source_active(InputSource::Keyboard, true);
        router.set_actions(InputSource::Keyboard, [action]);
        router.advance();
        router.set_source_active(InputSource::Ui, true);
        router.set_modal_capture(true);
        assert!(router.advance().action(action).released);
        router.set_actions(InputSource::Ui, [GameAction::Cancel]);
        let frame = router.advance();
        assert!(frame.ui_action(GameAction::Cancel).pressed);
        assert!(!frame.action(GameAction::Cancel).held);
        router.set_actions(InputSource::Ui, []);
        router.set_modal_capture(false);
        assert!(!router.advance().action(action).held);
    }
}
