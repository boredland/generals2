//! Which key does what. Every action below has one key, the player can give it another
//! (Options, Keys), and no two actions ever share one: taking another's key hands that one the
//! key given up. Saved with the settings, a `key NAME CODE` line for each that isn't the usual
//! one. Not to be changed: the number keys (control groups), F1 to F10 (powers, surrender), the
//! arrows, + and - (speed), Esc, Enter and the modifiers.
//!
//! A key is a place on the keyboard (`KeyCode`, named as on a US one); beside it goes the letter
//! the player's own keyboard typed when they chose it, for showing.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action {
    Stop,
    Hold,
    Guard,
    Deploy,
    Ability1,
    Ability2,
    Ability3,
    Ability4,
    Unload,
    Queue,
    Up,
    Down,
    Left,
    Right,
    TurnLeft,
    TurnRight,
    ZoomIn,
    ZoomOut,
    ZoomToggle,
    SelectAll,
    SelectKind,
    Collector,
    Builder,
    LastAlert,
    Points,
    CancelLast,
    Pause,
    Mute,
}

pub const ACTIONS: usize = 28;

/// The unit abilities' actions, by slot (`Def::abilities`).
pub const ABILITIES: [Action; g2_sim::defs::MAX_ABILITIES] =
    [Action::Ability1, Action::Ability2, Action::Ability3, Action::Ability4];

use Action::*;

/// Every action, in the order of the enum: its name in the settings file and in texts
/// (`Keys::fill`), what the page calls it, and its usual key.
const TABLE: [(Action, &str, &str, KeyCode); ACTIONS] = [
    (Stop, "stop", "Stop", KeyCode::KeyH),
    (Hold, "hold", "Hold position", KeyCode::KeyJ),
    (Guard, "guard", "Guard a spot or a unit", KeyCode::KeyK),
    (Deploy, "deploy", "Deploy or transform", KeyCode::KeyT),
    (Ability1, "ability-1", "First ability", KeyCode::KeyR),
    (Ability2, "ability-2", "Second ability", KeyCode::KeyF),
    (Ability3, "ability-3", "Third ability", KeyCode::KeyC),
    (Ability4, "ability-4", "Fourth ability", KeyCode::KeyG),
    (Unload, "unload", "Everyone out", KeyCode::KeyU),
    (Queue, "queue", "Hold to queue, as Shift", KeyCode::KeyL),
    (Up, "up", "Look up", KeyCode::KeyW),
    (Down, "down", "Look down", KeyCode::KeyS),
    (Left, "left", "Look left", KeyCode::KeyA),
    (Right, "right", "Look right", KeyCode::KeyD),
    (TurnLeft, "turn-left", "Turn left", KeyCode::KeyQ),
    (TurnRight, "turn-right", "Turn right", KeyCode::KeyE),
    (ZoomIn, "zoom-in", "Zoom in", KeyCode::BracketRight),
    (ZoomOut, "zoom-out", "Zoom out", KeyCode::BracketLeft),
    (ZoomToggle, "zoom-toggle", "Closest view and back", KeyCode::Period),
    (SelectAll, "select-all", "Select all fighting units", KeyCode::KeyZ),
    (SelectKind, "select-kind", "Select more of the kind", KeyCode::KeyX),
    (Collector, "collector", "Next collector", KeyCode::Tab),
    (Builder, "builder", "Next idle constructor", KeyCode::KeyN),
    (LastAlert, "last-alert", "Go to the last attack", KeyCode::KeyV),
    (Points, "points", "General's points", KeyCode::KeyB),
    (CancelLast, "cancel-last", "Cancel the last in the queue", KeyCode::Backspace),
    (Pause, "pause", "Pause", KeyCode::Space),
    (Mute, "mute", "Mute", KeyCode::KeyM),
];

/// What the page groups them by.
pub const GROUPS: [(&str, std::ops::Range<usize>); 3] =
    [("Orders", 0..10), ("Camera", 10..19), ("Selection and match", 19..ACTIONS)];

impl Action {
    pub fn all() -> impl Iterator<Item = Action> {
        TABLE.iter().map(|t| t.0)
    }

    pub fn label(self) -> &'static str {
        TABLE[self as usize].2
    }

    fn name(self) -> &'static str {
        TABLE[self as usize].1
    }
}

