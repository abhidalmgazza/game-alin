use serde::{Deserialize, Serialize};

pub const EPS: f32 = 1e-6;

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}

impl Vec2 {
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    pub fn add(self, other: Vec2) -> Vec2 {
        Vec2::new(self.x + other.x, self.y + other.y)
    }

    pub fn sub(self, other: Vec2) -> Vec2 {
        Vec2::new(self.x - other.x, self.y - other.y)
    }

    pub fn scale(self, scalar: f32) -> Vec2 {
        Vec2::new(self.x * scalar, self.y * scalar)
    }

    /// Topik 1 (Starter 1): Hasil kali titik Euclidean `u . v`.
    pub fn dot(self, other: Vec2) -> f32 {
        self.x * other.x + self.y * other.y
    }

    /// Topik 1 (Starter 1): Norma Euclidean `||v||`.
    pub fn norm(self) -> f32 {
        self.dot(self).sqrt()
    }

    /// Topik 1 (Starter 1): Vektor satuan `v / ||v||`, atau `(0, 0)` bila `||v|| < 1e-6` atau tak hingga.
    pub fn normalize(self) -> Vec2 {
        if !self.x.is_finite() || !self.y.is_finite() {
            return Vec2::new(0.0, 0.0);
        }
        let n = self.norm();
        if !n.is_finite() || n < EPS {
            Vec2::new(0.0, 0.0)
        } else {
            self.scale(1.0 / n)
        }
    }

    /// Menghasilkan arah bidik satuan yang aman: memakai `fallback` jika vektor bidik terlalu dekat/nol.
    pub fn direction_or(self, fallback: Vec2) -> Vec2 {
        let unit = self.normalize();
        if unit != Vec2::new(0.0, 0.0) {
            unit
        } else {
            let fb = fallback.normalize();
            if fb != Vec2::new(0.0, 0.0) {
                fb
            } else {
                Vec2::new(1.0, 0.0)
            }
        }
    }

    /// Topik 1 (Starter 1): Proyeksi ortogonal `proj_axis(self) = ((self . axis) / (axis . axis)) * axis`.
    pub fn project_onto(self, axis: Vec2) -> Vec2 {
        let denom = axis.dot(axis);
        if !denom.is_finite() || denom < 1e-12 {
            Vec2::new(0.0, 0.0)
        } else {
            axis.scale(self.dot(axis) / denom)
        }
    }

    /// Topik 1 (Starter 1): Kecepatan luncur sejajar dinding `v - proj_normal(v)`.
    pub fn slide_along_wall(self, wall_normal: Vec2) -> Vec2 {
        self.sub(self.project_onto(wall_normal))
    }

    /// Besar komponen benturan tegak lurus dinding `||proj_normal(v)||` untuk efek DOTA Wall-Slam Stun.
    pub fn wall_slam_speed(self, wall_normal: Vec2) -> f32 {
        self.project_onto(wall_normal).norm()
    }
}

/// Topik 2 (Starter 1): Uji apakah `target` berada dalam kerucut berjarak `range`
/// dengan setengah sudut bukaan `half_angle_deg` (dipakai untuk Skill W Chaos Flame Cone).
pub fn in_cone(
    origin: Vec2,
    facing: Vec2,
    target: Vec2,
    range: f32,
    half_angle_deg: f32,
) -> bool {
    if range < 0.0 || !range.is_finite() {
        return false;
    }
    let facing_unit = facing.normalize();
    if facing_unit == Vec2::new(0.0, 0.0) {
        return false;
    }
    let to_target = target.sub(origin);
    let distance = to_target.norm();
    if !distance.is_finite() || distance > range {
        return false;
    }
    if distance < EPS {
        return true;
    }
    let cos_limit = half_angle_deg.to_radians().cos();
    facing_unit.dot(to_target.scale(1.0 / distance)) >= cos_limit
}

/// Kompatibilitas penuh dengan uji fungsi FOV patroli Starter 1 (`fov_degrees` = sudut total kerucut).
pub fn trainer_can_see(
    trainer_pos: Vec2,
    trainer_dir: Vec2,
    player_pos: Vec2,
    range: f32,
    fov_degrees: f32,
) -> bool {
    in_cone(trainer_pos, trainer_dir, player_pos, range, fov_degrees * 0.5)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dot_and_norm_match_euclidean_definitions() {
        let u = Vec2::new(3.0, 4.0);
        let v = Vec2::new(-4.0, 3.0);
        assert!((u.norm() - 5.0).abs() < 1e-5);
        assert!(u.dot(v).abs() < 1e-5);
    }

    #[test]
    fn zero_or_tiny_vector_normalizes_safely_without_nan_and_direction_uses_fallback() {
        let z = Vec2::new(0.0, 0.0).normalize();
        assert_eq!(z, Vec2::new(0.0, 0.0));
        assert_eq!(Vec2::new(1e-8, -1e-8).normalize(), Vec2::new(0.0, 0.0));

        // Review Focus #1: kursor tepat di titik Kratos saat cast Q/W tidak boleh menghasilkan NaN
        let aim = Vec2::new(120.0, 80.0).sub(Vec2::new(120.0, 80.0));
        let dir = aim.direction_or(Vec2::new(2.0, 0.0));
        assert!((dir.x - 1.0).abs() < 1e-5 && dir.y.abs() < 1e-5);
    }

    #[test]
    fn wall_slide_removes_normal_component_and_computes_wall_slam_impact() {
        let v = Vec2::new(3.0, -4.0);
        let wall_normal = Vec2::new(0.0, 1.0);
        let slid = v.slide_along_wall(wall_normal);
        assert!((slid.x - 3.0).abs() < 1e-5 && slid.y.abs() < 1e-5);
        assert!((v.wall_slam_speed(wall_normal) - 4.0).abs() < 1e-5);
        assert_eq!(v.project_onto(Vec2::new(0.0, 0.0)), Vec2::new(0.0, 0.0));
    }

    #[test]
    fn cone_check_powers_both_blades_of_chaos_w_and_draugr_patrol_fov() {
        let origin = Vec2::new(0.0, 0.0);
        let facing = Vec2::new(1.0, 0.0);
        assert!(in_cone(origin, facing, Vec2::new(50.0, 20.0), 80.0, 35.0));
        assert!(!in_cone(origin, facing, Vec2::new(50.0, 60.0), 80.0, 35.0));
        assert!(!in_cone(origin, facing, Vec2::new(95.0, 0.0), 80.0, 35.0));
        assert!(!in_cone(origin, Vec2::new(0.0, 0.0), Vec2::new(10.0, 0.0), 80.0, 35.0));

        let t_pos = Vec2::new(100.0, 100.0);
        let t_dir = Vec2::new(-1.0, 0.0);
        assert!(trainer_can_see(t_pos, t_dir, Vec2::new(60.0, 100.0), 70.0, 60.0));
        assert!(!trainer_can_see(t_pos, t_dir, Vec2::new(140.0, 100.0), 70.0, 60.0));
        assert!(!trainer_can_see(t_pos, t_dir, Vec2::new(20.0, 100.0), 70.0, 60.0));
        assert!(!trainer_can_see(t_pos, t_dir, Vec2::new(100.0, 60.0), 70.0, 60.0));
    }
}
