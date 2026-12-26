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
                ClientMsg::Ctrl { .. } | ClientMsg::Auth { .. } => Ok(()),
            };
            if let Err(err) = result {
                eprintln!("input failed: {err}");
            }
        }
    });
    tx
}