/// The keys an action can have: their names in the settings file, and how they are shown.
const FREE: [(KeyCode, &str, &str); 58] = {
    use KeyCode::*;
    [
        (KeyA, "KeyA", "A"),
        (KeyB, "KeyB", "B"),
        (KeyC, "KeyC", "C"),
        (KeyD, "KeyD", "D"),
        (KeyE, "KeyE", "E"),
        (KeyF, "KeyF", "F"),
        (KeyG, "KeyG", "G"),
        (KeyH, "KeyH", "H"),
        (KeyI, "KeyI", "I"),
        (KeyJ, "KeyJ", "J"),
        (KeyK, "KeyK", "K"),
        (KeyL, "KeyL", "L"),
        (KeyM, "KeyM", "M"),
        (KeyN, "KeyN", "N"),
        (KeyO, "KeyO", "O"),
        (KeyP, "KeyP", "P"),
        (KeyQ, "KeyQ", "Q"),
        (KeyR, "KeyR", "R"),
        (KeyS, "KeyS", "S"),
        (KeyT, "KeyT", "T"),
        (KeyU, "KeyU", "U"),
        (KeyV, "KeyV", "V"),
        (KeyW, "KeyW", "W"),
        (KeyX, "KeyX", "X"),
        (KeyY, "KeyY", "Y"),
        (KeyZ, "KeyZ", "Z"),
        (Space, "Space", "Space"),
        (Tab, "Tab", "Tab"),
        (Backspace, "Backspace", "Backspace"),
        (BracketLeft, "BracketLeft", "["),
        (BracketRight, "BracketRight", "]"),
        (Semicolon, "Semicolon", ";"),
        (Quote, "Quote", "'"),
        (Backslash, "Backslash", "\\"),
        (IntlBackslash, "IntlBackslash", "<"),
        (Backquote, "Backquote", "`"),
        (Comma, "Comma", ","),
        (Period, "Period", "."),
        (Slash, "Slash", "/"),
        (Insert, "Insert", "Insert"),
        (Delete, "Delete", "Delete"),
        (Home, "Home", "Home"),
        (End, "End", "End"),
        (PageUp, "PageUp", "Page up"),
        (PageDown, "PageDown", "Page down"),
        (Numpad0, "Numpad0", "Num 0"),
        (Numpad1, "Numpad1", "Num 1"),
        (Numpad2, "Numpad2", "Num 2"),
        (Numpad3, "Numpad3", "Num 3"),
        (Numpad4, "Numpad4", "Num 4"),
        (Numpad5, "Numpad5", "Num 5"),
        (Numpad6, "Numpad6", "Num 6"),
        (Numpad7, "Numpad7", "Num 7"),
        (Numpad8, "Numpad8", "Num 8"),
        (Numpad9, "Numpad9", "Num 9"),
        (NumpadDecimal, "NumpadDecimal", "Num ."),
        (NumpadMultiply, "NumpadMultiply", "Num *"),
        (NumpadDivide, "NumpadDivide", "Num /"),
    ]
};

fn free(code: KeyCode) -> Option<&'static (KeyCode, &'static str, &'static str)> {
    FREE.iter().find(|f| f.0 == code)
}

/// A key, and the character it types on the player's keyboard, if they chose it themselves.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Key {
    code: KeyCode,
    types: Option<char>,
}

/// The player's keys, by action.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Keys([Key; ACTIONS]);

impl Default for Keys {
    fn default() -> Self {
        Keys(TABLE.map(|t| Key { code: t.3, types: None }))
    }
}

impl Keys {
    pub fn code(&self, a: Action) -> KeyCode {
        self.0[a as usize].code
    }

    /// The key as texts and buttons show it.
    pub fn shown(&self, a: Action) -> String {
        let k = self.0[a as usize];
        // A place whose name isn't a character (Space, the number pad) keeps that name.
        match (k.types, free(k.code)) {
            (Some(c), Some((.., name))) if name.len() == 1 => c.to_uppercase().collect(),
            (_, name) => name.map_or(String::new(), |n| n.2.to_owned()),
        }
    }

    /// Gives `a` the key `code`; whoever had it gets `a`'s old one, and is returned. `Err` for a
    /// key that isn't free to have.
    pub fn bind(&mut self, a: Action, code: KeyCode, types: Option<char>) -> Result<Option<Action>, ()> {
        free(code).ok_or(())?;
        let had = Action::all().find(|&o| o != a && self.code(o) == code);
        if let Some(o) = had {
            self.0[o as usize] = self.0[a as usize];
        }
        self.0[a as usize] = Key { code, types: types.filter(|c| c.is_alphanumeric() || c.is_ascii_punctuation()) };
        Ok(had)
    }

    /// The settings file's lines.
    pub fn save(&self) -> String {
        let usual = Keys::default();
        let mut out = String::new();
        for a in Action::all().filter(|&a| self.0[a as usize] != usual.0[a as usize]) {
            let k = self.0[a as usize];
            let code = free(k.code).map_or("", |f| f.1);
            out += &format!("key {} {code}", a.name());
            out.extend(k.types.into_iter().flat_map(|c| [' ', c]));
            out.push('\n');
        }
        out
    }

