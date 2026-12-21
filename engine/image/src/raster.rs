//! FreeType's anti-aliased rasterizer (src/smooth/ftgrays.c and ftsmooth.c, 2.14.3): the exact area each pixel of a
//! glyph's outline covers, in its own fixed point, so that a glyph comes out as Pillow draws it, to the bit.
//!
//! The outline is in 26.6 pixels, y up, and already moved so that its bitmap's lower left corner is at (0, 0). FreeType
//! draws it in bands with linked lists of cells to stay in a small buffer; the sums it ends with are the same for a
//! plain array of cells, which this keeps.

const BITS: u32 = 8;
const ONE: i32 = 1 << BITS;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pt {
    pub x: i32,
    pub y: i32,
}

/// What a point of a contour is: on the curve, the control point of a quadratic curve (two in a row have an on-curve point
/// halfway between them that the font does not spell out), or one of the two of a cubic curve.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tag {
    On,
    Conic,
    Cubic,
}

pub type Contour = Vec<(Pt, Tag)>;

struct Worker {
    w: i32,
    h: i32,
    cells: Vec<(i32, i32)>, // (cover, area), w + 1 a row: the first is what lies left of the bitmap
    cell: Option<usize>,
    x: i32,
    y: i32,
}

fn trunc(x: i32) -> i32 {
    x >> BITS
}

fn fract(x: i32) -> i32 {
    x & (ONE - 1)
}

/// FT_UDIV after FT_UDIVPREP: a / b for a quotient within one pixel, by a multiplication and a shift.
fn udiv(a: i64, b_r: i64) -> i32 {
    (((a as u64).wrapping_mul(b_r as u64)) >> 32) as i32
}

impl Worker {
    fn set_cell(&mut self, ex: i32, ey: i32) {
        self.cell = (ey >= 0 && ey < self.h && ex < self.w).then(|| (ey * (self.w + 1) + ex.max(-1) + 1) as usize);
    }

    fn integrate(&mut self, a: i32, b: i32) {
        if let Some(c) = self.cell {
            let c = &mut self.cells[c];
            c.0 = c.0.wrapping_add(a);
            c.1 = c.1.wrapping_add(a.wrapping_mul(b));
        }
    }

    /// gray_render_line (the 64-bit one).
    fn line(&mut self, to_x: i32, to_y: i32) {
        let (mut ey1, ey2) = (trunc(self.y), trunc(to_y));
        if (ey1 >= self.h && ey2 >= self.h) || (ey1 < 0 && ey2 < 0) {
            (self.x, self.y) = (to_x, to_y);
            return;
        }
        let (mut ex1, ex2) = (trunc(self.x), trunc(to_x));
        let (mut fx1, mut fy1) = (fract(self.x), fract(self.y));
        let (dx, dy) = (to_x.wrapping_sub(self.x), to_y.wrapping_sub(self.y));
        if ex1 == ex2 && ey1 == ey2 {
        } else if dy == 0 {
            self.set_cell(ex2, ey2);
            (self.x, self.y) = (to_x, to_y);
            return;
        } else if dx == 0 {
            let (end, start, step) = if dy > 0 { (ONE, 0, 1) } else { (0, ONE, -1) };
            loop {
                self.integrate(end - fy1, fx1 * 2);
                fy1 = start;
                ey1 += step;
                self.set_cell(ex1, ey1);
                if ey1 == ey2 {
                    break;
                }
            }
        } else {
            let (dx_one, dy_one) = (i64::from(dx.wrapping_mul(ONE)), i64::from(dy.wrapping_mul(ONE)));
            let mut prod = i64::from(dx) * i64::from(fy1) - i64::from(dy) * i64::from(fx1);
            let dx_r = if ex1 != ex2 { 0xFFFF_FFFFi64 / i64::from(dx) } else { 0 };
            let dy_r = if ey1 != ey2 { 0xFFFF_FFFFi64 / i64::from(dy) } else { 0 };
            loop {
                if prod - dx_one > 0 && prod <= 0 {
                    // left
                    let (fx2, fy2) = (0, udiv(-prod, -dx_r));
                    prod -= dy_one;
                    self.integrate(fy2 - fy1, fx1 + fx2);
                    (fx1, fy1) = (ONE, fy2);
                    ex1 -= 1;
                } else if prod - dx_one + dy_one > 0 && prod - dx_one <= 0 {
                    // up
                    prod -= dx_one;
                    let (fx2, fy2) = (udiv(-prod, dy_r), ONE);
                    self.integrate(fy2 - fy1, fx1 + fx2);
                    (fx1, fy1) = (fx2, 0);
                    ey1 += 1;
                } else if prod + dy_one >= 0 && prod - dx_one + dy_one <= 0 {
                    // right
                    prod += dy_one;
                    let (fx2, fy2) = (ONE, udiv(prod, dx_r));
                    self.integrate(fy2 - fy1, fx1 + fx2);
                    (fx1, fy1) = (0, fy2);
                    ex1 += 1;
                } else {
                    // down
                    let (fx2, fy2) = (udiv(prod, -dy_r), 0);
                    prod += dx_one;
                    self.integrate(fy2 - fy1, fx1 + fx2);
                    (fx1, fy1) = (fx2, ONE);
                    ey1 -= 1;
                }
                self.set_cell(ex1, ey1);
                if ex1 == ex2 && ey1 == ey2 {
                    break;
                }
            }
        }
        self.integrate(fract(to_y) - fy1, fx1 + fract(to_x));
        (self.x, self.y) = (to_x, to_y);
    }

