use bevy::prelude::*;
use std::io;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CommandKey {
    Forward,
    Back,
    Left,
    Right,
    Jump,
    Crouch,
    Sprint,
    Fly,
    Bag,
    Boards,
    Bricks,
    Sun,
    Earlier,
    Later,
    Save,
    Debug,
    Throw,
    Heal,
    Sit,
    Lie,
    Map,
    Hud,
    Drink,
}
use CommandKey::*;
use KeyCode::*;
pub const ACTIONS: [(CommandKey, &str, KeyCode); 23] = [
    (Forward, "controls.forward", KeyW),
    (Back, "controls.back", KeyS),
    (Left, "controls.left", KeyA),
    (Right, "controls.right", KeyD),
    (Jump, "controls.jump", Space),
    (Crouch, "controls.crouch", ShiftLeft),
    (Sprint, "controls.sprint", ControlLeft),
    (Fly, "controls.fly", KeyF),
    (Bag, "controls.inventory", KeyE),
    (Boards, "controls.boards", KeyC),
    (Bricks, "controls.bricks", KeyV),
    (Sun, "controls.sun", KeyT),
    (Earlier, "controls.earlier", ArrowLeft),
    (Later, "controls.later", ArrowRight),
    (Save, "controls.save", F5),
    (Debug, "controls.debug", F3),
    (Throw, "controls.throw", KeyQ),
    (Heal, "controls.heal", KeyR),
    (Sit, "controls.sit", KeyX),
    (Lie, "controls.lie", KeyZ),
    (Map, "controls.map", KeyM),
    (Hud, "controls.hud", F1),
    (Drink, "controls.drink", KeyG),
];

// Store stable physical key names, not platform-specific scan codes.
const KEYS: &[KeyCode] = &[
    KeyA,
    KeyB,
    KeyC,
    KeyD,
    KeyE,
    KeyF,
    KeyG,
    KeyH,
    KeyI,
    KeyJ,
    KeyK,
    KeyL,
    KeyM,
    KeyN,
    KeyO,
    KeyP,
    KeyQ,
    KeyR,
    KeyS,
    KeyT,
    KeyU,
    KeyV,
    KeyW,
    KeyX,
    KeyY,
    KeyZ,
    Space,
    ShiftLeft,
    ControlLeft,
    AltLeft,
    Tab,
    Enter,
    Backspace,
    ArrowDown,
    ArrowUp,
    ArrowLeft,
    ArrowRight,
    F1,
    F2,
    F3,
    F4,
    F5,
    F6,
    F7,
    F8,
    F9,
    F10,
    F11,
    F12,
    Home,
    End,
    PageUp,
    PageDown,
    Insert,
    Delete,
    Digit8,
    Digit9,
    Digit0,
    Comma,
    Period,
    Slash,
    Minus,
    Equal,
    Semicolon,
    Quote,
    Backquote,
    BracketLeft,
    BracketRight,
    Backslash,
    Numpad0,
    Numpad1,
    Numpad2,
    Numpad3,
    Numpad4,
    Numpad5,
    Numpad6,
    Numpad7,
    Numpad8,
    Numpad9,
    NumpadEnter,
];
fn primary(key: KeyCode) -> KeyCode {
    match key {
        ControlRight => ControlLeft,
        ShiftRight => ShiftLeft,
        AltRight => AltLeft,
        k => k,
    }
}
fn other(key: KeyCode) -> KeyCode {
    match key {
        ControlLeft => ControlRight,
        ShiftLeft => ShiftRight,
        AltLeft => AltRight,
        k => k,
    }
}