    /// Reads what follows `key` on one of them; what it doesn't know changes nothing.
    pub fn load(&mut self, line: &str) {
        let mut words = line.split_whitespace();
        let (Some(name), Some(code)) = (words.next(), words.next()) else { return };
        let types = words.next().and_then(|w| w.chars().next());
        let action = Action::all().find(|a| a.name() == name);
        if let (Some(a), Some(f)) = (action, FREE.iter().find(|f| f.1 == code)) {
            let _ = self.bind(a, f.0, types);
        }
    }

    /// `text` with every `{name}` of an action replaced by its key.
    pub fn fill(&self, text: &str) -> String {
        Action::all().fold(text.to_owned(), |t, a| {
            if t.contains('{') { t.replace(&format!("{{{}}}", a.name()), &self.shown(a)) } else { t }
        })
    }
}

/// The keyboard, asked by action.
#[derive(SystemParam)]
pub struct Pressed<'w> {
    pub keys: Res<'w, ButtonInput<KeyCode>>,
    settings: Option<Res<'w, crate::settings::Settings>>,
}

impl Pressed<'_> {
    fn code(&self, a: Action) -> KeyCode {
        self.settings.as_ref().map_or(TABLE[a as usize].3, |s| s.keys.code(a))
    }

    pub fn just(&self, a: Action) -> bool {
        self.keys.just_pressed(self.code(a))
    }

    pub fn held(&self, a: Action) -> bool {
        self.keys.pressed(self.code(a))
    }

    pub fn shift(&self) -> bool {
        self.keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight])
    }
}

/// Keys held along with others, or that mean something of their own: not an answer to "press a
/// key".
pub fn modifier(code: KeyCode) -> bool {
    use KeyCode::*;
    matches!(
        code,
        ShiftLeft | ShiftRight | ControlLeft | ControlRight | AltLeft | AltRight | SuperLeft | SuperRight | CapsLock
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unique(k: &Keys) -> bool {
        Action::all().all(|a| Action::all().all(|b| a == b || k.code(a) != k.code(b)))
    }

    #[test]
    fn the_table_is_in_the_enums_order_and_no_key_is_used_twice() {
        for (i, t) in TABLE.iter().enumerate() {
            assert_eq!(t.0 as usize, i, "{:?}", t.0);
            assert!(free(t.3).is_some(), "{:?}: a usual key must be one that can be chosen", t.0);
        }
        assert!(unique(&Keys::default()));
        assert!(GROUPS.iter().flat_map(|g| g.1.clone()).eq(0..ACTIONS), "every action is on the page once");
    }

    /// Taking another action's key trades the two; keys the game needs can't be had.
    #[test]
    fn a_taken_key_is_traded() {
        let mut k = Keys::default();
        assert_eq!(k.bind(Stop, KeyCode::KeyK, Some('k')), Ok(Some(Guard)));
        assert_eq!((k.shown(Stop), k.shown(Guard)), ("K".into(), "H".into()));
        assert_eq!(k.bind(Hold, KeyCode::KeyP, None), Ok(None));
        for code in [KeyCode::Escape, KeyCode::Digit1, KeyCode::F1, KeyCode::ArrowUp, KeyCode::ShiftLeft] {
            assert_eq!(k.bind(Hold, code, None), Err(()), "{code:?}");
        }
        assert_eq!(k.code(Hold), KeyCode::KeyP);
        assert!(unique(&k));
    }

    /// Whatever was chosen reads back the same, through a chain of trades too; nonsense and a
    /// file edited by hand never leave two actions on one key.
    #[test]
    fn saved_keys_read_back() {
        let mut k = Keys::default();
        k.bind(Stop, KeyCode::KeyK, None).unwrap();
        k.bind(Guard, KeyCode::KeyZ, Some('y')).unwrap();
        k.bind(Mute, KeyCode::Numpad5, Some('5')).unwrap();
        k.bind(SelectAll, KeyCode::KeyM, None).unwrap();
        assert_eq!((k.shown(Guard), k.shown(Mute)), ("Y".into(), "Num 5".into()));
        let read = |text: &str| {
            let mut back = Keys::default();
            text.lines().for_each(|l| back.load(l.strip_prefix("key ").unwrap()));
            back
        };
        assert_eq!(read(&k.save()), k);
        assert_eq!(Keys::default().save(), "");
        assert_eq!(read("key dance KeyA\nkey stop Escape\nkey hold\nkey "), Keys::default());
        assert!(unique(&read("key stop KeyA\nkey hold KeyA\nkey guard KeyA")));
    }

    #[test]
    fn texts_name_the_players_keys() {
        let mut k = Keys::default();
        k.bind(Stop, KeyCode::KeyP, None).unwrap();
        assert_eq!(k.fill("{stop} stops, {builder} finds"), "P stops, N finds");
    }
}
