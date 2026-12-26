use serde::{Deserialize, Serialize};

/// Messages sent from the phone to an agent. x and y are 0.0..=1.0.
#[derive(Debug, Serialize, Deserialize, PartialEq)]
#[serde(tag = "t", rename_all = "lowercase")]
pub enum ClientMsg {
    Auth { token: String },
    Move { x: f32, y: f32 },
    Down,
    Up,
    RightClick,
    Scroll { dy: i32 },
    Text { s: String },
    Key { k: SpecialKey },
    /// A key with modifiers, sent as one message so nothing stays held down.
    Chord { mods: Vec<String>, key: String },
    /// Ctrl plus a letter, for copy, paste and similar shortcuts.
    Ctrl { c: char },
}

#[derive(Debug, Serialize, Deserialize, PartialEq, Clone, Copy)]
pub enum SpecialKey {
    Enter,
    Backspace,
    Tab,
    Escape,
    Delete,
    Up,
    Down,
    Left,
    Right,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_move() {
        let m: ClientMsg = serde_json::from_str(r#"{"t":"move","x":0.5,"y":1.0}"#).unwrap();
        assert_eq!(m, ClientMsg::Move { x: 0.5, y: 1.0 });
    }

    #[test]
    fn rejects_unknown() {
        assert!(serde_json::from_str::<ClientMsg>(r#"{"t":"shell"}"#).is_err());
    }
}
