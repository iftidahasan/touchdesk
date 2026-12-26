use enigo::{Axis, Button, Coordinate, Direction, Enigo, Key, Keyboard, Mouse, Settings};
use protocol::{ClientMsg, SpecialKey};
use std::{sync::mpsc, thread};

/// Events arrive with the current screen size so positions can be scaled.
pub type Event = (ClientMsg, u32, u32);

pub fn start() -> mpsc::Sender<Event> {
    let (tx, rx) = mpsc::channel::<Event>();
    thread::spawn(move || {
        let mut e = Enigo::new(&Settings::default()).expect("cannot open input device");
        for (msg, w, h) in rx {
            let result = match msg {
                ClientMsg::Move { x, y } => e.move_mouse(
                    (x.clamp(0.0, 1.0) * w.saturating_sub(1) as f32) as i32,
                    (y.clamp(0.0, 1.0) * h.saturating_sub(1) as f32) as i32,
                    Coordinate::Abs,
                ),
                ClientMsg::Down => e.button(Button::Left, Direction::Press),
                ClientMsg::Up => e.button(Button::Left, Direction::Release),
                ClientMsg::RightClick => e.button(Button::Right, Direction::Click),
                ClientMsg::Scroll { dy } => e.scroll(dy.clamp(-10, 10), Axis::Vertical),
                ClientMsg::Text { s } => e.text(&s),
                ClientMsg::Key { k } => {
                    let key = match k {
                        SpecialKey::Enter => Key::Return,
                        SpecialKey::Backspace => Key::Backspace,
                        SpecialKey::Tab => Key::Tab,
                        SpecialKey::Escape => Key::Escape,
                        SpecialKey::Delete => Key::Delete,
                        SpecialKey::Up => Key::UpArrow,
                        SpecialKey::Down => Key::DownArrow,
                        SpecialKey::Left => Key::LeftArrow,
                        SpecialKey::Right => Key::RightArrow,
                    };
                    e.key(key, Direction::Click)
                }
                ClientMsg::Ctrl { c } if c.is_ascii_lowercase() => e
                    .key(Key::Control, Direction::Press)
                    .and_then(|_| e.key(Key::Unicode(c), Direction::Click))
                    .and(e.key(Key::Control, Direction::Release)),
                ClientMsg::Ctrl { .. } => Ok(()),
                ClientMsg::Chord { mods, key } => chord(&mut e, &mods, &key),
                ClientMsg::Auth { .. } => Ok(()),
            };
            if let Err(err) = result {
                eprintln!("input failed: {err}");
            }
        }
    });
    tx
}

fn named(name: &str) -> Option<Key> {
    Some(match name {
        "Control" => Key::Control, "Alt" => Key::Alt, "Shift" => Key::Shift, "Super" => Key::Meta,
        "Enter" => Key::Return, "Backspace" => Key::Backspace, "Tab" => Key::Tab,
        "Escape" => Key::Escape, "Delete" => Key::Delete, "Home" => Key::Home, "End" => Key::End,
        "PageUp" => Key::PageUp, "PageDown" => Key::PageDown, "Up" => Key::UpArrow,
        "Down" => Key::DownArrow, "Left" => Key::LeftArrow, "Right" => Key::RightArrow,
        "F1" => Key::F1, "F2" => Key::F2, "F3" => Key::F3, "F4" => Key::F4,
        "F5" => Key::F5, "F6" => Key::F6, "F7" => Key::F7, "F8" => Key::F8,
        "F9" => Key::F9, "F10" => Key::F10, "F11" => Key::F11, "F12" => Key::F12,
        _ => {
            let mut chars = name.chars();
            let c = chars.next()?;
            if chars.next().is_some() {
                return None;
            }
            Key::Unicode(c)
        }
    })
}

fn chord(e: &mut Enigo, mods: &[String], key: &str) -> Result<(), enigo::InputError> {
    let Some(key) = named(key) else { return Ok(()) };
    let mods: Vec<Key> = mods.iter().take(4).filter_map(|m| named(m)).collect();
    let mut result = Ok(());
    for m in &mods {
        result = result.and(e.key(*m, Direction::Press));
    }
    result = result.and(e.key(key, Direction::Click));
    for m in mods.iter().rev() {
        result = result.and(e.key(*m, Direction::Release));
    }
    result
}
