//! Pipe raw RGB frames to ffmpeg. See media/preview.sh.
use std::io::{self, Write};
use terminal_vibes::{SCENES, frame};
fn main() -> io::Result<()> {
    let mut out = io::stdout().lock();
    let args: Vec<_> = std::env::args().skip(1).collect();
    let count: usize = args[0].parse().unwrap();
    let fps: f64 = args[1].parse().unwrap();
    for name in &args[2..] {
        let selected = if name == "all" {
            None
        } else {
            Some(
                SCENES
                    .iter()
                    .find(|s| s.0 == name)
                    .expect("unknown scene")
                    .1,
            )
        };
        for i in 0..count {
            out.write_all(&frame(selected, 1.3 + i as f64 / fps))?;
        }
    }
    Ok(())
}