#[derive(Resource, Clone, Copy, PartialEq, Debug)]
pub struct Controls([KeyCode; ACTIONS.len()]);
impl Default for Controls {
    fn default() -> Self {
        Self(ACTIONS.map(|(_, _, key)| key))
    }
}
impl Controls {
    pub fn belt_key(&self, keys: &ButtonInput<KeyCode>) -> Option<usize> {
        crate::game::DIGITS
            .iter()
            .position(|k| keys.just_pressed(*k) && !self.0.contains(k))
    }
    pub fn down(&self, keys: &ButtonInput<KeyCode>, action: CommandKey) -> bool {
        let k = self.0[action as usize];
        keys.pressed(k) || keys.pressed(other(k))
    }
    pub fn tap(&self, keys: &ButtonInput<KeyCode>, action: CommandKey) -> bool {
        let k = self.0[action as usize];
        keys.just_pressed(k) || keys.just_pressed(other(k))
    }
    pub fn label(&self, action: CommandKey, locale: &crate::i18n::Locale) -> String {
        match self.0[action as usize] {
            ShiftLeft => locale.text("controls.shift").into(),
            ControlLeft => locale.text("controls.ctrl").into(),
            AltLeft => locale.text("controls.alt").into(),
            Space => locale.text("controls.space").into(),
            k => format!("{k:?}")
                .trim_start_matches("Key")
                .trim_start_matches("Digit")
                .to_owned(),
        }
    }
    pub fn assign(&mut self, action: CommandKey, key: KeyCode) -> bool {
        if crate::game::DIGITS.contains(&key) {
            return false;
        }
        let k = primary(key);
        if !KEYS.contains(&k) {
            return false;
        }
        let i = action as usize;
        if let Some(j) = self.0.iter().position(|v| *v == k) {
            self.0.swap(i, j);
        } else {
            self.0[i] = k;
        }
        true
    }
    fn encode(self) -> io::Result<String> {
        ron::to_string(&self.0.map(|k| format!("{k:?}"))).map_err(io::Error::other)
    }
    fn decode(text: &str) -> Option<Self> {
        let names = if let Ok(names) = ron::from_str::<[String; ACTIONS.len()]>(text) {
            names.to_vec()
        } else if let Ok(names) = ron::from_str::<[String; 22]>(text) {
            names.to_vec()
        } else if let Ok(names) = ron::from_str::<[String; 20]>(text) {
            names.to_vec()
        } else if let Ok(names) = ron::from_str::<[String; 18]>(text) {
            names.to_vec()
        } else if let Ok(names) = ron::from_str::<[String; 17]>(text) {
            names.to_vec()
        } else {
            ron::from_str::<[String; 16]>(text).ok()?.to_vec()
        };
        let mut result = Self::default();
        for (i, name) in names.iter().enumerate() {
            let key = *KEYS.iter().find(|k| format!("{k:?}") == *name)?;
            if result.0[..i].contains(&key) {
                return None;
            }
            result.0[i] = key;
        }
        for i in names.len()..ACTIONS.len() {
            if !result.0[..i].contains(&result.0[i]) {
                continue;
            }
            result.0[i] = *KEYS
                .iter()
                .find(|k| !result.0.contains(k) && !crate::game::DIGITS.contains(k))?;
        }
        Some(result)
    }
    pub fn load() -> Self {
        crate::paths::read_config(crate::paths::data().join("controls.ron"))
            .ok()
            .and_then(|s| Self::decode(&s))
            .unwrap_or_default()
    }
    pub fn save(self) -> io::Result<()> {
        crate::paths::settings("controls.ron", self.encode()?)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn existing_shortcuts_survive_new_throw_key() {
        let mut keys = Controls::default();
        keys.assign(Bag, KeyQ);
        let old: [String; 16] = std::array::from_fn(|i| format!("{:?}", keys.0[i]));
        let migrated = Controls::decode(&ron::to_string(&old).unwrap()).unwrap();
        assert_eq!(migrated.label(Bag, &crate::i18n::Locale::default()), "Q");
        assert_ne!(migrated.label(Throw, &crate::i18n::Locale::default()), "Q");
    }
    #[test]
    fn old_binding_survives_drink_key() {
        let mut keys = Controls::default();
        keys.assign(Bag, KeyG);
        let old: [String; 22] = std::array::from_fn(|i| format!("{:?}", keys.0[i]));
        let migrated = Controls::decode(&ron::to_string(&old).unwrap()).unwrap();
        assert_eq!(migrated.0[Bag as usize], KeyG);
        assert_ne!(migrated.0[Drink as usize], KeyG);
    }
    #[test]
    fn old_r_binding_survives_heal() {
        let mut keys = Controls::default();
        keys.assign(Bag, KeyR);
        let old: [String; 17] = std::array::from_fn(|i| format!("{:?}", keys.0[i]));
        let migrated = Controls::decode(&ron::to_string(&old).unwrap()).unwrap();
        assert_eq!(migrated.label(Bag, &crate::i18n::Locale::default()), "R");
        assert_ne!(migrated.label(Heal, &crate::i18n::Locale::default()), "R");
    }
    #[test]
    fn swap_modifiers_and_round_trip() {
        let mut c = Controls::default();
        assert_eq!(c.label(Sprint, &crate::i18n::Locale::default()), "Ctrl");
        assert_eq!(c.label(Crouch, &crate::i18n::Locale::default()), "Shift");
        assert!(c.assign(Sprint, ShiftRight));
        assert_eq!(c.label(Crouch, &crate::i18n::Locale::default()), "Ctrl");
        assert!(!c.assign(Bag, Escape));
        assert!(!c.assign(Bag, Digit1));
        assert_eq!(Controls::decode(&c.encode().unwrap()), Some(c));
        assert!(Controls::decode(&c.encode().unwrap().replace("KeyW", "KeyS")).is_none());
    }
}
