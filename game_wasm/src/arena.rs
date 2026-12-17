//! Task 4 (Peran 1): dunia 4 stage dan data simulasi real-time.
//! Perilaku (gerak, skill, AI, snapshot) ada di `arena_sim.rs`; uji ada di `arena_tests.rs`.

use crate::linalg::Vec2;

pub const TILE: f32 = 16.0;
pub const COLS: usize = 64;
pub const ROWS: usize = 32;
pub const STAGE_WIDTH_TILES: usize = 16;
pub const PLAYER_HALF: f32 = 6.0;
pub const ENEMY_HALF: f32 = 6.0;
pub const SPAWN: Vec2 = Vec2::new(56.0, 264.0);

pub const MOVE_UP: u8 = 1;
pub const MOVE_DOWN: u8 = 2;
pub const MOVE_LEFT: u8 = 4;
pub const MOVE_RIGHT: u8 = 8;
pub const MOVE_DASH: u8 = 16;

pub const CD_Q: f32 = 3.0;
pub const CD_W: f32 = 5.0;
pub const CD_E: f32 = 7.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tile {
    Snow,
    Ice,
    Wind,
    Wall,
    Pond,
    Lake,
    Causeway,
    Pier,
    Chasm,
    Bridge,
    Stone,
}

/// Status efek sementara. Akan diganti `effects::UnitStatus` milik Peran 2 saat integrasi.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Status {
    pub slow: f32,
    pub burn: f32,
    pub stun: f32,
}

#[derive(Clone, Debug)]
pub struct Enemy {
    pub id: u32,
    pub kind: &'static str,
    pub pos: Vec2,
    pub vel: Vec2,
    pub p1: Vec2,
    pub p2: Vec2,
    pub to_p2: bool,
    pub facing: Vec2,
    pub fov_range: f32,
    pub fov_deg: f32,
    pub hp: f32,
    pub max_hp: f32,
    pub status: Status,
    pub alerted: bool,
    pub attack_cd: f32,
    pub shoot_cd: f32,
    pub slam_armed: bool,
}

impl Enemy {
    /// Musuh diam di tempat (patroli p1 = p2) yang menghadap `facing`.
    pub fn stationary(id: u32, kind: &'static str, pos: Vec2, facing: Vec2) -> Self {
        let (hp, fov_range, fov_deg) = match kind {
            "wisp" => (18.0, 150.0, 360.0),
            _ => (40.0, 70.0, 70.0),
        };
        Self {
            id,
            kind,
            pos,
            vel: Vec2::new(0.0, 0.0),
            p1: pos,
            p2: pos,
            to_p2: true,
            facing: facing.direction_or(Vec2::new(1.0, 0.0)),
            fov_range,
            fov_deg,
            hp,
            max_hp: hp,
            status: Status::default(),
            alerted: false,
            attack_cd: 0.0,
            shoot_cd: 1.0,
            slam_armed: false,
        }
    }

    pub fn patrolling(id: u32, kind: &'static str, p1: Vec2, p2: Vec2) -> Self {
        let mut e = Self::stationary(id, kind, p1, p2.sub(p1));
        e.p2 = p2;
        e
    }
}

#[derive(Clone, Debug)]
pub struct Axe {
    pub pos: Vec2,
    pub vel: Vec2,
    pub returning: bool,
    pub traveled: f32,
    pub transformed: bool,
    pub hit_ids: Vec<u32>,
}

#[derive(Clone, Debug)]
pub struct Prism {
    pub pos: Vec2,
    pub radius: f32,
    pub remaining: f32,
    pub matrix: [[f32; 2]; 2],
}

#[derive(Clone, Debug)]
pub struct EnemyProjectile {
    pub pos: Vec2,
    pub vel: Vec2,
    pub reflected: bool,
    pub life: f32,
}

#[derive(Clone, Debug)]
pub struct Prop {
    pub id: u32,
    pub kind: &'static str,
    pub pos: Vec2,
    pub intact: bool,
}

