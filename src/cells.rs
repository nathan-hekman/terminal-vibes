//! Adapted from OpenAI Codex (Apache-2.0). Retains the two-color quadrant fitter.
use std::io::{self, Write};
use terminal_vibes::{HEIGHT, WIDTH};
const ABYSS: Rgb = [3, 10, 24];
const QUADRANTS: [char; 16] = [
    ' ', '▘', '▝', '▀', '▖', '▌', '▞', '▛', '▗', '▚', '▐', '▜', '▄', '▙', '▟', '█',
];

type Rgb = [u8; 3];

fn average(frame: &[u8], x: usize, y: usize, width: usize, height: usize) -> Rgb {
    let x0 = x * WIDTH / width;
    let y0 = y * HEIGHT / height;
    let x1 = ((x + 1) * WIDTH / width).max(x0 + 1);
    let y1 = ((y + 1) * HEIGHT / height).max(y0 + 1);
    let count = (x1 - x0) * (y1 - y0);
    let mut sum = [0_usize; 3];
    for row in y0..y1 {
        for col in x0..x1 {
            let offset = (row * WIDTH + col) * 3;
            for channel in 0..3 {
                sum[channel] += usize::from(frame[offset + channel]);
            }
        }
    }
    sum.map(|total| ((total + count / 2) / count) as u8)
}

struct Cell {
    mask: u8,
    ink: Rgb,
    paper: Rgb,
}

fn lightness(color: Rgb) -> u16 {
    let [r, g, b] = color.map(u16::from);
    2 * r + 5 * g + b
}

fn quadrant(colors: [Rgb; 4]) -> Cell {
    let mut cell = Cell {
        mask: 0,
        ink: ABYSS,
        paper: colors[0],
    };
    if colors.iter().all(|pixel| *pixel == colors[0]) {
        return cell;
    }
    let mut error = i32::MAX;
    // Try each two-ink partition, keeping the bottom right in the background.
    for mask in 1..8 {
        let group = |quadrant: usize| (usize::from(mask) >> quadrant) & 1;
        let mut counts = [0; 2];
        let mut sums = [[0; 3]; 2];
        for (index, color) in colors.iter().enumerate() {
            let group = group(index);
            counts[group] += 1;
            for (sum, value) in sums[group].iter_mut().zip(color) {
                *sum += u16::from(*value);
            }
        }
        let inks: [Rgb; 2] = std::array::from_fn(|group| {
            sums[group].map(|total| ((total + counts[group] / 2) / counts[group]) as u8)
        });
        let distance = colors
            .iter()
            .enumerate()
            .map(|(index, color)| {
                let [r, g, b] = inks[group(index)].map(i32::from);
                let [cr, cg, cb] = color.map(i32::from);
                2 * (r - cr).pow(2) + 3 * (g - cg).pow(2) + (b - cb).pow(2)
            })
            .sum::<i32>();
        if distance < error {
            error = distance;
            cell = Cell {
                mask,
                ink: inks[1],
                paper: inks[0],
            };
        }
    }
    cell
}

/// Two horizontal and two vertical samples per terminal cell. Fit the 5:3 scene
/// without stretching the animals, then bracket the frame for synchronized updates.
pub fn draw(
    out: &mut impl Write,
    frame: &[u8],
    size: (usize, usize),
    ratio: f64,
) -> io::Result<()> {
    let (cols, rows) = size;
    let width = cols
        .min((rows as f64 * 5. / (3. * ratio)).round() as usize)
        .clamp(1, WIDTH);
    let height = rows
        .min((width as f64 * ratio * 0.6).round() as usize)
        .clamp(1, HEIGHT);
    let mut fg = None;
    let mut bg = None;
    let mut buf = Vec::with_capacity(width * height * 22);
    write!(buf, "\x1b[?2026h\x1b[?7l")?;
    for y in 0..height {
        write!(
            buf,
            "\x1b[{};{}H",
            1 + (rows - height) / 2 + y,
            1 + (cols - width) / 2
        )?;
        for x in 0..width {
            let mut cell = quadrant(std::array::from_fn(|i| {
                average(
                    frame,
                    2 * x + (i & 1),
                    2 * y + (i >> 1),
                    2 * width,
                    2 * height,
                )
            }));
            if cell.mask != 0 && lightness(cell.paper) > lightness(cell.ink) {
                cell.mask ^= 15;
                std::mem::swap(&mut cell.ink, &mut cell.paper);
            }
            if cell.mask != 0 && fg != Some(cell.ink) {
                let [r, g, b] = cell.ink;
                write!(buf, "\x1b[38;2;{r};{g};{b}m")?;
                fg = Some(cell.ink);
            }
            if bg != Some(cell.paper) {
                let [r, g, b] = cell.paper;
                write!(buf, "\x1b[48;2;{r};{g};{b}m")?;
                bg = Some(cell.paper);
            }
            write!(buf, "{}", QUADRANTS[cell.mask as usize])?;
        }
    }
    buf.extend_from_slice(b"\x1b[0m\x1b[?7h\x1b[?2026l");
    out.write_all(&buf)?;
    out.flush()
}
