//! What a frame measures: its luminance on a 200 cd/m2 screen, and how often a video flashes. Every render is measured with
//! these.

use std::sync::LazyLock;

use waveform_core::np::{self, Mode};

/// A thumbnail's size: plenty for statistics, and cheap enough to do on every frame of a real render.
pub const W: usize = 160;
pub const H: usize = 90;
/// The flash check's grid.
pub const CELLS: usize = 144;

/// 8 bit code -> cd/m2 on a 200 cd/m2 screen.
static LIN: LazyLock<[f32; 256]> = LazyLock::new(|| std::array::from_fn(|c| ((c as f64 / 255.0).powf(2.2) * 200.0) as f32));
const WEIGHTS: [f32; 3] = [0.2126, 0.7152, 0.0722];

/// A rendered frame (what Engine::frame returns) as 160 x 90 RGB, nearest neighbour.
pub fn thumb(frame: &[u8], w: usize, h: usize) -> Vec<[u8; 3]> {
    let cols: Vec<usize> = (0..W).map(|x| x * w / W).collect();
    (0..H).flat_map(|y| cols.iter().map(move |x| (y * h / H * w + x) * 3)).map(|at| [frame[at], frame[at + 1], frame[at + 2]]).collect()
}

fn weigh(p: [f32; 3]) -> f32 {
    (p[0] * WEIGHTS[0] + p[1] * WEIGHTS[1]) + p[2] * WEIGHTS[2]
}

/// Luma of each pixel, 0..255.
pub fn luma(px: &[[u8; 3]]) -> Vec<f32> {
    px.iter().map(|p| weigh(p.map(f32::from))).collect()
}

/// Each pixel as light, cd/m2 a channel.
pub fn light(px: &[[u8; 3]]) -> Vec<[f32; 3]> {
    px.iter().map(|p| p.map(|c| LIN[c as usize])).collect()
}

/// The mean of each cell of a 16 x 9 grid.
pub fn cells(v: &[f32]) -> [f32; CELLS] {
    std::array::from_fn(|k| {
        let (cy, cx) = (k / 16, k % 16);
        let sum = (0..10).fold(0.0f32, |sum, r| sum + np::pairwise_sum(&v[((cy * 10 + r) * W + cx * 10)..][..10]));
        sum / 100.0
    })
}

/// One row of flash_rate()'s input from a thumb(): luminance of a 16 x 9 grid, cd/m2.
pub fn luminance_cells(px: &[[u8; 3]]) -> [f32; CELLS] {
    cells(&light(px).into_iter().map(weigh).collect::<Vec<f32>>())
}

/// One row of flash_rate()'s input for saturated red, which the guideline limits on its own: the mean of each cell's red over its
/// green and blue, x320 on a 0..1 scale, where red is saturated (R / (R + G + B) of 0.8 or more). It has no ceiling.
pub fn red_cells(light: &[[f32; 3]]) -> [f32; CELLS] {
    cells(&light.iter().map(|&[r, g, b]| if r >= 0.8 * (r + g + b) { (r - g - b).max(0.0) * 1.6 } else { 0.0 }).collect::<Vec<f32>>())
}

/// What the flash check keeps of a video, a row a frame, and what it says at the end.
#[derive(Default)]
pub struct Flashes {
    /// luminance of a 16 x 9 grid, cd/m2
    pub lum: Vec<[f32; CELLS]>,
    red: Vec<[f32; CELLS]>,
}

impl Flashes {
    pub fn add(&mut self, px: &[[u8; 3]]) {
        let light = light(px);
        self.lum.push(cells(&weighed(&light)));
        self.red.push(red_cells(&light));
    }

    /// Per frame, in the second that starts there: wide flashes, and wide flashes of saturated red. More than 3 of either fails.
    pub fn rates(&self, fps: usize) -> (Vec<f64>, Vec<f64>) {
        (flash_rate(&self.lum, fps, 160.0), flash_rate(&self.red, fps, f32::INFINITY))
    }
}

/// The luminance of light, cd/m2.
pub fn weighed(light: &[[f32; 3]]) -> Vec<f32> {
    light.iter().map(|&p| weigh(p)).collect()
}

/// Per frame: wide flashes in the second that starts there. More than 3 fails.
///
/// rows: luminance in cd/m2 on a 200 cd/m2 screen, a frame a row. The definition is the broadcast photosensitivity guideline
/// (ITU-R BT.1702, Ofcom, WCAG 2.3.1): a flash is a pair of opposing changes of 20 cd/m2 or more whose darker state is below
/// `ceiling` (160 cd/m2), and it counts when more than a quarter of the picture does it together (within 0.1 s). Swings are
/// found per cell with hysteresis, so a rise spread over several frames counts once and swings alternate by construction.
pub fn flash_rate(rows: &[[f32; CELLS]], fps: usize, ceiling: f32) -> Vec<f64> {
    let n = rows.len();
    let (mut hi, mut lo, mut state) = (rows[0], rows[0], [0i8; CELLS]); // state: direction of the cell's last swing
    let (mut ups, mut downs) = (vec![0.0f64; n], vec![0.0f64; n]); // share of the picture completing a swing
    for t in 1..n {
        let (mut up, mut down) = (0, 0);
        for k in 0..CELLS {
            let x = rows[t][k];
            hi[k] = hi[k].max(x);
            lo[k] = lo[k].min(x);
            if state[k] >= 0 && x <= hi[k] - 20.0 && x < ceiling {
                (down, state[k], lo[k]) = (down + 1, -1, x);
            } else if state[k] <= 0 && x >= lo[k] + 20.0 && lo[k] < ceiling {
                (up, state[k], hi[k]) = (up + 1, 1, x);
            }
        }
        (ups[t], downs[t]) = (f64::from(up) / CELLS as f64, f64::from(down) / CELLS as f64);
    }
    let wide = |share: &[f64]| -> Vec<bool> {
        // frames where a wide swing begins
        let kernel = vec![1.0; ((0.1 * fps as f64).round_ties_even() as usize).max(3)];
        let on: Vec<bool> = np::convolve(share, &kernel, Mode::Same).iter().map(|v| *v > 0.25).collect();
        (0..n).map(|i| i > 0 && on[i] && !on[i - 1]).collect()
    };
    let (ups, downs) = (wide(&ups), wide(&downs));
    let mut c = vec![0.0f64];
    for (u, d) in ups.iter().zip(&downs) {
        c.push(c[c.len() - 1] + f64::from(u8::from(*u || *d)));
    }
    (0..n).map(|i| (c[(i + fps).min(n)] - c[i]) / 2.0).collect() // two opposing swings make one flash
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Five flashes a second of a red too dark to count as light (11 cd/m2) are red flashes all the same; the same swing of a grey is
    /// none, and a steady red is none.
    #[test]
    fn red_flashes_count_on_their_own() {
        let rates = |on: [u8; 3], off: [u8; 3]| {
            let mut f = Flashes::default();
            for i in 0..90 {
                f.add(&vec![if i / 3 % 2 == 0 { on } else { off }; W * H]);
            }
            let (light, red) = f.rates(30);
            let most = |v: Vec<f64>| v.into_iter().fold(0.0, f64::max);
            (most(light), most(red))
        };
        assert_eq!(rates([140, 0, 0], [0, 0, 0]), (0.0, 5.0));
        assert_eq!(rates([68, 68, 68], [0, 0, 0]), (0.0, 0.0));
        assert_eq!(rates([140, 0, 0], [140, 0, 0]), (0.0, 0.0));
        assert_eq!(rates([255, 255, 255], [0, 0, 0]), (5.0, 0.0));
    }
}
