//! Dunia luas 4 Stage (`240 x 44` ubin = `60 x 44` per stage), mekanisme lingkungan
//! khas God of War, dan 4 Boss Penjaga Stage.

use crate::linalg::Vec2;

pub const TILE: f32 = 16.0;
pub const COLS: usize = 240;
pub const ROWS: usize = 44;
pub const STAGE_WIDTH_TILES: usize = 60;
pub const PLAYER_HALF: f32 = 6.0;
pub const ENEMY_HALF: f32 = 6.0;
pub const BOSS_HALF: f32 = 10.0;
pub const SPAWN: Vec2 = Vec2::new(64.0, 352.0);

pub const MOVE_UP: u8 = 1;
pub const MOVE_DOWN: u8 = 2;
pub const MOVE_LEFT: u8 = 4;
pub const MOVE_RIGHT: u8 = 8;
pub const MOVE_DASH: u8 = 16;

pub const CD_Q: f32 = 2.6;
pub const CD_W: f32 = 4.5;
pub const CD_E: f32 = 6.5;
pub const CD_R: f32 = 10.0;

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
    BossGate,
    GearGate,
}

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
    pub windup_timer: f32,
    pub telegraph_target: Option<Vec2>,
    pub lunge_dir: Vec2,
    pub hit_flash: f32,
}

impl Enemy {
    pub fn stationary(id: u32, kind: &'static str, pos: Vec2, facing: Vec2) -> Self {
        let (hp, fov_range, fov_deg) = match kind {
            "wisp" => (20.0, 165.0, 360.0),
            "einherjar" => (55.0, 95.0, 90.0),
            _ => (40.0, 74.0, 70.0),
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
            shoot_cd: 1.1,
            slam_armed: false,
            windup_timer: 0.0,
            telegraph_target: None,
            lunge_dir: Vec2::new(1.0, 0.0),
            hit_flash: 0.0,
        }
    }

    pub fn patrolling(id: u32, kind: &'static str, p1: Vec2, p2: Vec2) -> Self {
        let mut e = Self::stationary(id, kind, p1, p2.sub(p1));
        e.p2 = p2;
        e
    }
}

/// Boss Penjaga tiap Stage (0 = Mattugr Helson, 1 = Frost Ancient, 2 = Svartaljofurr, 3 = Valkyrie Sigrun).
#[derive(Clone, Debug)]
pub struct StageBoss {
    pub stage: u8,
    pub name: &'static str,
    pub kind: &'static str,
    pub pos: Vec2,
    pub home: Vec2,
    pub vel: Vec2,
    pub facing: Vec2,
    pub hp: f32,
    pub max_hp: f32,
    pub status: Status,
    pub action_timer: f32,
    pub phase_timer: f32,
    pub core_open: bool,
    pub charging: bool,
    pub charge_dir: Vec2,
    pub telegraph_target: Option<Vec2>,
    pub slam_armed: bool,
    pub eigen_shield_active: bool,
    pub shield_broken_once: bool,
    pub markov_attack_prob: f32,
    pub markov_stance: u8,
    pub rng_seed: u32,
    pub hit_flash: f32,
}

#[derive(Clone, Debug)]
pub struct Mechanism {
    pub id: u32,
    pub kind: &'static str, // "rune_gear" | "hel_bramble" | "nornir_chest" | "rune_bell"
    pub stage: u8,
    pub pos: Vec2,
    pub active: bool,
    pub timer: f32,
    pub group: u8,
}