#[derive(Clone, Debug)]
pub struct FloatText {
    pub pos: Vec2,
    pub text: String,
    pub color: &'static str,
    pub life: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct ConeFx {
    pub origin: Vec2,
    pub dir: Vec2,
    pub life: f32,
}

pub struct ArenaState {
    pub map: [[Tile; COLS]; ROWS],
    pub player_pos: Vec2,
    pub player_vel: Vec2,
    pub last_facing: Vec2,
    pub last_aim: Vec2,
    pub hp: f32,
    pub max_hp: f32,
    pub axe_in_hand: bool,
    pub dash_timer: f32,
    pub dash_cd: f32,
    pub dash_dir: Vec2,
    pub melee_cd: f32,
    pub axe: Option<Axe>,
    pub prism: Option<Prism>,
    pub cone_fx: Option<ConeFx>,
    pub enemies: Vec<Enemy>,
    pub enemy_projectiles: Vec<EnemyProjectile>,
    pub props: Vec<Prop>,
    pub texts: Vec<FloatText>,
    /// (kolom, baris, sisa detik) petak kolam yang membeku.
    pub frozen: Vec<(i32, i32, f32)>,
    /// Sisa cooldown [Q, W, E, R]. R dikerjakan Peran 2 (Eigen-Breaker).
    pub cooldowns: [f32; 4],
    pub runes_mask: u8,
    pub spotted_count: u32,
    pub serpent_summoned: bool,
    pub bridge_open: bool,
    pub weapon_upgraded: bool,
    pub weather: u8,
    pub hitstop_ms: u16,
    pub shake: f32,
}

/// Menyusun peta `64 x 32`: Stage 1 Helheim (kolom 0-15), Stage 2 Danau Sembilan (16-31),
/// Stage 3 Jurang Bifrost (32-47), Stage 4 Pelataran Valhalla (48-63).
pub fn build_map() -> [[Tile; COLS]; ROWS] {
    let mut m = [[Tile::Snow; COLS]; ROWS];
    for r in 0..ROWS {
        for c in 0..COLS {
            m[r][c] = match c / STAGE_WIDTH_TILES {
                0 => Tile::Snow,
                1 if c < 20 => Tile::Pier,
                1 if c < 28 => Tile::Lake,
                _ => Tile::Stone,
            };
        }
    }
    for r in 4..=18 {
        for c in 5..=12 {
            m[r][c] = Tile::Ice;
        }
    }
    for r in 20..=28 {
        for c in 11..=14 {
            m[r][c] = Tile::Wind;
        }
    }
    for r in 22..=25 {
        for c in 4..=7 {
            m[r][c] = Tile::Pond;
        }
    }
    for r in 8..=11 {
        for c in 8..=9 {
            m[r][c] = Tile::Wall;
        }
    }
    for r in 14..=17 {
        for c in 20..=27 {
            m[r][c] = Tile::Causeway;
        }
        for c in 38..=41 {
            m[r][c] = Tile::Bridge;
        }
    }
    for r in 1..ROWS - 1 {
        for c in 38..=41 {
            if !(14..=17).contains(&r) {
                m[r][c] = Tile::Chasm;
            }
        }
    }
    for &(c, r) in &[(53usize, 9usize), (53, 22), (58, 9), (58, 22), (61, 15)] {
        m[r][c] = Tile::Wall;
    }
    for c in 0..COLS {
        m[0][c] = Tile::Wall;
        m[ROWS - 1][c] = Tile::Wall;
    }
    for r in 0..ROWS {
        m[r][0] = Tile::Wall;
        m[r][COLS - 1] = Tile::Wall;
        for &c in &[16usize, 32, 48] {
            if !(14..=17).contains(&r) {
                m[r][c] = Tile::Wall;
            }
        }
    }
    m
}

/// Posisi pusat 4 Batu Rune (indeks sama dengan `basis::BIFROST_RUNES`).
pub const RUNE_POSITIONS: [Vec2; 4] = [
    Vec2::new(184.0, 104.0),
    Vec2::new(56.0, 440.0),
    Vec2::new(392.0, 248.0),
    Vec2::new(552.0, 136.0),
];

pub fn checkpoint_for_stage(stage: u8) -> Vec2 {
    Vec2::new(stage as f32 * 256.0 + SPAWN.x, SPAWN.y)
}

#[cfg(test)]
#[path = "arena_tests.rs"]
mod tests;