    /// gray_render_conic: differences worked out in 32.32.
    fn conic(&mut self, c: Pt, to: Pt) {
        let (p0, p1, p2) = (Pt { x: self.x, y: self.y }, c, to);
        let above = |p: Pt| trunc(p.y) >= self.h;
        let below = |p: Pt| trunc(p.y) < 0;
        if (above(p0) && above(p1) && above(p2)) || (below(p0) && below(p1) && below(p2)) {
            (self.x, self.y) = (p2.x, p2.y);
            return;
        }
        let (bx, by) = (p1.x - p0.x, p1.y - p0.y);
        let (ax, ay) = (p2.x - p1.x - bx, p2.y - p1.y - by);
        let mut d = ax.abs().max(ay.abs());
        if d <= ONE / 4 {
            self.line(p2.x, p2.y);
            return;
        }
        let mut shift = 16u32;
        loop {
            d >>= 2;
            shift -= 1;
            if d <= ONE / 4 {
                break;
            }
        }
        let count = 0x10000u32 >> shift;
        let mut rx = i64::from(ax) << (shift + shift);
        let mut ry = i64::from(ay) << (shift + shift);
        let mut qx = (i64::from(bx) << (shift + 17)) + rx;
        let mut qy = (i64::from(by) << (shift + 17)) + ry;
        rx *= 2;
        ry *= 2;
        let mut px = i64::from(p0.x) << 32;
        let mut py = i64::from(p0.y) << 32;
        for _ in 0..count {
            px += qx;
            py += qy;
            qx += rx;
            qy += ry;
            self.line((px >> 32) as i32, (py >> 32) as i32);
        }
    }

    /// gray_render_cubic: halved until flat.
    fn cubic(&mut self, c1: Pt, c2: Pt, to: Pt) {
        let mut arc = vec![to, c2, c1, Pt { x: self.x, y: self.y }];
        if arc.iter().all(|p| trunc(p.y) >= self.h) || arc.iter().all(|p| trunc(p.y) < 0) {
            (self.x, self.y) = (to.x, to.y);
            return;
        }
        let far = |a: i32, b: i32, c: i32, d: i32| (2 * a - 3 * b + d).abs() > ONE / 2 || (a - 3 * c + 2 * d).abs() > ONE / 2;
        loop {
            let i = arc.len() - 4;
            let (p0, p1, p2, p3) = (arc[i], arc[i + 1], arc[i + 2], arc[i + 3]);
            if far(p0.x, p1.x, p2.x, p3.x) || far(p0.y, p1.y, p2.y, p3.y) {
                let split = |a: i32, b: i32, c: i32, d: i32| {
                    let (ab, bc, cd) = (a + b, b + c, c + d);
                    let (l, r) = (ab + bc, cd + bc);
                    [a, ab >> 1, l >> 2, (l + r) >> 3, r >> 2, cd >> 1, d]
                };
                let (x, y) = (split(p0.x, p1.x, p2.x, p3.x), split(p0.y, p1.y, p2.y, p3.y));
                arc.truncate(i);
                arc.extend((0..7).map(|k| Pt { x: x[k], y: y[k] }));
                continue;
            }
            self.line(p0.x, p0.y);
            if i == 0 {
                return;
            }
            arc.truncate(i + 1);
        }
    }

