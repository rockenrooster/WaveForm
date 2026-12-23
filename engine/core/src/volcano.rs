//! Volcano's rocks (shaders/scenes/volcano.glsl): what each main drop breaks out of the summit. Which rock goes, into what pieces it breaks, and how
//! they fly, fall and roll, the look works out itself, in its simulation and its vertex stage. From here it has what they are cut out of: a ball of
//! flat faces for each piece, with more of them for the large ones.

use crate::analysis::project::Features;
use crate::solid::{Geometry, ROWS, State, VERTEX};

/// How many pieces there can be: CELLS cells of rock, all three breaks together, EACH pieces a cell. The shader's own.
pub const CELLS: usize = 186;
pub const EACH: usize = 36;

type V3 = [f32; 3];

fn unit(a: V3) -> V3 {
    let l = a.iter().map(|v| v * v).sum::<f32>().sqrt();
    a.map(|v| v / l)
}

/// An icosahedron, 20 faces; or with every face cut in four, 80 of them, all their corners on the unit ball.
fn ball(fine: bool) -> Vec<[V3; 3]> {
    let g = (1.0 + 5f32.sqrt()) / 2.0;
    #[rustfmt::skip]
    let corners: [V3; 12] = [
        [-1.0, g, 0.0], [1.0, g, 0.0], [-1.0, -g, 0.0], [1.0, -g, 0.0], [0.0, -1.0, g], [0.0, 1.0, g],
        [0.0, -1.0, -g], [0.0, 1.0, -g], [g, 0.0, -1.0], [g, 0.0, 1.0], [-g, 0.0, -1.0], [-g, 0.0, 1.0],
    ]
    .map(unit);
    #[rustfmt::skip]
    const FACES: [[usize; 3]; 20] = [
        [0, 11, 5], [0, 5, 1], [0, 1, 7], [0, 7, 10], [0, 10, 11], [1, 5, 9], [5, 11, 4], [11, 10, 2], [10, 7, 6], [7, 1, 8],
        [3, 9, 4], [3, 4, 2], [3, 2, 6], [3, 6, 8], [3, 8, 9], [4, 9, 5], [2, 4, 11], [6, 2, 10], [8, 6, 7], [9, 8, 1],
    ];
    let mid = |a: V3, b: V3| unit(std::array::from_fn(|i| a[i] + b[i]));
    FACES
        .iter()
        .flat_map(|f| {
            let [a, b, c] = f.map(|i| corners[i]);
            if !fine {
                return vec![[a, b, c]];
            }
            let (ab, bc, ca) = (mid(a, b), mid(b, c), mid(c, a));
            vec![[a, ab, ca], [b, bc, ab], [c, ca, bc], [ab, bc, ca]]
        })
        .collect()
}

/// Which of a cell's pieces get more faces: half of those that lie apart from the others, and so are large (pieceAt in the shader).
fn large(piece: usize) -> bool {
    (piece % EACH).is_multiple_of(6)
}

/// A vertex: which piece, and which way it lies from the piece's middle.
pub fn geometry(_seed: f64) -> Geometry {
    let balls = [ball(false), ball(true)];
    let mut vertices = Vec::new();
    for piece in 0..CELLS * EACH {
        for d in balls[large(piece) as usize].iter().flatten() {
            vertices.extend([piece as f32, d[0], d[1], d[2]]);
            vertices.extend([0.0; (VERTEX - 1) * 4]);
        }
    }
    Geometry { vertices, table: vec![0.0; 4], width: 1 }
}

/// Nothing: what a song has broken is in the look's simulation.
pub fn timeline(f: &Features, _kicks: &[f32]) -> Vec<State> {
    vec![[[0.0; 4]; ROWS]; f.n]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_piece_is_a_closed_ball() {
        for (fine, faces) in [(false, 20), (true, 80)] {
            let ball = ball(fine);
            assert_eq!(ball.len(), faces);
            // each edge belongs to two faces, once each way round: nothing gapes and all faces look outward
            let key = |v: V3| v.map(|x| (x * 1e4).round() as i32);
            let edges: Vec<_> = ball.iter().flat_map(|f| (0..3).map(|k| (key(f[k]), key(f[(k + 1) % 3])))).collect();
            assert!(edges.iter().all(|(a, b)| edges.iter().filter(|e| **e == (*b, *a)).count() == 1));
        }
        let v = geometry(0.0).vertices;
        assert_eq!(v.len(), CELLS * EACH / 6 * (80 + 5 * 20) * 3 * VERTEX * 4);
        assert_eq!(v[v.len() - VERTEX * 4] as usize, CELLS * EACH - 1);
    }

    /// Numbers that the shader has too. A piece that only one of the two knows of would hang in the air or never fly.
    #[test]
    fn the_shader_has_the_same_measures() {
        let src = include_str!("../../../shaders/scenes/volcano.glsl");
        for (name, n) in [("CELLS", CELLS), ("EACH", EACH)] {
            assert!(src.contains(&format!("{name} = {n}")), "volcano.glsl must say {name} = {n}");
        }
    }
}