#[derive(Clone, Debug)]
pub struct Axe {
    pub pos: Vec2,
    pub vel: Vec2,
    pub returning: bool,
    pub traveled: f32,
    pub transformed: bool,
    pub pinned_gear: Option<u32>,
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
    pub from_ancient_boss: bool,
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

#[derive(Clone, Copy, Debug)]
pub struct SlashFx {
    pub origin: Vec2,
    pub dir: Vec2,
    pub radius: f32,
    pub half_angle_deg: f32,
    pub combo_step: u8,
    pub swing_dir: i8,
    pub life: f32,
}

#[derive(Clone, Debug)]
pub struct Pickup {
    pub id: u32,
    pub kind: &'static str, // "healthstone" | "ember_orb"
    pub pos: Vec2,
}

pub struct ArenaState {
    pub map: [[Tile; COLS]; ROWS],
    pub player_pos: Vec2,
    pub player_vel: Vec2,
    pub last_facing: Vec2,
    pub last_aim: Vec2,
    pub hp: f32,
    pub max_hp: f32,
    pub rage: f32,
    pub rage_timer: f32,
    pub grace_timer: f32,
    pub respawn_flash: bool,
    pub axe_in_hand: bool,
    pub dash_timer: f32,
    pub dash_cd: f32,
    pub dash_dir: Vec2,
    pub parry_timer: f32,
    pub parry_cd: f32,
    pub parry_dir: Vec2,
    pub melee_cd: f32,
    pub combo_step: u8,
    pub combo_reset_timer: f32,
    pub swing_dir: i8,
    pub axe: Option<Axe>,
    pub prism: Option<Prism>,
    pub cone_fx: Option<ConeFx>,
    pub slash_fx: Option<SlashFx>,
    pub enemies: Vec<Enemy>,
    pub bosses: Vec<StageBoss>,
    pub mechanisms: Vec<Mechanism>,
    pub enemy_projectiles: Vec<EnemyProjectile>,
    pub props: Vec<Prop>,
    pub pickups: Vec<Pickup>,
    pub next_pickup_id: u32,
    pub texts: Vec<FloatText>,
    pub frozen: Vec<(i32, i32, f32)>,
    pub cooldowns: [f32; 4],
    pub runes_mask: u8,
    pub boss_cleared_mask: u8,
    pub spotted_count: u32,
    pub serpent_summoned: bool,
    pub bridge_open: bool,
    pub weapon_upgraded: bool,
    pub weather: u8,
    pub hitstop_ms: u16,
    pub shake: f32,
    pub slowmo_timer: f32,
    pub shockwave_origin: Option<[f32; 2]>,
    pub shockwave_timer: f32,
    pub stage_transition: Option<u8>,
}

/// Menyusun peta labirin 4 Bioma `240 x 44` (60 kolom x 44 baris per Stage):
/// - Stage 1 (0..=59): Bioma Hutan Pinus & Lembah Glasial Helheim (jalur berkelok S + seberang sungai beku Q -> Boss Mattugr Helson)
/// - Stage 2 (60..=119): Bioma Pesisir Tebing Lumut & Danau Sembilan (rute tebing utara -> Roda Gigi -> Dermaga Gjallarhorn -> Labirin Jalan Tenggelam Jormungandr -> Boss Frost Ancient)
/// - Stage 3 (120..=179): Bioma Pulau Melayang Jurang Kosmik Bifrost (rantai pulau S-curve & Rune 4 -> Altar & Jembatan Bifrost -> Pulau Benteng Boss Svartaljofurr)
/// - Stage 4 (180..=239): Bioma Benteng Emas Valhalla ( Sayap Kembar Koridor Einherjar -> Koloseum Agung Yggdrasil & Valkyrie Queen Sigrun)
pub fn build_map() -> [[Tile; COLS]; ROWS] {
    let mut m = [[Tile::Wall; COLS]; ROWS];

    let fill = |m: &mut [[Tile; COLS]; ROWS], c0: usize, c1: usize, r0: usize, r1: usize, t: Tile| {
        for r in r0..=r1.min(ROWS - 1) {
            for c in c0..=c1.min(COLS - 1) {
                m[r][c] = t;
            }
        }
    };

    // =========================================================================
    // STAGE 1: BIOMA HUTAN PINUS & LEMBAH GLASIAL HELHEIM (0..=59)
    // =========================================================================
    // 1A. Pembukaan Hutan Pinus Awal (SPAWN di c=4, r=22) -> berkelok ke UTARA
    fill(&mut m, 2, 11, 16, 29, Tile::Snow);
    fill(&mut m, 8, 12, 6, 16, Tile::Snow);
    // Ceruk Rahasia Barat Laut (dijaga Hel-Bramble -> menyimpan Batu Rune 0)
    fill(&mut m, 3, 7, 5, 9, Tile::Snow);
    // Celah Glasial Utara menuju Cekungan Danau Es
    fill(&mut m, 12, 18, 6, 11, Tile::Snow);

    // 1B. Cekungan Danau Es (c=18..=33, r=7..=25) -> berkelok ke SELATAN menuju Sungai Beku
    fill(&mut m, 18, 34, 7, 26, Tile::Snow);
    fill(&mut m, 19, 33, 8, 25, Tile::Ice);
    // Tepian Salju Barat Sungai (memuat titik uji c=23, r=33)
    fill(&mut m, 20, 24, 26, 35, Tile::Snow);
    // Sungai/Kolam Helheim (c=25..=29, r=29..=35) -> bekukan dengan Kapak Q untuk menyeberang!
    fill(&mut m, 25, 29, 29, 35, Tile::Pond);
    // Tepian Salju Timur Sungai (memuat titik uji c=31, r=33) & Cabang Selatan Peti Nornir 1
    fill(&mut m, 30, 38, 29, 35, Tile::Snow);
    fill(&mut m, 22, 32, 36, 41, Tile::Snow);

    // 1C. Ngarai Badai Fimbulwinter (mendaki kembali ke UTARA-TIMUR) -> Pelataran Boss Mattugr Helson
    fill(&mut m, 38, 45, 13, 35, Tile::Snow);
    fill(&mut m, 39, 44, 15, 30, Tile::Wind);
    fill(&mut m, 46, 59, 9, 34, Tile::Snow);
    // Pilar batu-es alami di dalam arena Troll untuk pantulan Wall-Slam Stun
    for &(c, r) in &[(50usize, 14usize), (50, 29), (55, 14), (55, 29), (57, 24)] {
        m[r][c] = Tile::Wall;
    }

    // =========================================================================
    // STAGE 2: BIOMA PESISIR TEBING LUMUT & DANAU SEMBILAN (60..=119)
    // =========================================================================
    // Dasar area Stage 2 adalah perairan Danau Sembilan berbingkai tebing pesisir utara & selatan
    fill(&mut m, 61, 119, 5, 38, Tile::Lake);

    // 2A. Tanjung Pesisir Barat (masuk di c=64, r=22) -> dihadang teluk air di timur, berkelok ke Tebing Utara!
    fill(&mut m, 61, 65, 17, 27, Tile::Stone);
    fill(&mut m, 62, 66, 7, 17, Tile::Stone);
    fill(&mut m, 66, 74, 7, 12, Tile::Stone);
    // Turun ke Halaman Gerbang Dermaga (c=70..=74, r=12..=26; garis lempar c=71,r=21 -> roda gigi c=74,r=17 terbuka)
    fill(&mut m, 70, 74, 12, 26, Tile::Stone);
    fill(&mut m, 70, 74, 18, 25, Tile::Pier);
    // Tebing pembatas Gerbang Roda Gigi di kolom 75
    for r in 1..ROWS - 1 {
        m[r][75] = if (19..=24).contains(&r) { Tile::GearGate } else { Tile::Wall };
    }

    // 2B. Dermaga Kayu Tanduk Gjallarhorn (c=76..=83, r=17..=25) & Gugusan Karang Lumut di tengah danau
    fill(&mut m, 76, 83, 17, 25, Tile::Pier);
    for &(c, r) in &[(80usize, 9usize), (81, 9), (96, 8), (97, 8), (81, 33), (82, 33)] {
        m[r][c] = Tile::Wall;
    }

    // 2C. Labirin Jalan Batu Tenggelam (muncul setelah Jormungandr dipanggil!):
    // Bercabang dua di c=89: Jalur Utara melingkari kepala Jormungandr ke Kuil Boss, Jalur Selatan ke Peti Nornir 2!
    fill(&mut m, 84, 91, 19, 24, Tile::Causeway);
    fill(&mut m, 88, 92, 12, 19, Tile::Causeway);
    fill(&mut m, 92, 102, 12, 16, Tile::Causeway);
    fill(&mut m, 98, 103, 16, 24, Tile::Causeway);
    // Cabang Selatan Jalan Tenggelam -> Peti Nornir 2
    fill(&mut m, 88, 92, 24, 34, Tile::Causeway);
    fill(&mut m, 90, 96, 31, 37, Tile::Causeway);

    // 2D. Pelataran Kuil Kuno Frost Ancient (c=104..=119, r=10..=33)
    fill(&mut m, 104, 119, 10, 33, Tile::Stone);
    for &(c, r) in &[(109usize, 15usize), (109, 28), (115, 15), (115, 28)] {
        m[r][c] = Tile::Wall;
    }

    // =========================================================================
    // STAGE 3: BIOMA PULAU MELAYANG & JURANG KOSMIK BIFROST (120..=179)
    // =========================================================================
    // Seluruh ruang terbuka Stage 3 adalah Jurang Kosmik Berbintang (Tile::Chasm)
    fill(&mut m, 121, 179, 2, 41, Tile::Chasm);

    // 3A. Pulau Kedatangan Barat (c=121..=127, r=17..=26) -> jurang menganga di timur!
    fill(&mut m, 121, 127, 17, 26, Tile::Stone);
    // Cabang Utara (dijaga Hel-Bramble) -> Pulau Suci Peti Nornir 3
    fill(&mut m, 124, 127, 11, 16, Tile::Stone);
    fill(&mut m, 122, 131, 4, 10, Tile::Stone);

    // 3B. Rantai Pulau Melayang Berkelok S-Curve:
    // Jembatan Selatan -> Pulau Bintang Selatan (menyimpan Batu Rune ke-4!) -> Jembatan Timur -> Pulau Senja Utara -> Pelataran Altar Bifrost
    fill(&mut m, 124, 127, 27, 34, Tile::Stone);
    fill(&mut m, 124, 138, 31, 37, Tile::Stone);
    fill(&mut m, 134, 138, 9, 31, Tile::Stone);
    fill(&mut m, 134, 145, 8, 13, Tile::Stone);
    fill(&mut m, 141, 146, 13, 25, Tile::Stone);
    fill(&mut m, 139, 146, 18, 25, Tile::Stone);

    // 3C. Jembatan Cahaya Bifrost (c=147..=156, r=19..=24) menghubungkan Altar ke Pulau Benteng Boss!
    fill(&mut m, 147, 156, 19, 24, Tile::Bridge);

    // 3D. Pulau Benteng Astral Boss Svartaljofurr (c=157..=179, r=10..=33) menjaga Gerbang Valhalla!
    fill(&mut m, 157, 179, 10, 33, Tile::Stone);
    for &(c, r) in &[(163usize, 15usize), (163, 28), (173, 15), (173, 28)] {
        m[r][c] = Tile::Wall;
    }

    // =========================================================================
    // STAGE 4: BIOMA BENTENG EMAS & KOLOSEUM YGGDRASIL VALHALLA (180..=239)
    // =========================================================================
    // 4A. Serambi Masuk (c=181..=186) terbelah oleh Bastion Tengah menjadi Koridor Kembar Einherjar (Utara & Selatan)
    fill(&mut m, 181, 186, 10, 33, Tile::Stone);
    fill(&mut m, 186, 198, 9, 15, Tile::Stone);
    fill(&mut m, 186, 198, 28, 34, Tile::Stone);
    // Ceruk penghubung tengah opsional untuk manuver taktis di antara dua sayap koridor
    fill(&mut m, 192, 194, 16, 27, Tile::Stone);

    // 4B. Koloseum Oktagonal Agung Yggdrasil (c=199..=238, r=6..=37)
    fill(&mut m, 199, 238, 6, 37, Tile::Stone);
    for &(c0, c1, r0, r1) in &[
        (199usize, 202usize, 6usize, 9usize),
        (199, 202, 34, 37),
        (234, 238, 6, 9),
        (234, 238, 34, 37),
    ] {
        fill(&mut m, c0, c1, r0, r1, Tile::Wall);
    }
    for &(c, r) in &[(208usize, 12usize), (208, 31), (220, 10), (220, 33), (230, 14), (230, 29)] {
        m[r][c] = Tile::Wall;
    }

    // Batas keliling dunia & Gerbang Tunggal Antar-Stage di kolom 60, 120, 180 (r=19..=24)
    for c in 0..COLS {
        m[0][c] = Tile::Wall;
        m[ROWS - 1][c] = Tile::Wall;
    }
    for r in 0..ROWS {
        m[r][0] = Tile::Wall;
        m[r][COLS - 1] = Tile::Wall;
        for &c in &[60usize, 120, 180] {
            m[r][c] = if (19..=24).contains(&r) { Tile::BossGate } else { Tile::Wall };
        }
    }
    m
}

/// Posisi 4 Batu Rune Vektor:
/// - Rune 0 di Ceruk Hutan Barat Laut Stage 1 (di balik semak Hel-Bramble)
/// - Rune 1 dijaga oleh Boss Stage 1 (Mattugr Helson)
/// - Rune 2 dijaga oleh Boss Stage 2 (Frost Ancient)
/// - Rune 3 ditemukan di Pulau Bintang Selatan Stage 3 SEBELUM Altar Bifrost sehingga pemain dapat merakit jembatan!
pub const RUNE_POSITIONS: [Vec2; 4] = [
    Vec2::new(5.0 * TILE + 8.0, 7.0 * TILE + 8.0),
    Vec2::new(53.0 * TILE + 8.0, 22.0 * TILE + 8.0),
    Vec2::new(112.0 * TILE + 8.0, 22.0 * TILE + 8.0),
    Vec2::new(131.0 * TILE + 8.0, 34.0 * TILE + 8.0),
];

pub fn checkpoint_for_stage(stage: u8) -> Vec2 {
    let s = stage.min(3) as f32;
    Vec2::new(s * (STAGE_WIDTH_TILES as f32 * TILE) + 64.0, 22.0 * TILE)
}

#[cfg(test)]
#[path = "arena_tests.rs"]
mod tests;
