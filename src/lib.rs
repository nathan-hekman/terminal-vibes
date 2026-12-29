//! A time-driven renderer shared by the terminal and the Mac companion.
mod ocean;
pub const WIDTH: usize = ocean::WIDTH;
pub const HEIGHT: usize = ocean::HEIGHT;
pub const FRAME_BYTES: usize = WIDTH * HEIGHT * 3;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Scene {
    Jellyfish,
    Bloom,
    Rays,
    Colony,
    Curl,
    Shark,
    Whale,
    Clownfish,
}

pub const SCENES: &[(&str, Scene)] = &[
    ("jellyfish", Scene::Jellyfish),
    ("shark", Scene::Shark),
    ("bloom", Scene::Bloom),
    ("clownfish", Scene::Clownfish),
    ("rays", Scene::Rays),
    ("whale", Scene::Whale),
    ("curl", Scene::Curl),
    ("colony", Scene::Colony),
];

pub fn frame(selection: Option<Scene>, seconds: f64) -> Vec<u8> {
    let water = (seconds % 86400.) as f32;
    if let Some(scene) = selection {
        return ocean::render(scene, water, water);
    }
    const HOLD: f64 = 14.;
    const FADE: f64 = 2.4;
    let slot = (seconds / HOLD) as usize % SCENES.len();
    let age = seconds % HOLD;
    let mut pixels = ocean::render(SCENES[slot].1, (age + FADE) as f32, water);
    if age > HOLD - FADE {
        let next_age = age - (HOLD - FADE);
        let next = ocean::render(SCENES[(slot + 1) % SCENES.len()].1, next_age as f32, water);
        let k = (next_age / FADE) as f32;
        let k = k * k * (3. - 2. * k);
        for (a, b) in pixels.iter_mut().zip(next) {
            *a = (f32::from(*a) * (1. - k) + f32::from(b) * k).round() as u8;
        }
    }
    pixels
}

/// Render premultiplied RGBA. Thin out dark water in overlay mode so terminal
/// text stays bright. Feather the edges where the scene meets the side margins.
///
/// # Safety
/// `dest` must point to writable storage of at least `capacity` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vibes_render(
    dest: *mut u8,
    capacity: usize,
    index: i32,
    time: f64,
    overlay: bool,
) -> bool {
    if dest.is_null() || capacity < WIDTH * HEIGHT * 4 || !time.is_finite() || time < 0.0 {
        return false;
    }
    let scene = match index {
        -1 => None,
        n => match SCENES.get(n as usize) {
            Some(s) => Some(s.1),
            None => return false,
        },
    };
    let rgb = frame(scene, time);
    let out = unsafe { std::slice::from_raw_parts_mut(dest, WIDTH * HEIGHT * 4) };
    for (i, (src, pixel)) in rgb.chunks_exact(3).zip(out.chunks_exact_mut(4)).enumerate() {
        let x = i % WIDTH;
        let y = i / WIDTH;
        let a = if overlay {
            let edge = (x.min(WIDTH - 1 - x) as f32 / 18.)
                .min(y.min(HEIGHT - 1 - y) as f32 / 12.)
                .min(1.);
            let brightness = f32::from(src[0].max(src[1]).max(src[2]));
            (edge * (brightness * 2.35 - 55.).clamp(12., 255.)).round() as u16
        } else {
            255
        };
        for k in 0..3 {
            pixel[k] = ((u16::from(src[k]) * a + 127) / 255) as u8;
        }
        pixel[3] = a as u8;
    }
    true
}
