//! The foreground saver has exclusive use of the alternate screen. The Mac
//! companion runs independently and never writes to a shell.
mod cells;
use std::io::{self, IsTerminal, Write};
use std::os::unix::process::CommandExt;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use terminal_vibes::{SCENES, frame};

const HELP: &str = "terminal-vibes — a living ocean in your terminal

  terminal-vibes [--scene NAME] [--seconds N] [--fps 1..30] [--speed 0.1..4]
  terminal-vibes background [--scene NAME] [--idle SECONDS] [--opacity 0.02..0.5]
  terminal-vibes behind [--scene NAME] [--idle SECONDS]
  terminal-vibes status | stop

The saver cycles every 14 seconds. Space pauses, n/p changes scene,
a resumes cycling, and any other key returns to your shell.
Use --ratio 0.5 to set cell width / height manually.

Mac only: background uses a click-through tint over Terminal.app.
Behind draws under translucent profiles. Both leave your settings alone.

Scenes: jellyfish, shark, bloom, clownfish, rays, whale, curl, colony, all";

static STOP: AtomicBool = AtomicBool::new(false);
extern "C" fn finish(_: i32) {
    STOP.store(true, Ordering::Relaxed);
}
struct Screen(libc::termios);
impl Screen {
    fn enter() -> io::Result<Self> {
        if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
            return Err(io::Error::other("open a terminal to run the screensaver"));
        }
        // SAFETY: stdin is a TTY. Keep the original attributes for Drop, and
        // handle termination signals by asking the render loop to unwind.
        unsafe {
            let mut saved = std::mem::zeroed();
            if libc::tcgetattr(0, &mut saved) != 0 {
                return Err(io::Error::last_os_error());
            }
            for signal in [
                libc::SIGINT,
                libc::SIGTERM,
                libc::SIGHUP,
                libc::SIGQUIT,
                libc::SIGTSTP,
            ] {
                libc::signal(signal, finish as *const () as libc::sighandler_t);
            }
            let mut raw = saved;
            libc::cfmakeraw(&mut raw);
            raw.c_cc[libc::VMIN] = 0;
            raw.c_cc[libc::VTIME] = 0;
            if libc::tcsetattr(0, libc::TCSANOW, &raw) != 0 {
                return Err(io::Error::last_os_error());
            }
            let guard = Self(saved);
            io::stdout().write_all(b"\x1b[?1049h\x1b[?25l\x1b[0m\x1b[2J")?;
            Ok(guard)
        }
    }
    fn dimensions(&self) -> (usize, usize, f64) {
        let mut ws: libc::winsize = unsafe { std::mem::zeroed() };
        if unsafe { libc::ioctl(1, libc::TIOCGWINSZ, &mut ws) } != 0
            || ws.ws_col == 0
            || ws.ws_row == 0
        {
            return (80, 24, 0.5);
        }
        let (w, h) = (usize::from(ws.ws_col), usize::from(ws.ws_row));
        let ratio = f64::from(ws.ws_xpixel) * h as f64 / (f64::from(ws.ws_ypixel) * w as f64);
        (
            w,
            h,
            if (0.25..=1.0).contains(&ratio) {
                ratio
            } else {
                0.5
            },
        )
    }
}
impl Drop for Screen {
    fn drop(&mut self) {
        let mut out = io::stdout().lock();
        let _ = out.write_all(b"\x1b[?2026l\x1b[0m\x1b[?7h\x1b[?25h\x1b[?1049l");
        let _ = out.flush();
        unsafe {
            // Drop any remaining bytes of the quit key (or a paste) instead
            // of handing them to the shell as pending canonical input.
            libc::tcsetattr(0, libc::TCSAFLUSH, &self.0);
        }
    }
}
fn number(s: &str, min: f64, max: f64) -> io::Result<f64> {
    s.parse()
        .ok()
        .filter(|n| (min..=max).contains(n))
        .ok_or_else(|| io::Error::other(format!("expected a number between {min} and {max}")))
}
fn run() -> io::Result<()> {
    let mut args = std::env::args().skip(1).peekable();
    let mode = match args.peek().map(|s| s.as_str()) {
        Some("background" | "behind" | "stop" | "status") => args.next().unwrap(),
        Some("--help" | "-h" | "help") => {
            println!("{HELP}");
            return Ok(());
        }
        Some("--version" | "-V") => {
            println!("terminal-vibes {}", env!("CARGO_PKG_VERSION"));
            return Ok(());
        }
        _ => "saver".into(),
    };
    let native = mode == "background" || mode == "behind";
    let mut scene = None;
    let mut fps = if native { 15. } else { 12. };
    let mut speed = 1.;
    let mut opacity = if mode == "behind" { 1. } else { 0.24 };
    let mut idle = 0.;
    let mut seconds = f64::INFINITY;
    let mut ratio = None;
    while let Some(key) = args.next() {
        let val = args
            .next()
            .ok_or_else(|| io::Error::other(format!("missing value for {key}")))?;
        match key.as_str() {
            "--scene" if native || mode == "saver" => {
                scene = if val == "all" {
                    None
                } else {
                    Some(
                        SCENES
                            .iter()
                            .position(|s| s.0 == val)
                            .ok_or_else(|| io::Error::other("unknown scene, see --help"))?,
                    )
                }
            }
            "--fps" if native || mode == "saver" => fps = number(&val, 1., 30.)?,
            "--speed" if native || mode == "saver" => speed = number(&val, 0.1, 4.)?,
            "--opacity" if mode == "background" => opacity = number(&val, 0.02, 0.5)?,
            "--idle" if native => idle = number(&val, 0., 86400.)?,
            "--ratio" if mode == "saver" => ratio = Some(number(&val, 0.2, 1.)?),
            "--seconds" if mode == "saver" => seconds = number(&val, 0.01, 86400.)?,
            _ => {
                return Err(io::Error::other(format!(
                    "unsupported option {key}, see --help"
                )));
            }
        }
    }
    if mode != "saver" {
        let helper = std::env::current_exe()?.with_file_name("terminal-vibes-mac");
        if !cfg!(target_os = "macos") || !helper.is_file() {
            return Err(io::Error::other(
                "the Terminal.app companion requires macOS and make install",
            ));
        }
        return Err(Command::new(helper)
            .arg(mode)
            .arg(scene.map_or(-1, |i| i as i32).to_string())
            .arg(opacity.to_string())
            .arg(idle.to_string())
            .arg(fps.to_string())
            .arg(speed.to_string())
            .exec());
    }
    let screen = Screen::enter()?;
    let mut out = io::stdout().lock();
    let interval = Duration::from_secs_f64(1. / fps);
    let start = Instant::now();
    let mut previous = start;
    let mut clock = 0.;
    let mut frozen = false;
    let mut last = None;
    let mut redraw = true;
    while !STOP.load(Ordering::Relaxed) && start.elapsed().as_secs_f64() < seconds {
        let now = Instant::now();
        if !frozen {
            clock += now.duration_since(previous).as_secs_f64() * speed;
        }
        previous = now;
        let (w, h, r) = screen.dimensions();
        if last != Some((w, h)) {
            out.write_all(b"\x1b[48;2;3;10;24m\x1b[2J")?;
            last = Some((w, h));
            redraw = true;
        }
        if !frozen || redraw {
            let rgb = frame(scene.map(|i| SCENES[i].1), clock);
            cells::draw(&mut out, &rgb, (w, h), ratio.unwrap_or(r))?;
            redraw = false;
        }
        let wait = interval
            .saturating_sub(now.elapsed())
            .as_secs_f64()
            .min((seconds - start.elapsed().as_secs_f64()).max(0.));
        let mut fd = libc::pollfd {
            fd: 0,
            events: libc::POLLIN,
            revents: 0,
        };
        let ready = unsafe { libc::poll(&mut fd, 1, (wait * 1000.).ceil() as i32) };
        if ready < 0 {
            let error = io::Error::last_os_error();
            if error.kind() == io::ErrorKind::Interrupted {
                continue;
            }
            return Err(error);
        }
        if ready > 0 {
            let mut input = [0u8; 64];
            let n = unsafe { libc::read(0, input.as_mut_ptr().cast(), input.len()) };
            if n <= 0 {
                break;
            }
            match &input[..n as usize] {
                b" " => frozen = !frozen,
                b"a" => {
                    scene = None;
                    clock = 0.;
                }
                key @ (b"n" | b"p" | b"\x1b[C" | b"\x1b[D") => {
                    let i = scene.unwrap_or((clock / 14.) as usize % SCENES.len());
                    let delta = if key == b"n" || key == b"\x1b[C" {
                        1
                    } else {
                        SCENES.len() - 1
                    };
                    scene = Some((i + delta) % SCENES.len());
                    clock = 0.;
                }
                _ => break,
            }
            redraw = true;
        }
    }
    Ok(())
}
fn main() {
    if let Err(e) = run() {
        eprintln!("terminal-vibes: {e}");
        std::process::exit(1);
    }
}
