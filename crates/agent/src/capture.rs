use std::{thread, time::Duration};
use tokio::sync::watch;

#[derive(Clone, Default)]
pub struct Frame {
    pub width: u32,
    pub height: u32,
    pub jpeg: Vec<u8>,
}

/// Captures the first monitor on its own thread and publishes the latest frame.
pub fn start() -> watch::Receiver<Frame> {
    let (tx, rx) = watch::channel(Frame::default());
    thread::spawn(move || loop {
        // Skip capture while nobody is watching.
        if tx.receiver_count() > 1 {
            match grab() {
                Ok(f) => {
                    // Unchanged screens are not sent again.
                    tx.send_if_modified(|old| {
                        let changed = old.jpeg != f.jpeg;
                        if changed {
                            *old = f;
                        }
                        changed
                    });
                }
                Err(e) => eprintln!("capture failed: {e}"),
            }
        }
        thread::sleep(Duration::from_millis(100));
    });
    rx
}

fn grab() -> Result<Frame, Box<dyn std::error::Error>> {
    let monitor = xcap::Monitor::all()?.into_iter().next().ok_or("no monitor")?;
    let img = monitor.capture_image()?;
    let (width, height) = img.dimensions();
    let mut jpeg = Vec::new();
    jpeg_encoder::Encoder::new(&mut jpeg, 60).encode(
        &img.into_raw(),
        width.try_into()?,
        height.try_into()?,
        jpeg_encoder::ColorType::Rgba,
    )?;
    Ok(Frame { width, height, jpeg })
}