    /// FT_Outline_Decompose into gray_move_to, gray_line_to, gray_conic_to and gray_cubic_to. The points are as large as
    /// `scale` says before the unspelled points halfway are worked out, as FreeType does it.
    fn run(&mut self, contours: &[Contour], scale: i32) {
        const UP: i32 = ONE >> 6;
        let mid = |a: Pt, b: Pt| Pt { x: (a.x + b.x) / 2, y: (a.y + b.y) / 2 };
        let up = |p: Pt| Pt { x: p.x * UP, y: p.y * UP };
        for contour in contours {
            let at = |i: usize| Pt { x: contour[i].0.x * scale, y: contour[i].0.y * scale };
            let Some(&(_, first)) = contour.first() else { continue };
            let mut limit = contour.len(); // one past the last point to walk
            let (start, mut i) = match first {
                Tag::Cubic => continue, // a contour cannot start with a cubic control point
                Tag::On => (at(0), 1),
                Tag::Conic if contour[limit - 1].1 == Tag::On => {
                    limit -= 1;
                    (at(limit), 0)
                }
                Tag::Conic => (mid(at(0), at(limit - 1)), 0),
            };
            let p = up(start);
            self.set_cell(trunc(p.x), trunc(p.y));
            (self.x, self.y) = (p.x, p.y);
            let mut closed = false;
            while i < limit {
                match contour[i].1 {
                    Tag::On => {
                        let p = up(at(i));
                        self.line(p.x, p.y);
                        i += 1;
                    }
                    Tag::Conic => {
                        let control = at(i);
                        i += 1;
                        if i >= limit {
                            self.conic(up(control), up(start));
                            closed = true;
                        } else if contour[i].1 == Tag::On {
                            self.conic(up(control), up(at(i)));
                            i += 1;
                        } else {
                            self.conic(up(control), up(mid(control, at(i))));
                        }
                    }
                    Tag::Cubic => {
                        if i + 1 >= limit || contour[i + 1].1 != Tag::Cubic {
                            return; // Invalid_Outline
                        }
                        let (a, b) = (at(i), at(i + 1));
                        i += 2;
                        if i < limit {
                            self.cubic(up(a), up(b), up(at(i)));
                            i += 1;
                        } else {
                            self.cubic(up(a), up(b), up(start));
                            closed = true;
                        }
                    }
                }
            }
            if !closed {
                let p = up(start);
                self.line(p.x, p.y);
            }
        }
    }

    /// FT_FILL_RULE, the non-zero rule: a cell's or a span's area as a coverage byte.
    fn cover(area: i32) -> u8 {
        let c = area >> (BITS * 2 + 1 - 8);
        (if c < 0 { !c } else { c }).min(255) as u8
    }

    /// gray_sweep: fn(x, y, coverage) for each pixel that is covered, y up.
    fn sweep(&self, mut put: impl FnMut(i32, i32, u8)) {
        for y in 0..self.h {
            let row = &self.cells[(y * (self.w + 1)) as usize..((y + 1) * (self.w + 1)) as usize];
            let mut cover = 0i32;
            for (i, &(c, a)) in row.iter().enumerate() {
                cover = cover.wrapping_add(c.wrapping_mul(ONE * 2));
                let area = cover.wrapping_sub(a);
                if i > 0 && area != 0 {
                    put(i as i32 - 1, y, Self::cover(area));
                }
            }
        }
    }
}

fn worker(contours: &[Contour], w: usize, h: usize, scale: i32) -> Worker {
    let mut wk = Worker { w: w as i32, h: h as i32, cells: vec![(0, 0); (w + 1) * h], cell: None, x: 0, y: 0 };
    wk.run(contours, scale);
    wk
}

/// ft_smooth_render's bitmap of an outline, w x h, rows from the top. overlap: the glyph says that its contours overlap
/// (FT_OUTLINE_OVERLAP): drawn four times as fine and averaged, so that no seam shows where they meet.
pub fn render(contours: &[Contour], w: usize, h: usize, overlap: bool) -> Vec<u8> {
    let mut out = vec![0u8; w * h];
    if w == 0 || h == 0 || contours.is_empty() {
        return out;
    }
    if !overlap {
        worker(contours, w, h, 1).sweep(|x, y, c| out[(h - 1 - y as usize) * w + x as usize] = c);
        return out;
    }
    const SCALE: usize = 4;
    worker(contours, w * SCALE, h * SCALE, SCALE as i32).sweep(|x, y, c| {
        let cover = (u32::from(c) + (SCALE * SCALE / 2) as u32) / (SCALE * SCALE) as u32;
        let d = &mut out[(h - 1 - y as usize / SCALE) * w + x as usize / SCALE];
        let sum = u32::from(*d) + cover;
        *d = (sum - (sum >> 8)) as u8;
    });
    out
}
