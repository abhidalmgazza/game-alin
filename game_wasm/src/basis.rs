use crate::linalg::Vec2;
use serde::{Deserialize, Serialize};

pub const BASIS_EPS: f32 = 1e-6;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct RuneVectorItem {
    pub id: u8,
    pub name: &'static str,
    pub vec: Vec2,
}

/// 4 Batu Rune Vektor yang tersebar di Stage 1 (Helheim), Stage 2 (Danau Sembilan),
/// dan Stage 3 (Jurang Bifrost). Memuat pasangan bergantung linear (Rune 0 & Rune 1)
/// sebagai jebakan determinan nol serta pasangan bebas linear pembuka Jembatan Bifrost.
pub const BIFROST_RUNES: [RuneVectorItem; 4] = [
    RuneVectorItem {
        id: 0,
        name: "Rune Ansuz",
        vec: Vec2::new(2.0, -1.0),
    },
    RuneVectorItem {
        id: 1,
        name: "Rune Isa",
        vec: Vec2::new(-4.0, 2.0),
    },
    RuneVectorItem {
        id: 2,
        name: "Rune Raidho",
        vec: Vec2::new(2.0, 1.0),
    },
    RuneVectorItem {
        id: 3,
        name: "Rune Kenaz",
        vec: Vec2::new(1.0, 2.0),
    },
];

pub const BIFROST_TARGET: Vec2 = Vec2::new(4.0, 2.0);

/// Topik 3 (Starter 2): Determinan matriks 2x2 dengan kolom terurut `(a, b)`.
pub fn determinant(a: Vec2, b: Vec2) -> f32 {
    a.x * b.y - b.x * a.y
}

/// Topik 3 (Starter 2): Dua vektor membentang R^2 bila `|det(a, b)| > 1e-6`.
pub fn spans_plane(a: Vec2, b: Vec2) -> bool {
    let det = determinant(a, b);
    det.is_finite() && det.abs() > BASIS_EPS
}

/// Topik 3 (Starter 2): Koordinat `(c1, c2)` dari `target` dalam basis terurut `(a, b)`
/// sehingga `c1 * a + c2 * b = target`, atau `None` jika `a` dan `b` bergantung linear.
pub fn coordinates_in_basis(a: Vec2, b: Vec2, target: Vec2) -> Option<Vec2> {
    let det = determinant(a, b);
    if !det.is_finite() || det.abs() <= BASIS_EPS {
        return None;
    }
    Some(Vec2::new(
        (target.x * b.y - b.x * target.y) / det,
        (a.x * target.y - target.x * a.y) / det,
    ))
}

/// Memeriksa apakah pilihan skalar `(c1, c2)` pada Altar Bifrost membuka jembatan menuju Valhalla.
pub fn verify_bifrost_beam(a: Vec2, b: Vec2, c1: f32, c2: f32, target: Vec2, tol: f32) -> bool {
    if !c1.is_finite() || !c2.is_finite() || tol < 0.0 || !spans_plane(a, b) {
        return false;
    }
    let endpoint = a.scale(c1).add(b.scale(c2));
    endpoint.sub(target).norm() <= tol
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dependent_runes_return_none_and_do_not_span_plane() {
        // Review Focus #2: pasangan kolinear / hampir kolinear wajib ditolak tanpa Infinity/NaN
        let r0 = BIFROST_RUNES[0].vec; // (2, -1)
        let r1 = BIFROST_RUNES[1].vec; // (-4, 2)
        assert_eq!(determinant(r0, r1), 0.0);
        assert!(!spans_plane(r0, r1));
        assert_eq!(coordinates_in_basis(r0, r1, BIFROST_TARGET), None);
        assert!(!spans_plane(Vec2::new(1.0, 0.0), Vec2::new(1.0, 5e-7)));
        assert!(!verify_bifrost_beam(r0, r1, 2.0, 0.0, BIFROST_TARGET, 1e-2));
    }

    #[test]
    fn valid_basis_solves_ordered_coordinates_and_verifies_bifrost_beam() {
        let a = Vec2::new(2.0, 1.0);
        let b = Vec2::new(3.0, 2.0);
        let target = Vec2::new(5.0, 1.0);
        assert_eq!(determinant(a, b), 1.0);
        assert!(spans_plane(a, b));
        assert_eq!(coordinates_in_basis(a, b, target), Some(Vec2::new(7.0, -3.0)));
        assert_eq!(coordinates_in_basis(b, a, target), Some(Vec2::new(-3.0, 7.0)));

        // Rune 0 (2, -1) & Rune 3 (1, 2) -> det = 5 != 0, c1*(2,-1) + c2*(1,2) = (4,2) => c1 = 1.2, c2 = 1.6
        let r0 = BIFROST_RUNES[0].vec;
        let r3 = BIFROST_RUNES[3].vec;
        let coords = coordinates_in_basis(r0, r3, BIFROST_TARGET).expect("harus bebas linear");
        assert!((coords.x - 1.2).abs() < 1e-5 && (coords.y - 1.6).abs() < 1e-5);
        assert!(verify_bifrost_beam(r0, r3, 1.2, 1.6, BIFROST_TARGET, 1e-2));
        assert!(!verify_bifrost_beam(r0, r3, 1.0, 1.0, BIFROST_TARGET, 1e-2));
    }
}
