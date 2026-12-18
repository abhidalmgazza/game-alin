//! Simulasi real-time 60 FPS untuk dunia luas 4 Stage (`240 x 44` ubin),
//! mekanisme lingkungan khas God of War (Gear Pinning, Hel-Bramble, Peti Nornir),
//! dan 4 Boss Penjaga Stage (Mattugr Helson, Frost Ancient, Svartaljofurr, Valkyrie Sigrun).

use crate::arena::*;
use crate::basis::{verify_bifrost_beam, BIFROST_RUNES, BIFROST_TARGET};
use crate::contract::*;
use crate::linalg::{in_cone, trainer_can_see, Vec2};

const WALK_SPEED: f32 = 130.0;
const DASH_SPEED: f32 = 290.0;
const DASH_TIME: f32 = 0.20;
const DASH_COOLDOWN: f32 = 0.65;
const PARRY_TIME: f32 = 0.25;
const PARRY_CD: f32 = 0.85;
const GROUND_RATE: f32 = 18.0;
const ICE_RATE: f32 = 1.6;
const WIND_PUSH: f32 = 40.0;

const AXE_SPEED: f32 = 310.0;
const AXE_RETURN_SPEED: f32 = 340.0;
const AXE_RANGE: f32 = 195.0;
const AXE_CATCH: f32 = 15.0;
const AXE_HIT_RADIUS: f32 = 15.0;
const AXE_DAMAGE: f32 = 12.0;
const AXE_SLOW: f32 = 2.6;
const AXE_BOOST: [[f32; 2]; 2] = [[1.55, 0.0], [0.0, 1.55]];
const POND_FREEZE_SECONDS: f32 = 5.0;

const W_RANGE: f32 = 76.0;
const W_HALF_ANGLE: f32 = 36.0;
const W_DAMAGE: f32 = 15.0;
const W_BURN_SECONDS: f32 = 3.0;
const W_KNOCKBACK: f32 = 250.0;
const BURN_DPS: f32 = 3.5;
const KNOCK_FRICTION: f32 = 4.0;
const WALL_SLAM_MIN: f32 = 60.0;

const PRISM_REACH: f32 = 68.0;
const PRISM_RADIUS: f32 = 40.0;
const PRISM_SECONDS: f32 = 3.8;
const HOSTILE_REFLECT: [[f32; 2]; 2] = [[-1.35, 0.0], [0.0, -1.35]];
const SIGRUN_SHIELD: [[f32; 2]; 2] = [[4.0, 1.0], [2.0, 3.0]];

const CHASE_SPEED: f32 = 46.0;
const PATROL_SPEED: f32 = 32.0;
const CONTACT_RANGE: f32 = 13.0;
const CONTACT_DAMAGE: f32 = 8.0;
const WISP_SHOT_SPEED: f32 = 120.0;
const WISP_SHOT_DAMAGE: f32 = 7.0;
const RUNE_PICKUP_RADIUS: f32 = 14.0;

fn apply_matrix(m: [[f32; 2]; 2], v: Vec2) -> Vec2 {
    Vec2::new(m[0][0] * v.x + m[0][1] * v.y, m[1][0] * v.x + m[1][1] * v.y)
}

fn finite_or(p: Vec2, fallback: Vec2) -> Vec2 {
    if p.x.is_finite() && p.y.is_finite() {
        p
    } else {
        fallback
    }
}

fn default_enemies() -> Vec<Enemy> {
    vec![
        // Stage 1 Helheim (9 musuh): Hutan Awal, Jalur Utara, Cekungan Danau Es, Tepian Timur, Ngarai Angin
        Enemy::patrolling(1, "draugr", Vec2::new(9.5 * TILE, 18.0 * TILE), Vec2::new(9.5 * TILE, 27.0 * TILE)),
        Enemy::patrolling(2, "draugr", Vec2::new(10.0 * TILE, 14.0 * TILE), Vec2::new(10.0 * TILE, 8.0 * TILE)),
        Enemy::stationary(3, "draugr", Vec2::new(15.5 * TILE, 8.5 * TILE), Vec2::new(-1.0, 0.0)),
        Enemy::patrolling(4, "draugr", Vec2::new(21.0 * TILE, 11.0 * TILE), Vec2::new(31.0 * TILE, 11.0 * TILE)),
        Enemy::patrolling(5, "draugr", Vec2::new(28.0 * TILE, 23.0 * TILE), Vec2::new(28.0 * TILE, 12.0 * TILE)),
        Enemy::stationary(6, "wisp", Vec2::new(33.5 * TILE, 32.0 * TILE), Vec2::new(-1.0, 0.0)),
        Enemy::patrolling(7, "draugr", Vec2::new(41.0 * TILE, 17.0 * TILE), Vec2::new(41.0 * TILE, 29.0 * TILE)),
        Enemy::patrolling(8, "draugr", Vec2::new(44.0 * TILE, 29.0 * TILE), Vec2::new(44.0 * TILE, 16.0 * TILE)),
        Enemy::stationary(9, "wisp", Vec2::new(48.0 * TILE, 18.0 * TILE), Vec2::new(-1.0, 0.0)),
        // Stage 2 Lake of Nine (8 musuh): Tebing Pesisir Utara, Halaman Gerbang, Labirin Jalan Tenggelam, Kuil Boss
        Enemy::patrolling(10, "draugr", Vec2::new(64.0 * TILE, 16.0 * TILE), Vec2::new(64.0 * TILE, 9.0 * TILE)),
        Enemy::patrolling(11, "draugr", Vec2::new(67.5 * TILE, 9.5 * TILE), Vec2::new(73.0 * TILE, 9.5 * TILE)),
        Enemy::stationary(12, "wisp", Vec2::new(72.5 * TILE, 14.0 * TILE), Vec2::new(0.0, -1.0)),
        Enemy::patrolling(13, "draugr", Vec2::new(90.0 * TILE, 13.5 * TILE), Vec2::new(99.0 * TILE, 13.5 * TILE)),
        Enemy::patrolling(14, "draugr", Vec2::new(100.5 * TILE, 15.0 * TILE), Vec2::new(100.5 * TILE, 23.0 * TILE)),
        Enemy::stationary(15, "wisp", Vec2::new(105.5 * TILE, 16.0 * TILE), Vec2::new(-1.0, 0.0)),
        Enemy::patrolling(16, "einherjar", Vec2::new(107.0 * TILE, 18.0 * TILE), Vec2::new(107.0 * TILE, 26.0 * TILE)),
        Enemy::stationary(17, "wisp", Vec2::new(111.0 * TILE, 13.0 * TILE), Vec2::new(-1.0, 0.3)),
        // Stage 3 Bifrost Chasm (9 musuh): Rantai Pulau Melayang S-Curve & Pulau Benteng Svartaljofurr
        Enemy::patrolling(18, "draugr", Vec2::new(125.5 * TILE, 20.0 * TILE), Vec2::new(125.5 * TILE, 33.0 * TILE)),
        Enemy::stationary(19, "wisp", Vec2::new(129.0 * TILE, 8.0 * TILE), Vec2::new(-1.0, 0.2)),
        Enemy::patrolling(20, "einherjar", Vec2::new(127.0 * TILE, 34.0 * TILE), Vec2::new(136.0 * TILE, 34.0 * TILE)),
        Enemy::patrolling(21, "draugr", Vec2::new(136.0 * TILE, 28.0 * TILE), Vec2::new(136.0 * TILE, 12.0 * TILE)),
        Enemy::stationary(22, "wisp", Vec2::new(138.0 * TILE, 10.5 * TILE), Vec2::new(-1.0, 0.3)),
        Enemy::patrolling(23, "einherjar", Vec2::new(143.0 * TILE, 12.0 * TILE), Vec2::new(143.0 * TILE, 22.0 * TILE)),
        Enemy::patrolling(24, "einherjar", Vec2::new(160.5 * TILE, 16.0 * TILE), Vec2::new(160.5 * TILE, 27.0 * TILE)),
        Enemy::stationary(25, "wisp", Vec2::new(165.0 * TILE, 13.0 * TILE), Vec2::new(-1.0, 0.2)),
        Enemy::stationary(26, "wisp", Vec2::new(165.0 * TILE, 30.0 * TILE), Vec2::new(-1.0, -0.2)),
        // Stage 4 Valhalla (8 musuh): Sayap Kembar Koridor Einherjar & Ring Luar Koloseum
        Enemy::patrolling(27, "einherjar", Vec2::new(188.0 * TILE, 12.0 * TILE), Vec2::new(196.0 * TILE, 12.0 * TILE)),
        Enemy::patrolling(28, "einherjar", Vec2::new(196.0 * TILE, 31.0 * TILE), Vec2::new(188.0 * TILE, 31.0 * TILE)),
        Enemy::stationary(29, "wisp", Vec2::new(193.0 * TILE, 21.5 * TILE), Vec2::new(-1.0, 0.0)),
        Enemy::patrolling(30, "einherjar", Vec2::new(197.0 * TILE, 11.0 * TILE), Vec2::new(197.0 * TILE, 14.5 * TILE)),
        Enemy::patrolling(31, "einherjar", Vec2::new(204.0 * TILE, 15.0 * TILE), Vec2::new(204.0 * TILE, 28.0 * TILE)),
        Enemy::patrolling(32, "draugr", Vec2::new(212.0 * TILE, 12.0 * TILE), Vec2::new(212.0 * TILE, 31.0 * TILE)),
        Enemy::stationary(33, "wisp", Vec2::new(225.0 * TILE, 11.0 * TILE), Vec2::new(-0.7, 0.7)),
        Enemy::stationary(34, "wisp", Vec2::new(225.0 * TILE, 32.0 * TILE), Vec2::new(-0.7, -0.7)),
    ]
}

fn default_mechanisms() -> Vec<Mechanism> {
    vec![
        // Stage 1: Hel-Bramble menjaga ceruk Rune 0 (c=8, r=7.5) & Peti Nornir 1 di Suaka Selatan
        Mechanism { id: 1, kind: "hel_bramble", stage: 0, pos: Vec2::new(8.0 * TILE, 7.5 * TILE), active: true, timer: 0.0, group: 0 },
        Mechanism { id: 2, kind: "rune_bell", stage: 0, pos: Vec2::new(23.5 * TILE, 37.5 * TILE), active: false, timer: 0.0, group: 1 },
        Mechanism { id: 3, kind: "rune_bell", stage: 0, pos: Vec2::new(27.0 * TILE, 38.0 * TILE), active: false, timer: 0.0, group: 1 },
        Mechanism { id: 4, kind: "rune_bell", stage: 0, pos: Vec2::new(30.5 * TILE, 37.5 * TILE), active: false, timer: 0.0, group: 1 },
        Mechanism { id: 5, kind: "nornir_chest", stage: 0, pos: Vec2::new(27.0 * TILE, 40.5 * TILE), active: false, timer: 0.0, group: 1 },
        // Stage 2: Roda Gigi Dermaga (menahan Gerbang Besi c=75) & Peti Nornir 2 di Cabang Dasar Danau Selatan
        Mechanism { id: 6, kind: "rune_gear", stage: 1, pos: Vec2::new(73.5 * TILE, 16.5 * TILE), active: false, timer: 0.0, group: 2 },
        Mechanism { id: 7, kind: "rune_bell", stage: 1, pos: Vec2::new(90.5 * TILE, 32.5 * TILE), active: false, timer: 0.0, group: 2 },
        Mechanism { id: 8, kind: "rune_bell", stage: 1, pos: Vec2::new(93.5 * TILE, 32.5 * TILE), active: false, timer: 0.0, group: 2 },
        Mechanism { id: 9, kind: "rune_bell", stage: 1, pos: Vec2::new(95.5 * TILE, 34.5 * TILE), active: false, timer: 0.0, group: 2 },
        Mechanism { id: 10, kind: "nornir_chest", stage: 1, pos: Vec2::new(93.5 * TILE, 36.0 * TILE), active: false, timer: 0.0, group: 2 },
        // Stage 3: Hel-Bramble menjaga Pulau Suci Utara + Peti Nornir 3
        Mechanism { id: 11, kind: "hel_bramble", stage: 2, pos: Vec2::new(125.5 * TILE, 13.5 * TILE), active: true, timer: 0.0, group: 0 },
        Mechanism { id: 12, kind: "rune_bell", stage: 2, pos: Vec2::new(123.5 * TILE, 6.0 * TILE), active: false, timer: 0.0, group: 3 },
        Mechanism { id: 13, kind: "rune_bell", stage: 2, pos: Vec2::new(126.5 * TILE, 5.0 * TILE), active: false, timer: 0.0, group: 3 },
        Mechanism { id: 14, kind: "rune_bell", stage: 2, pos: Vec2::new(129.5 * TILE, 6.0 * TILE), active: false, timer: 0.0, group: 3 },
        Mechanism { id: 15, kind: "nornir_chest", stage: 2, pos: Vec2::new(126.5 * TILE, 8.0 * TILE), active: false, timer: 0.0, group: 3 },
    ]
}

fn default_props() -> Vec<Prop> {
    let mut props = Vec::new();
    let mut id = 1u32;
    let mut push = |kind: &'static str, c: f32, r: f32| {
        props.push(Prop { id, kind, pos: Vec2::new(c * TILE, r * TILE), intact: true });
        id += 1;
    };

    // === STAGE 1: BIOMA HUTAN PINUS & LEMBAH GLASIAL HELHEIM (100% Murni Bioma Salju/Es) ===
    // Prop Besar Pembatas Labirin (mengisi penuh punggung bukit & sekat hutan pinus!)
    push("pine_cluster_large", 4.5, 13.5);
    push("pine_cluster_large", 6.5, 3.2);
    push("pine_cluster_large", 14.8, 16.5);
    push("pine_cluster_large", 15.2, 22.8);
    push("pine_cluster_large", 14.8, 30.2);
    push("pine_cluster_large", 25.5, 4.5);
    push("pine_cluster_large", 36.5, 9.5);
    push("pine_cluster_large", 36.8, 22.5);
    push("pine_cluster_large", 49.5, 6.5);
    push("glacier_outcrop_large", 15.5, 37.0);
    push("glacier_outcrop_large", 18.5, 39.5);
    push("glacier_outcrop_large", 36.5, 15.5);
    push("glacier_outcrop_large", 42.0, 9.5);
    push("glacier_outcrop_large", 55.5, 6.5);
    push("glacier_outcrop_large", 52.5, 37.5);
    // Prop Lantai Bioma Helheim
    push("frost_pine", 2.8, 17.2);
    push("frost_pine", 2.8, 28.2);
    push("frost_pine", 10.8, 28.5);
    push("frost_pine", 3.8, 5.8);
    push("frost_pine", 18.8, 7.8);
    push("frost_pine", 33.8, 7.8);
    push("frost_pine", 37.5, 34.2);
    push("frost_pine", 46.8, 10.0);
    push("frost_pine", 46.8, 33.2);
    push("small_pine", 4.4, 17.6);
    push("small_pine", 4.2, 28.5);
    push("small_pine", 12.6, 6.8);
    push("small_pine", 21.2, 27.5);
    push("snowy_boulder", 6.8, 17.0);
    push("snowy_boulder", 11.2, 16.5);
    push("snowy_boulder", 17.2, 10.8);
    push("snowy_boulder", 20.8, 34.5);
    push("snowy_boulder", 34.2, 29.8);
    push("snowy_boulder", 48.0, 33.5);
    push("small_crystal", 9.5, 22.0);
    push("rune_tablet", 8.5, 16.5);
    push("rune_tablet", 38.8, 29.5);
    push("blue_torch", 8.5, 15.0);
    push("blue_torch", 12.5, 10.8);
    push("blue_torch", 20.8, 28.5);
    push("blue_torch", 30.8, 29.8);
    push("blue_torch", 46.5, 14.5);
    push("blue_torch", 46.5, 29.5);
    push("ice_crystal", 6.2, 8.5);
    push("ice_crystal", 20.5, 9.5);
    push("ice_crystal", 32.5, 23.5);
    push("ice_crystal", 42.0, 22.0);
    push("crate", 6.5, 26.5);
    push("urn", 7.5, 27.5);
    push("urn", 4.2, 8.8);
    push("urn", 23.0, 40.2);
    push("crate", 31.2, 40.2);
    push("crate", 48.5, 11.2);
    push("urn", 48.5, 31.8);

    // === STAGE 2: BIOMA PESISIR TEBING LUMUT & DANAU SEMBILAN (100% Murni Pesisir/Lumut/Dermaga) ===
    push("moss_cliff_large", 68.5, 3.8);
    push("moss_cliff_large", 75.0, 9.5);
    push("moss_cliff_large", 75.0, 31.5);
    push("moss_cliff_large", 80.8, 9.2);
    push("moss_cliff_large", 96.8, 8.2);
    push("moss_cliff_large", 81.8, 33.2);
    push("moss_cliff_large", 110.0, 7.5);
    push("moss_cliff_large", 110.0, 36.8);
    push("gjallarhorn", 81.0, 21.0);
    push("jormungandr_head", 89.0, 9.5);
    push("moss_boulder", 61.8, 17.8);
    push("moss_boulder", 65.2, 26.5);
    push("moss_boulder", 73.5, 8.0);
    push("moss_boulder", 90.2, 17.5);
    push("moss_boulder", 105.0, 22.0);
    push("brazier", 62.5, 16.5);
    push("brazier", 66.5, 8.0);
    push("brazier", 70.8, 18.5);
    push("brazier", 70.8, 24.5);
    push("brazier", 78.0, 18.0);
    push("brazier", 78.0, 24.5);
    push("barrel", 62.5, 25.5);
    push("urn", 65.0, 12.5);
    push("crate", 70.5, 8.2);
    push("barrel", 73.5, 24.8);
    push("barrel", 77.0, 21.2);
    push("weapon_rack", 71.2, 13.0);
    push("rune_tablet", 80.5, 24.5);
    push("rune_tablet", 95.0, 13.2);
    push("urn", 87.0, 20.5);
    push("urn", 97.0, 14.0);
    push("urn", 91.2, 36.2);
    push("urn", 95.2, 36.2);
    push("broken_pillar", 105.5, 11.5);
    push("broken_pillar", 105.5, 31.5);
    push("stone_pillar", 106.5, 15.0);
    push("stone_pillar", 106.5, 28.0);
    push("urn", 111.0, 26.5);

    // === STAGE 3: BIOMA PULAU MELAYANG & JURANG KOSMIK BIFROST (100% Murni Astral/Kristal) ===
    push("astral_monolith_large", 122.8, 5.2);
    push("astral_monolith_large", 130.5, 5.2);
    push("astral_monolith_large", 125.0, 36.5);
    push("astral_monolith_large", 135.2, 9.2);
    push("astral_monolith_large", 158.8, 11.2);
    push("astral_monolith_large", 158.8, 32.2);
    push("astral_monolith_large", 177.2, 11.2);
    push("astral_monolith_large", 177.2, 32.2);
    push("bifrost_altar", 144.5, 21.5);
    push("crystal_receptor", 158.5, 21.5);
    push("blue_torch", 122.2, 18.0);
    push("blue_torch", 122.2, 25.0);
    push("blue_torch", 125.0, 32.0);
    push("blue_torch", 135.0, 32.0);
    push("blue_torch", 139.0, 9.2);
    push("blue_torch", 144.5, 18.8);
    push("blue_torch", 144.5, 24.2);
    push("stone_pillar", 161.5, 14.0);
    push("stone_pillar", 161.5, 29.0);
    push("stone_pillar", 171.5, 14.0);
    push("stone_pillar", 171.5, 29.0);
    push("broken_pillar", 129.5, 36.2);
    push("broken_pillar", 141.0, 9.2);
    push("broken_pillar", 174.5, 12.5);
    push("broken_pillar", 174.5, 30.5);
    push("rune_tablet", 140.5, 19.2);
    push("small_crystal", 133.2, 36.0);
    push("ice_crystal", 136.5, 21.0);
    push("ice_crystal", 166.0, 26.5);
    push("astral_urn", 122.5, 25.2);
    push("astral_urn", 129.5, 9.2);
    push("astral_urn", 137.2, 36.0);
    push("astral_urn", 144.2, 9.5);
    push("astral_urn", 161.0, 11.5);
    push("astral_urn", 161.0, 31.5);

    // === STAGE 4: BIOMA BENTENG EMAS & KOLOSEUM VALHALLA (100% Murni Asgard/Emas) ===
    push("valhalla_pillar_large", 189.0, 19.5);
    push("valhalla_pillar_large", 189.0, 24.8);
    push("valhalla_pillar_large", 196.2, 19.5);
    push("valhalla_pillar_large", 196.2, 24.8);
    push("valhalla_pillar_large", 201.0, 7.5);
    push("valhalla_pillar_large", 201.0, 36.2);
    push("valhalla_pillar_large", 219.0, 4.5);
    push("valhalla_pillar_large", 235.5, 7.5);
    push("valhalla_pillar_large", 235.5, 36.2);
    push("brazier", 183.5, 14.5);
    push("brazier", 183.5, 28.5);
    push("brazier", 206.0, 14.0);
    push("brazier", 206.0, 29.0);
    push("brazier", 218.0, 9.0);
    push("brazier", 218.0, 34.0);
    push("brazier", 231.0, 14.0);
    push("brazier", 231.0, 29.0);
    push("einherjar_statue", 188.0, 9.8);
    push("einherjar_statue", 194.5, 9.8);
    push("einherjar_statue", 188.0, 33.2);
    push("einherjar_statue", 194.5, 33.2);
    push("shield_rack", 191.2, 9.8);
    push("shield_rack", 191.2, 33.2);
    push("weapon_rack", 182.2, 12.0);
    push("weapon_rack", 182.2, 31.0);
    push("weapon_rack", 201.5, 14.0);
    push("weapon_rack", 201.5, 29.0);
    push("stone_pillar", 213.0, 18.0);
    push("stone_pillar", 213.0, 25.0);
    push("broken_pillar", 227.0, 17.0);
    push("broken_pillar", 227.0, 26.0);
    push("fire_crystal", 216.0, 14.0);
    push("fire_crystal", 216.0, 29.0);
    push("valhalla_urn", 193.0, 17.5);
    push("valhalla_urn", 193.0, 25.5);
    push("valhalla_urn", 204.0, 18.0);
    push("valhalla_urn", 204.0, 25.0);
    push("valhalla_urn", 232.0, 21.5);

    props
}

impl ArenaState {
    pub fn make_stage_boss(stage: u8) -> StageBoss {
        let (name, kind, pos, hp) = match stage {
            0 => ("Mattugr Helson", "troll_boss", Vec2::new(53.0 * TILE, 22.0 * TILE), 110.0),
            1 => ("Frost Ancient", "ancient_boss", Vec2::new(112.0 * TILE, 22.0 * TILE), 130.0),
            2 => ("Svartaljofurr", "dark_elf_boss", Vec2::new(168.0 * TILE, 22.0 * TILE), 120.0),
            _ => ("Valkyrie Queen Sigrun", "valkyrie_boss", Vec2::new(222.0 * TILE, 22.0 * TILE), 200.0),
        };
        StageBoss {
            stage: stage.min(3),
            name,
            kind,
            pos,
            home: pos,
            vel: Vec2::new(0.0, 0.0),
            facing: Vec2::new(-1.0, 0.0),
            hp,
            max_hp: hp,
            status: Status::default(),
            action_timer: 2.2,
            phase_timer: 0.0,
            core_open: false,
            charging: false,
            charge_dir: Vec2::new(-1.0, 0.0),
            telegraph_target: None,
            slam_armed: false,
            eigen_shield_active: false,
            shield_broken_once: false,
            markov_attack_prob: 0.80,
            markov_stance: 0,
            rng_seed: 0x5162_756E ^ (stage as u32 * 977),
            hit_flash: 0.0,
        }
    }

    pub fn new_default() -> Self {
        Self::new_with(SPAWN, 0, false, false, 0)
    }

    pub fn new_with(pos: Vec2, runes_mask: u8, bridge_open: bool, upgraded: bool, weather: u8) -> Self {
        let mut s = ArenaState {
            map: build_map(),
            player_pos: SPAWN,
            player_vel: Vec2::new(0.0, 0.0),
            last_facing: Vec2::new(1.0, 0.0),
            last_aim: SPAWN,
            hp: 100.0,
            max_hp: 100.0,
            rage: 0.0,
            rage_timer: 0.0,
            grace_timer: 0.0,
            respawn_flash: false,
            axe_in_hand: true,
            dash_timer: 0.0,
            dash_cd: 0.0,
            dash_dir: Vec2::new(1.0, 0.0),
            parry_timer: 0.0,
            parry_cd: 0.0,
            parry_dir: Vec2::new(1.0, 0.0),
            melee_cd: 0.0,
            combo_step: 0,
            combo_reset_timer: 0.0,
            swing_dir: 1,
            axe: None,
            prism: None,
            cone_fx: None,
            slash_fx: None,
            enemies: default_enemies(),
            bosses: vec![
                Self::make_stage_boss(0),
                Self::make_stage_boss(1),
                Self::make_stage_boss(2),
                Self::make_stage_boss(3),
            ],
            mechanisms: default_mechanisms(),
            enemy_projectiles: Vec::new(),
            props: default_props(),
            pickups: Vec::new(),
            next_pickup_id: 1,
            texts: Vec::new(),
            frozen: Vec::new(),
            cooldowns: [0.0; 4],
            runes_mask: runes_mask & 0b1111,
            boss_cleared_mask: 0,
            spotted_count: 0,
            serpent_summoned: upgraded,
            bridge_open,
            weapon_upgraded: upgraded,
            weather: weather.min(2),
            hitstop_ms: 0,
            shake: 0.0,
            slowmo_timer: 0.0,
            shockwave_origin: None,
            shockwave_timer: 0.0,
            stage_transition: None,
        };
        let wanted = finite_or(pos, SPAWN);
        s.player_pos = if s.blocked(wanted, PLAYER_HALF) { SPAWN } else { wanted };
        s.last_aim = s.player_pos;
        s
    }

    pub fn warp_to_stage(&mut self, stage: u8) {
        let st = stage.min(3);
        // Saat loncat demo ke stage tertentu, buka gerbang prasyarat sebelumnya agar area langsung nyaman diuji
        for prev in 0..st {
            self.boss_cleared_mask |= 1 << prev;
        }
        if st >= 1 {
            self.runes_mask |= 0b0011;
        }
        if st >= 2 {
            self.serpent_summoned = true;
            self.runes_mask |= 0b0111;
        }
        if st >= 3 {
            self.bridge_open = true;
            self.runes_mask |= 0b1111;
        }
        self.player_pos = checkpoint_for_stage(st);
        self.player_vel = Vec2::new(0.0, 0.0);
        if let Some(axe) = self.axe.take() {
            if let Some(gid) = axe.pinned_gear {
                for m in self.mechanisms.iter_mut().filter(|m| m.id == gid) {
                    m.active = false;
                }
            }
        }
        self.axe_in_hand = true;
    }

    pub fn tile_at(&self, col: i32, row: i32) -> Tile {
        if col < 0 || row < 0 || col >= COLS as i32 || row >= ROWS as i32 {
            Tile::Wall
        } else {
            self.map[row as usize][col as usize]
        }
    }

    fn tile_under(&self, pos: Vec2) -> Tile {
        self.tile_at((pos.x / TILE).floor() as i32, (pos.y / TILE).floor() as i32)
    }

    fn is_frozen(&self, col: i32, row: i32) -> bool {
        self.frozen.iter().any(|&(c, r, _)| c == col && r == row)
    }

    fn is_gear_gate_open(&self) -> bool {
        self.axe.as_ref().and_then(|a| a.pinned_gear).is_some()
            || self.mechanisms.iter().any(|m| m.kind == "rune_gear" && m.active)
    }

    pub fn is_solid_tile(&self, col: i32, row: i32) -> bool {
        match self.tile_at(col, row) {
            Tile::Wall | Tile::Lake | Tile::Chasm => true,
            Tile::Causeway => !self.serpent_summoned,
            Tile::Bridge => !self.bridge_open,
            Tile::Pond => !self.is_frozen(col, row),
            Tile::GearGate => !self.is_gear_gate_open(),
            Tile::BossGate => {
                let gate_stage = ((col as usize) / STAGE_WIDTH_TILES).saturating_sub(1);
                self.boss_cleared_mask & (1u8 << gate_stage) == 0
            }
            _ => false,
        }
    }

    pub fn blocked(&self, pos: Vec2, half: f32) -> bool {
        let eps = 0.001;
        let x0 = ((pos.x - half) / TILE).floor() as i32;
        let x1 = ((pos.x + half - eps) / TILE).floor() as i32;
        let y0 = ((pos.y - half) / TILE).floor() as i32;
        let y1 = ((pos.y + half - eps) / TILE).floor() as i32;
        if (y0..=y1).any(|r| (x0..=x1).any(|c| self.is_solid_tile(c, r))) {
            return true;
        }
        if self
            .mechanisms
            .iter()
            .any(|m| m.active && m.kind == "hel_bramble" && m.pos.sub(pos).norm() < 12.0 + half)
        {
            return true;
        }
        self.props.iter().any(|p| {
            if !p.intact {
                return false;
            }
            let r = match p.kind {
                "pine_cluster_large" | "glacier_outcrop_large" | "moss_cliff_large"
                | "astral_monolith_large" | "valhalla_pillar_large" => 11.0,
                "frost_pine" | "stone_pillar" | "einherjar_statue" | "brazier"
                | "gjallarhorn" | "bifrost_altar" | "snowy_boulder" | "moss_boulder" | "broken_pillar" => 8.5,
                "blue_torch" | "weapon_rack" | "shield_rack" | "crate" | "urn" | "astral_urn" | "valhalla_urn"
                | "barrel" | "ice_crystal" | "fire_crystal" | "rune_tablet" => 6.5,
                "small_pine" | "small_crystal" => 4.5,
                _ => return false,
            };
            p.pos.sub(pos).norm() < r + half
        })
    }

    pub fn stage_index(&self) -> u8 {
        ((self.player_pos.x / (STAGE_WIDTH_TILES as f32 * TILE)) as i32).clamp(0, 3) as u8
    }

    pub fn set_serpent_summoned(&mut self, value: bool) {
        self.serpent_summoned = value;
    }

    fn step_body(&self, pos: Vec2, vel: Vec2, dt: f32, half: f32) -> (Vec2, Vec2, f32) {
        let mut p = pos;
        let mut v = vel;
        let mut impact = 0.0f32;
        if v.x != 0.0 {
            let nx = Vec2::new(p.x + v.x * dt, p.y);
            if self.blocked(nx, half) {
                let normal = Vec2::new(-v.x.signum(), 0.0);
                impact = impact.max(v.wall_slam_speed(normal));
                v = v.slide_along_wall(normal);
            } else {
                p = nx;
            }
        }
        if v.y != 0.0 {
            let ny = Vec2::new(p.x, p.y + v.y * dt);
            if self.blocked(ny, half) {
                let normal = Vec2::new(0.0, -v.y.signum());
                impact = impact.max(v.wall_slam_speed(normal));
                v = v.slide_along_wall(normal);
            } else {
                p = ny;
            }
        }
        (p, v, impact)
    }

    fn push_text(&mut self, pos: Vec2, text: impl Into<String>, color: &'static str) {
        self.texts.push(FloatText { pos, text: text.into(), color, life: 1.05 });
    }

    fn aim_dir(&self, aim: Vec2) -> Vec2 {
        finite_or(aim, self.player_pos)
            .sub(self.player_pos)
            .direction_or(self.last_facing)
    }

    fn eigen_alignment(dir: Vec2) -> (Vec2, bool) {
        let av = apply_matrix(SIGRUN_SHIELD, dir).normalize();
        let locked = av != Vec2::new(0.0, 0.0) && av.dot(dir).abs() >= 0.99;
        (av, locked)
    }

    pub fn grant_grace(&mut self, seconds: f32) {
        if seconds.is_finite() && seconds > 0.0 {
            self.grace_timer = self.grace_timer.max(seconds.min(3.0));
        }
    }

    pub fn cast_rage(&mut self) -> bool {
        if self.rage < 50.0 || self.rage_timer > 0.0 {
            return false;
        }
        let dur = 6.0 * (self.rage / 100.0).clamp(0.5, 1.0);
        self.rage_timer = dur;
        self.grace_timer = self.grace_timer.max(0.45);
        self.hitstop_ms = self.hitstop_ms.max(45);
        self.shake = self.shake.max(4.8);
        self.shockwave_origin = Some([self.player_pos.x, self.player_pos.y]);
        self.shockwave_timer = 0.55;
        let origin = self.player_pos;
        for e in self.enemies.iter_mut() {
            if e.pos.sub(origin).norm() <= 56.0 {
                e.hp -= 14.0;
                e.status.stun = e.status.stun.max(0.9);
                e.vel = e.pos.sub(origin).direction_or(Vec2::new(1.0, 0.0)).scale(175.0);
                e.hit_flash = 0.08;
            }
        }
        for b in self.bosses.iter_mut() {
            if !b.eigen_shield_active && b.pos.sub(origin).norm() <= 62.0 {
                b.hp -= 12.0;
                b.hit_flash = 0.08;
            }
        }
        self.push_text(origin, "SPARTAN RAGE!", "#ef4444");
        true
    }

    fn damage_player(&mut self, amount: f32) {
        if self.dash_timer > 0.0 || self.grace_timer > 0.0 {
            return;
        }
        let final_amt = if self.rage_timer > 0.0 { amount * 0.65 } else { amount };
        self.hp -= final_amt;
        self.hitstop_ms = self.hitstop_ms.max(40);
        self.shake = self.shake.max(3.0);
        let at = self.player_pos;
        self.push_text(at, format!("-{}", final_amt.round()), "#f87171");
    }

    pub fn step(&mut self, dt: f32, move_mask: u8, aim: Vec2) {
        if !dt.is_finite() || dt <= 0.0 {
            return;
        }
        let raw_dt = dt.min(0.1);
        let dt = if self.slowmo_timer > 0.0 { raw_dt * 0.3 } else { raw_dt };
        let aim = finite_or(aim, self.player_pos);
        self.last_aim = aim;
        self.last_facing = aim.sub(self.player_pos).direction_or(self.last_facing);
        self.tick_timers(raw_dt, dt);
        self.stage_transition = None;
        self.respawn_flash = false;
        self.move_player(dt, move_mask);
        self.check_stage_portal_transition();
        self.update_axe(dt);
        self.update_enemy_projectiles(dt);
        self.update_enemies(dt);
        self.update_bosses(dt);
        self.collect_runes();
        self.collect_pickups();
        if self.hp <= 0.0 {
            self.respawn();
        }
    }

    fn tick_timers(&mut self, raw_dt: f32, dt: f32) {
        self.hitstop_ms = 0;
        self.shake *= 0.85;
        self.slowmo_timer = (self.slowmo_timer - raw_dt).max(0.0);
        if self.shockwave_timer > 0.0 {
            self.shockwave_timer = (self.shockwave_timer - raw_dt).max(0.0);
            if self.shockwave_timer <= 0.0 {
                self.shockwave_origin = None;
            }
        }
        for cd in self.cooldowns.iter_mut() {
            *cd = (*cd - dt).max(0.0);
        }
        self.dash_cd = (self.dash_cd - dt).max(0.0);
        self.dash_timer = (self.dash_timer - dt).max(0.0);
        self.parry_cd = (self.parry_cd - dt).max(0.0);
        self.parry_timer = (self.parry_timer - dt).max(0.0);
        self.grace_timer = (self.grace_timer - raw_dt).max(0.0);
        if self.rage_timer > 0.0 {
            self.rage_timer = (self.rage_timer - dt).max(0.0);
            self.rage = (self.rage - (100.0 / 6.0) * dt).max(0.0);
        }
        self.melee_cd = (self.melee_cd - dt).max(0.0);
        if self.combo_reset_timer > 0.0 {
            self.combo_reset_timer = (self.combo_reset_timer - dt).max(0.0);
            if self.combo_reset_timer <= 0.0 {
                self.combo_step = 0;
            }
        }
        if let Some(sf) = self.slash_fx.as_mut() {
            sf.life -= dt;
        }
        if self.slash_fx.as_ref().map_or(false, |s| s.life <= 0.0) {
            self.slash_fx = None;
        }
        for e in self.enemies.iter_mut() {
            e.hit_flash = (e.hit_flash - raw_dt).max(0.0);
        }
        for b in self.bosses.iter_mut() {
            b.hit_flash = (b.hit_flash - raw_dt).max(0.0);
        }
        if let Some(prism) = self.prism.as_mut() {
            prism.remaining -= dt;
        }
        if self.prism.as_ref().map_or(false, |p| p.remaining <= 0.0) {
            self.prism = None;
        }
        if let Some(cone) = self.cone_fx.as_mut() {
            cone.life -= dt;
        }
        if self.cone_fx.as_ref().map_or(false, |c| c.life <= 0.0) {
            self.cone_fx = None;
        }
        for m in self.mechanisms.iter_mut() {
            if m.kind == "rune_bell" && m.active && m.timer > 0.0 {
                m.timer -= dt;
                if m.timer <= 0.0 {
                    m.active = false;
                }
            }
        }
        for f in self.frozen.iter_mut() {
            f.2 -= dt;
        }
        self.frozen.retain(|f| f.2 > 0.0);
        for t in self.texts.iter_mut() {
            t.life -= dt;
            t.pos.y -= 22.0 * dt;
        }
        self.texts.retain(|t| t.life > 0.0);
    }

    fn wind_at(&self, pos: Vec2) -> Vec2 {
        if self.tile_under(pos) == Tile::Wind {
            let mult = if self.weather == 2 { 1.3 } else { 1.0 };
            Vec2::new(0.0, -WIND_PUSH * mult)
        } else {
            Vec2::new(0.0, 0.0)
        }
    }

    fn move_player(&mut self, dt: f32, mask: u8) {
        let mut input = Vec2::new(0.0, 0.0);
        if mask & MOVE_UP != 0 {
            input.y -= 1.0;
        }
        if mask & MOVE_DOWN != 0 {
            input.y += 1.0;
        }
        if mask & MOVE_LEFT != 0 {
            input.x -= 1.0;
        }
        if mask & MOVE_RIGHT != 0 {
            input.x += 1.0;
        }
        let input_dir = input.normalize();
        if mask & MOVE_DASH != 0 && self.dash_cd <= 0.0 && self.dash_timer <= 0.0 {
            self.dash_timer = DASH_TIME;
            self.dash_cd = DASH_COOLDOWN;
            self.dash_dir = input_dir.direction_or(self.last_facing);
        }
        if self.dash_timer > 0.0 {
            self.player_vel = self.dash_dir.scale(DASH_SPEED);
        } else {
            let rate = if self.tile_under(self.player_pos) == Tile::Ice { ICE_RATE } else { GROUND_RATE };
            let spd = if self.rage_timer > 0.0 { WALK_SPEED * 1.22 } else { WALK_SPEED };
            let target = input_dir.scale(spd);
            let blend = (rate * dt).min(1.0);
            self.player_vel = self.player_vel.add(target.sub(self.player_vel).scale(blend));
        }
        let wind = self.wind_at(self.player_pos);
        let (pos, total, _) = self.step_body(self.player_pos, self.player_vel.add(wind), dt, PLAYER_HALF);
        self.player_pos = pos;
        self.player_vel = total.sub(wind);
    }

    fn check_stage_portal_transition(&mut self) {
        let col = (self.player_pos.x / TILE).floor() as i32;
        let row = (self.player_pos.y / TILE).floor() as i32;
        if self.tile_at(col, row) == Tile::BossGate {
            let ns = ((col as usize) / STAGE_WIDTH_TILES).min(3) as u8;
            self.player_pos = checkpoint_for_stage(ns);
            self.player_vel = Vec2::new(0.0, 0.0);
            self.enemy_projectiles.clear();
            self.stage_transition = Some(ns);
            self.push_text(self.player_pos, format!("MEMASUKI STAGE {}", ns + 1), "#fde047");
        }
    }

    /// Q memiliki dua fungsi autentik God of War:
    /// 1) Melempar Leviathan Axe saat kapak ada di tangan.
    /// 2) Memanggil pulang kapak (`recall`) saat kapak sedang menancap di roda gigi / terbang menjauh!
    pub fn cast_q(&mut self, aim: Vec2) -> bool {
        if !self.axe_in_hand {
            if let Some(axe) = self.axe.as_mut() {
                if let Some(gid) = axe.pinned_gear.take() {
                    for m in self.mechanisms.iter_mut().filter(|m| m.id == gid) {
                        m.active = false;
                    }
                    axe.returning = true;
                    axe.hit_ids.clear();
                    let at = self.player_pos;
                    self.push_text(at, "PANGGIL KAPAK!", "#7dd3fc");
                    return true;
                }
            }
            return false;
        }
        if self.cooldowns[0] > 0.0 {
            return false;
        }
        let dir = self.aim_dir(aim);
        self.last_facing = dir;
        self.axe_in_hand = false;
        self.cooldowns[0] = CD_Q;
        self.axe = Some(Axe {
            pos: self.player_pos,
            vel: dir.scale(AXE_SPEED),
            returning: false,
            traveled: 0.0,
            transformed: false,
            pinned_gear: None,
            hit_ids: Vec::new(),
        });
        true
    }

    pub fn cast_w(&mut self, aim: Vec2) -> bool {
        if self.cooldowns[1] > 0.0 {
            return false;
        }
        let dir = self.aim_dir(aim);
        self.last_facing = dir;
        self.cooldowns[1] = CD_W;
        self.cone_fx = Some(ConeFx { origin: self.player_pos, dir, life: 0.35 });
        let origin = self.player_pos;

        // Bakar semak duri Hel-Bramble di dalam kerucut api W
        let mut burned_brambles = Vec::new();
        for m in self.mechanisms.iter_mut() {
            if m.kind == "hel_bramble" && m.active && in_cone(origin, dir, m.pos, W_RANGE, W_HALF_ANGLE) {
                m.active = false;
                burned_brambles.push(m.pos);
            }
        }
        for p in burned_brambles {
            self.push_text(p, "HEL-BRAMBLE TERBAKAR!", "#fb923c");
        }

        let mut hits = Vec::new();
        for e in self.enemies.iter_mut() {
            if in_cone(origin, dir, e.pos, W_RANGE, W_HALF_ANGLE) {
                e.hp -= W_DAMAGE;
                e.status.burn = W_BURN_SECONDS;
                e.vel = dir.scale(W_KNOCKBACK);
                e.slam_armed = true;
                e.hit_flash = 0.08;
                hits.push(e.pos);
            }
        }
        for p in hits {
            self.push_text(p, format!("-{} BURN", W_DAMAGE.round()), "#fb923c");
        }

        let mut boss_events: Vec<(Vec2, String, &'static str)> = Vec::new();
        for b in self.bosses.iter_mut() {
            if in_cone(origin, dir, b.pos, W_RANGE + 8.0, W_HALF_ANGLE) {
                if b.eigen_shield_active {
                    boss_events.push((b.pos, "EIGEN AEGIS! TEKAN R".into(), "#fbbf24"));
                    continue;
                }
                let mult = Self::boss_direct_damage_mult(b, dir);
                let dmg = W_DAMAGE * mult;
                b.hp -= dmg;
                b.status.burn = W_BURN_SECONDS;
                b.vel = dir.scale(W_KNOCKBACK * 0.9);
                b.slam_armed = true;
                b.hit_flash = 0.08;
                self.rage = (self.rage + 10.0).min(100.0);
                boss_events.push((b.pos, format!("-{} BURN", dmg.round()), "#fb923c"));
            }
        }
        self.trigger_props_in_cone(origin, dir, W_RANGE, W_HALF_ANGLE);
        if !boss_events.is_empty() {
            self.hitstop_ms = self.hitstop_ms.max(50);
            self.shake = self.shake.max(3.0);
        }
        for (p, txt, col) in boss_events {
            self.push_text(p, txt, col);
        }
        true
    }

    pub fn cast_e(&mut self, aim: Vec2) -> bool {
        if self.cooldowns[2] > 0.0 {
            return false;
        }
        let dir = self.aim_dir(aim);
        self.last_facing = dir;
        self.cooldowns[2] = CD_E;
        self.prism = Some(Prism {
            pos: self.player_pos.add(dir.scale(PRISM_REACH)),
            radius: PRISM_RADIUS,
            remaining: PRISM_SECONDS,
            matrix: HOSTILE_REFLECT,
        });
        let at = self.player_pos;
        self.push_text(at, "KUBAH MATRIKS A*v", "#c084fc");
        true
    }

    /// Ultimate R: Mimir's Eigen-Breaker!
    /// Bila Boss Valkyrie menyalakan Eigen Aegis, memecahkan perisai hanya jika arah bidikan
    /// sejajar dengan sumbu Vektor Eigen dari matriks perisai `[[4, 1], [2, 3]]`.
    pub fn cast_r(&mut self, aim: Vec2) -> bool {
        let dir = self.aim_dir(aim);
        self.last_facing = dir;
        if let Some(sigrun) = self.bosses.iter_mut().find(|b| b.stage == 3 && b.eigen_shield_active) {
            let (_, locked) = Self::eigen_alignment(dir);
            if !locked {
                let at = sigrun.pos;
                self.push_text(at, "BELUM SEJAJAR SUMBU EIGEN!", "#f87171");
                return false;
            }
            sigrun.eigen_shield_active = false;
            sigrun.hp -= 38.0;
            sigrun.status.stun = 4.0;
            self.cooldowns[3] = CD_R;
            self.slowmo_timer = 0.32;
            self.hitstop_ms = 70;
            self.shake = 7.0;
            self.shockwave_origin = Some([sigrun.pos.x, sigrun.pos.y]);
            self.shockwave_timer = 0.85;
            let at = sigrun.pos;
            self.push_text(at, "EIGEN BREAK! STUN 4.0s (-38)", "#fde047");
            return true;
        }
        if self.cooldowns[3] > 0.0 {
            return false;
        }
        self.cooldowns[3] = CD_R;
        self.shockwave_origin = Some([self.player_pos.x, self.player_pos.y]);
        self.shockwave_timer = 0.6;
        self.shake = self.shake.max(4.5);
        let origin = self.player_pos;
        for e in self.enemies.iter_mut() {
            if e.pos.sub(origin).norm() <= 82.0 {
                e.hp -= 22.0;
                e.status.stun = 1.4;
            }
        }
        for b in self.bosses.iter_mut() {
            if !b.eigen_shield_active && b.pos.sub(origin).norm() <= 86.0 {
                b.hp -= 20.0;
                b.status.stun = b.status.stun.max(1.2);
            }
        }
        self.push_text(origin, "SPARTAN SHOCKWAVE!", "#facc15");
        true
    }

    /// Perfect Guard / Parry (Guardian Shield via `Space`):
    /// Membuka perisai emas `0.25s` ke arah kursor untuk memantulkan proyektil `1.6x` & men-stun penyerang!
    pub fn cast_parry(&mut self, aim: Vec2) -> bool {
        if self.parry_cd > 0.0 {
            return false;
        }
        let dir = self.aim_dir(aim);
        self.last_facing = dir;
        self.parry_dir = dir;
        self.parry_timer = PARRY_TIME;
        self.parry_cd = PARRY_CD;
        true
    }

    pub fn cast_melee(&mut self, aim: Vec2) -> bool {
        if self.melee_cd > 0.0 {
            return false;
        }
        let dir = self.aim_dir(aim);
        self.last_facing = dir;

        // 3-Hit Combo Crescent Slash bergantian kiri-kanan + micro-lunge maju ala Sephiria
        let step = (self.combo_step % 3) + 1;
        self.combo_step = step % 3;
        self.combo_reset_timer = 0.78;
        self.swing_dir = -self.swing_dir;

        let is_finisher = step == 3;
        self.melee_cd = if is_finisher { 0.34 } else { 0.24 };

        // Micro-lunge maju ke arah kursor (kecuali sedang dash)
        if self.dash_timer <= 0.0 {
            let lunge = if is_finisher { 175.0 } else { 125.0 };
            self.player_vel = dir.scale(lunge);
        }

        let origin = self.player_pos;
        let rage_mult = if self.rage_timer > 0.0 { 1.4 } else { 1.0 };
        let (range, half_ang, dmg, knock, arm_slam, label, color) = if self.axe_in_hand {
            let base = (if self.weapon_upgraded { 14.0 } else { 10.0 }) * rage_mult;
            let d = if is_finisher { base * 1.6 } else { base };
            let rng = if is_finisher { 42.0 } else { 34.0 };
            let ang = if is_finisher { 72.0 } else { 54.0 };
            let knk = if is_finisher { 115.0 } else { 40.0 };
            let lbl = if self.rage_timer > 0.0 { "RAGE CLEAVE!" } else if is_finisher { "-16 FINISHER!" } else { "-10 CLEAVE" };
            (rng, ang, d, knk, is_finisher, lbl, if self.rage_timer > 0.0 { "#f87171" } else if is_finisher { "#38bdf8" } else { "#e2e8f0" })
        } else {
            (32.0, 58.0, 7.0 * rage_mult, 215.0, true, "SHIELD BASH!", "#fbbf24")
        };

        self.slash_fx = Some(SlashFx {
            origin,
            dir,
            radius: range,
            half_angle_deg: half_ang,
            combo_step: step,
            swing_dir: self.swing_dir,
            life: if is_finisher { 0.22 } else { 0.16 },
        });

        let mut hit_positions = Vec::new();
        for e in self.enemies.iter_mut() {
            if in_cone(origin, dir, e.pos, range, half_ang) {
                e.hp -= dmg;
                e.vel = dir.scale(knock);
                e.hit_flash = 0.08;
                if arm_slam {
                    e.slam_armed = true;
                }
                hit_positions.push(e.pos);
            }
        }
        for b in self.bosses.iter_mut() {
            if in_cone(origin, dir, b.pos, range + 8.0, half_ang) {
                if !b.eigen_shield_active {
                    let mult = Self::boss_direct_damage_mult(b, dir);
                    b.hp -= dmg * mult;
                    b.hit_flash = 0.08;
                    if arm_slam {
                        b.vel = dir.scale(knock * 0.85);
                        b.slam_armed = true;
                    }
                    hit_positions.push(b.pos);
                }
            }
        }
        self.trigger_props_in_cone(origin, dir, range, half_ang);
        if !hit_positions.is_empty() {
            self.hitstop_ms = self.hitstop_ms.max(if is_finisher { 45 } else { 28 });
            self.shake = self.shake.max(if is_finisher { 3.2 } else { 1.8 });
            if self.rage_timer > 0.0 {
                self.hp = (self.hp + 4.0 * (hit_positions.len() as f32)).min(self.max_hp);
            } else {
                self.rage = (self.rage + 5.0).min(100.0);
            }
        }
        for p in hit_positions {
            self.push_text(p, label, color);
        }
        true
    }

    fn trigger_props_in_cone(&mut self, origin: Vec2, dir: Vec2, range: f32, half_ang: f32) {
        let mut broken = Vec::new();
        for prop in self.props.iter_mut() {
            if prop.intact
                && matches!(prop.kind, "crate" | "urn" | "astral_urn" | "valhalla_urn" | "barrel" | "stone_pillar" | "ice_crystal" | "fire_crystal")
                && in_cone(origin, dir, prop.pos, range + 6.0, half_ang)
            {
                prop.intact = false;
                broken.push((prop.kind, prop.pos));
            }
        }
        for (kind, pos) in broken {
            self.handle_broken_prop(kind, pos);
        }
    }

    fn handle_broken_prop(&mut self, kind: &'static str, pos: Vec2) {
        match kind {
            "crate" | "urn" | "astral_urn" | "valhalla_urn" | "barrel" => {
                let pkind = if self.next_pickup_id % 3 == 0 { "ember_orb" } else { "healthstone" };
                let id = self.next_pickup_id;
                self.next_pickup_id += 1;
                self.pickups.push(Pickup { id, kind: pkind, pos });
            }
            "ice_crystal" => {
                self.push_text(pos, "KRISTAL ES MELEDAK!", "#38bdf8");
                self.shake = self.shake.max(3.5);
                for e in self.enemies.iter_mut() {
                    if e.pos.sub(pos).norm() <= 58.0 {
                        e.hp -= 16.0;
                        e.status.slow = 3.5;
                        e.hit_flash = 0.08;
                    }
                }
                for b in self.bosses.iter_mut() {
                    if !b.eigen_shield_active && b.pos.sub(pos).norm() <= 62.0 {
                        b.hp -= 14.0;
                        b.status.slow = 2.5;
                        b.hit_flash = 0.08;
                    }
                }
            }
            "fire_crystal" => {
                self.push_text(pos, "KRISTAL BARA MELEDAK!", "#fb923c");
                self.shake = self.shake.max(4.0);
                for e in self.enemies.iter_mut() {
                    if e.pos.sub(pos).norm() <= 58.0 {
                        e.hp -= 18.0;
                        e.status.burn = 3.5;
                        e.hit_flash = 0.08;
                    }
                }
                for b in self.bosses.iter_mut() {
                    if !b.eigen_shield_active && b.pos.sub(pos).norm() <= 62.0 {
                        b.hp -= 16.0;
                        b.status.burn = 3.0;
                        b.hit_flash = 0.08;
                    }
                }
            }
            _ => {}
        }
    }

    fn collect_pickups(&mut self) {
        let player = self.player_pos;
        let mut gained = Vec::new();
        self.pickups.retain(|pk| {
            if pk.pos.sub(player).norm() <= 16.0 {
                gained.push((pk.kind, pk.pos));
                false
            } else {
                true
            }
        });
        for (kind, pos) in gained {
            if kind == "healthstone" {
                self.hp = (self.hp + 15.0).min(self.max_hp);
                self.push_text(pos, "+15 HP HEALTHSTONE", "#4ade80");
            } else {
                self.rage = (self.rage + 15.0).min(100.0);
                self.push_text(pos, "+15 RAGE EMBER", "#fb923c");
            }
        }
    }

    fn boss_direct_damage_mult(b: &StageBoss, incoming_dir: Vec2) -> f32 {
        if b.status.stun > 0.0 {
            return 1.35;
        }
        match b.stage {
            // Mattugr Helson menahan 70% serangan dari arah depan totemnya
            0 if incoming_dir.dot(b.facing) < -0.2 => 0.30,
            // Frost Ancient menahan 85% serangan biasa saat inti kristal dadanya tertutup
            1 if !b.core_open => 0.15,
            _ => 1.0,
        }
    }

    fn update_axe(&mut self, dt: f32) {
        let Some(mut axe) = self.axe.take() else {
            return;
        };
        if axe.pinned_gear.is_some() {
            self.axe = Some(axe);
            return;
        }

        if !axe.returning {
            let step = axe.vel.scale(dt);
            axe.pos = axe.pos.add(step);
            axe.traveled += step.norm();
            if axe.traveled >= AXE_RANGE || self.tile_under(axe.pos) == Tile::Wall {
                axe.returning = true;
                axe.hit_ids.clear();
            }
        } else {
            let to_player = self.player_pos.sub(axe.pos);
            if to_player.norm() < AXE_CATCH {
                self.axe_in_hand = true;
                self.shake = self.shake.max(1.5);
                let at = self.player_pos;
                self.push_text(at, "KAPAK TERTANGKAP", "#7dd3fc");
                return;
            }
            axe.vel = to_player.direction_or(Vec2::new(1.0, 0.0)).scale(AXE_RETURN_SPEED);
            axe.pos = axe.pos.add(axe.vel.scale(dt));
        }

        // Cek apakah kapak menancap di Roda Gigi Rune (Gear Pinning!)
        if !axe.returning {
            if let Some(gear) = self
                .mechanisms
                .iter_mut()
                .find(|m| m.kind == "rune_gear" && !m.active && m.pos.sub(axe.pos).norm() <= 16.0)
            {
                gear.active = true;
                axe.pos = gear.pos;
                axe.vel = Vec2::new(0.0, 0.0);
                axe.pinned_gear = Some(gear.id);
                let at = gear.pos;
                self.push_text(at, "RODA GIGI TERKUNCI (TEKAN Q UNTUK CABUT)", "#fbbf24");
                self.axe = Some(axe);
                return;
            }
        }

        // Cek Lonceng Rune pembuka Peti Nornir (+25 Max HP)
        let mut newly_rung_groups = Vec::new();
        for bell in self.mechanisms.iter_mut() {
            if bell.kind == "rune_bell" && !bell.active && bell.pos.sub(axe.pos).norm() <= 16.0 {
                bell.active = true;
                bell.timer = 10.0;
                newly_rung_groups.push((bell.group, bell.pos));
            }
        }
        for (grp, pos) in newly_rung_groups {
            self.push_text(pos, "LONCENG RUNE!", "#38bdf8");
            let all_rung = self
                .mechanisms
                .iter()
                .filter(|m| m.kind == "rune_bell" && m.group == grp)
                .all(|m| m.active);
            if all_rung {
                let mut opened_pos = None;
                for chest in self.mechanisms.iter_mut() {
                    if chest.kind == "nornir_chest" && chest.group == grp && !chest.active {
                        chest.active = true;
                        opened_pos = Some(chest.pos);
                    }
                }
                if let Some(cpos) = opened_pos {
                    self.max_hp += 25.0;
                    self.hp = (self.hp + 25.0).min(self.max_hp);
                    self.push_text(cpos, "PETI NORNIR: +25 MAX HP!", "#34d399");
                }
            }
        }

        let prism = self.prism.as_ref().map(|p| (p.pos, p.radius));
        if let Some((center, radius)) = prism {
            if !axe.transformed && axe.pos.sub(center).norm() <= radius {
                axe.transformed = true;
                axe.vel = apply_matrix(AXE_BOOST, axe.vel);
                self.push_text(center, "A*v PRISM BOOST!", "#e879f9");
            }
        }

        if self.tile_under(axe.pos) == Tile::Pond {
            let c = (axe.pos.x / TILE).floor() as i32;
            let r = (axe.pos.y / TILE).floor() as i32;
            match self.frozen.iter_mut().find(|f| f.0 == c && f.1 == r) {
                Some(f) => f.2 = POND_FREEZE_SECONDS,
                None => self.frozen.push((c, r, POND_FREEZE_SECONDS)),
            }
        }

        let mut dmg = AXE_DAMAGE;
        if axe.transformed {
            dmg *= 1.55;
        }
        if self.weapon_upgraded {
            dmg += 5.0;
        }
        let axe_dir = axe.vel.direction_or(Vec2::new(1.0, 0.0));
        let mut hits = Vec::new();
        for e in self.enemies.iter_mut() {
            if !axe.hit_ids.contains(&e.id) && e.pos.sub(axe.pos).norm() <= AXE_HIT_RADIUS {
                e.hp -= dmg;
                e.status.slow = AXE_SLOW;
                e.hit_flash = 0.08;
                axe.hit_ids.push(e.id);
                hits.push(e.pos);
            }
        }
        for b in self.bosses.iter_mut() {
            let bid = 1000 + b.stage as u32;
            if !axe.hit_ids.contains(&bid) && b.pos.sub(axe.pos).norm() <= AXE_HIT_RADIUS + 6.0 {
                axe.hit_ids.push(bid);
                if b.eigen_shield_active {
                    axe.returning = true;
                    let bp = b.pos;
                    self.texts.push(FloatText { pos: bp, text: "PANTUL! GUNAKAN R".into(), color: "#fbbf24", life: 1.0 });
                } else {
                    let mut mult = Self::boss_direct_damage_mult(b, axe_dir);
                    if b.stage == 2 && axe.transformed {
                        mult *= 1.75; // Dark Elf Lord lemah terhadap kombo E + Q!
                        b.status.slow = 4.0;
                    } else {
                        b.status.slow = AXE_SLOW;
                    }
                    b.hp -= dmg * mult;
                    b.hit_flash = 0.08;
                    self.rage = (self.rage + 12.0).min(100.0);
                    hits.push(b.pos);
                }
            }
        }
        if !hits.is_empty() {
            self.hitstop_ms = self.hitstop_ms.max(45);
            self.shake = self.shake.max(2.2);
        }
        for p in hits {
            self.push_text(p, format!("-{} FROST SLOW", dmg.round()), "#38bdf8");
        }

        let mut broken_props = Vec::new();
        for prop in self.props.iter_mut() {
            if matches!(prop.kind, "crate" | "urn" | "astral_urn" | "valhalla_urn" | "barrel" | "ice_crystal" | "fire_crystal")
                && prop.intact
                && prop.pos.sub(axe.pos).norm() <= AXE_HIT_RADIUS
            {
                prop.intact = false;
                broken_props.push((prop.kind, prop.pos));
            }
        }
        for (kind, pos) in broken_props {
            self.handle_broken_prop(kind, pos);
        }
        self.axe = Some(axe);
    }

    fn update_enemy_projectiles(&mut self, dt: f32) {
        let projectiles = std::mem::take(&mut self.enemy_projectiles);
        let prism = self.prism.as_ref().map(|p| (p.pos, p.radius, p.matrix));
        let mut keep = Vec::new();
        let mut player_damage = 0.0f32;
        let mut reflect_at: Option<Vec2> = None;
        let mut parry_at: Option<Vec2> = None;
        let mut boss_overload_pos: Option<Vec2> = None;

        for mut pr in projectiles {
            pr.life -= dt;
            if pr.life <= 0.0 {
                continue;
            }
            if !pr.reflected {
                if self.parry_timer > 0.0
                    && pr.pos.sub(self.player_pos).norm() <= 18.0
                    && in_cone(self.player_pos, self.parry_dir, pr.pos, 26.0, 80.0)
                {
                    let spd = pr.vel.norm().max(130.0) * 1.6;
                    pr.vel = self.last_facing.scale(spd);
                    pr.reflected = true;
                    pr.life = 2.6;
                    parry_at = Some(self.player_pos);
                    keep.push(pr);
                    continue;
                }
                if let Some((center, radius, matrix)) = prism {
                    if pr.pos.sub(center).norm() <= radius {
                        pr.vel = apply_matrix(matrix, pr.vel);
                        pr.reflected = true;
                        reflect_at = Some(center);
                    }
                }
            }
            pr.pos = pr.pos.add(pr.vel.scale(dt));
            if self.tile_under(pr.pos) == Tile::Wall {
                continue;
            }
            if !pr.reflected {
                if pr.pos.sub(self.player_pos).norm() < 9.0 {
                    player_damage += if pr.from_ancient_boss { 11.0 } else { WISP_SHOT_DAMAGE };
                    continue;
                }
            } else {
                // Cek hantaman balik ke Frost Ancient atau Boss lain!
                if let Some(b) = self.bosses.iter_mut().find(|b| b.pos.sub(pr.pos).norm() <= 18.0) {
                    if b.stage == 1 {
                        b.hp -= 44.0;
                        b.status.stun = 3.5;
                        b.core_open = false;
                        b.hit_flash = 0.08;
                        boss_overload_pos = Some(b.pos);
                    } else if !b.eigen_shield_active {
                        b.hp -= 18.0;
                        b.hit_flash = 0.08;
                        boss_overload_pos = Some(b.pos);
                    }
                    continue;
                }
                if let Some(e) = self.enemies.iter_mut().find(|e| e.pos.sub(pr.pos).norm() <= 11.0) {
                    e.hp -= 14.0;
                    e.hit_flash = 0.08;
                    let at = e.pos;
                    self.texts.push(FloatText { pos: at, text: "-14 DEFLECT".into(), color: "#c084fc", life: 1.0 });
                    continue;
                }
            }
            keep.push(pr);
        }
        self.enemy_projectiles = keep;
        if let Some(at) = parry_at {
            self.hitstop_ms = self.hitstop_ms.max(55);
            self.shake = self.shake.max(4.5);
            self.rage = (self.rage + 15.0).min(100.0);
            self.push_text(at, "PERFECT PARRY!", "#fde047");
        }
        if let Some(at) = reflect_at {
            self.push_text(at, "REFLEKSI MATRIKS A*v!", "#c084fc");
        }
        if let Some(at) = boss_overload_pos {
            self.hitstop_ms = 65;
            self.shake = 5.5;
            self.push_text(at, "CORE OVERLOAD! STUN 3.5s (-44)", "#38bdf8");
        }
        if player_damage > 0.0 {
            self.damage_player(player_damage);
        }
    }

    fn update_enemies(&mut self, dt: f32) {
        let mut enemies = std::mem::take(&mut self.enemies);
        let fov_mult = if self.weather == 1 { 0.7 } else { 1.0 };
        let player = self.player_pos;
        let mut spawned: Vec<EnemyProjectile> = Vec::new();
        let mut events: Vec<(Vec2, String, &'static str)> = Vec::new();
        let mut spotted = 0u32;
        let mut contact_damage = 0.0f32;
        let mut parried_melee = false;

        for e in enemies.iter_mut() {
            e.attack_cd = (e.attack_cd - dt).max(0.0);
            e.shoot_cd -= dt;
            e.status.slow = (e.status.slow - dt).max(0.0);
            e.status.stun = (e.status.stun - dt).max(0.0);
            if e.status.burn > 0.0 {
                e.status.burn = (e.status.burn - dt).max(0.0);
                e.hp -= BURN_DPS * dt;
            }

            if e.vel.norm() > 5.0 {
                // Bila terdorong jatuh ke Jurang Kosmik Bifrost -> langsung tumbang!
                let next_probe = e.pos.add(e.vel.scale(dt));
                if self.tile_under(next_probe) == Tile::Chasm {
                    e.hp = 0.0;
                    events.push((next_probe, "JATUH KE JURANG!".into(), "#fde047"));
                    continue;
                }
                let (pos, vel, impact) = self.step_body(e.pos, e.vel, dt, ENEMY_HALF);
                e.pos = pos;
                e.vel = vel.scale((1.0 - KNOCK_FRICTION * dt).max(0.0));
                if impact >= WALL_SLAM_MIN && e.slam_armed {
                    e.slam_armed = false;
                    e.status.stun = (1.0 + impact / 200.0).min(2.6);
                    e.hp -= 7.0 + impact * 0.04;
                    e.hit_flash = 0.08;
                    events.push((e.pos, "WALL-SLAM STUN!".into(), "#facc15"));
                }
                if e.pos.sub(player).norm() < CONTACT_RANGE + 5.0 && e.attack_cd <= 0.0 && e.status.stun <= 0.0 {
                    if self.parry_timer > 0.0 && in_cone(player, self.parry_dir, e.pos, 38.0, 80.0) {
                        e.status.stun = 1.6;
                        e.vel = e.pos.sub(player).direction_or(Vec2::new(1.0, 0.0)).scale(185.0);
                        e.hit_flash = 0.08;
                        e.attack_cd = 1.2;
                        parried_melee = true;
                    }
                }
            } else {
                e.vel = Vec2::new(0.0, 0.0);
                e.slam_armed = false;
            }
            if e.status.stun > 0.0 {
                e.windup_timer = 0.0;
                e.telegraph_target = None;
                continue;
            }

            let speed_mul = if e.status.slow > 0.0 { 0.58 } else { 1.0 };
            let to_player = player.sub(e.pos);
            let dist = to_player.norm();
            if dist > 480.0 {
                e.telegraph_target = None;
                continue;
            }

            if e.kind == "wisp" {
                e.facing = to_player.direction_or(e.facing);
                e.alerted = dist <= e.fov_range * fov_mult;
                if e.alerted && dist < 58.0 {
                    // Kiting: Wisp mundur menjaga jarak jika Kratos terlalu dekat
                    let away = e.facing.scale(-1.0);
                    let (pos, _, _) = self.step_body(e.pos, away.scale(38.0 * speed_mul), dt, ENEMY_HALF);
                    e.pos = pos;
                }
                if e.alerted && e.shoot_cd <= 0.48 && e.shoot_cd > 0.0 {
                    e.telegraph_target = Some(player);
                } else {
                    e.telegraph_target = None;
                }
                if e.alerted && e.shoot_cd <= 0.0 {
                    e.shoot_cd = 2.2;
                    e.telegraph_target = None;
                    spawned.push(EnemyProjectile {
                        pos: e.pos,
                        vel: e.facing.scale(WISP_SHOT_SPEED),
                        reflected: false,
                        from_ancient_boss: false,
                        life: 3.2,
                    });
                }
                continue;
            }

            let range = e.fov_range * fov_mult;
            if trainer_can_see(e.pos, e.facing, player, range, e.fov_deg) && !e.alerted {
                e.alerted = true;
                spotted += 1;
                events.push((e.pos, "!".into(), "#f87171"));
            } else if e.alerted && dist > e.fov_range * 2.6 {
                e.alerted = false;
                e.windup_timer = 0.0;
                e.telegraph_target = None;
            }

            if e.alerted {
                let dir = to_player.direction_or(e.facing);
                if e.windup_timer > 0.0 {
                    e.windup_timer -= dt;
                    if e.windup_timer <= 0.0 {
                        e.telegraph_target = None;
                        e.vel = e.lunge_dir.scale(190.0 * speed_mul);
                        e.attack_cd = 1.15;
                    }
                    continue;
                }
                e.facing = dir;
                if dist < CONTACT_RANGE + 3.0 && e.attack_cd <= 0.0 {
                    if self.parry_timer > 0.0 && in_cone(player, self.parry_dir, e.pos, 38.0, 80.0) {
                        e.status.stun = 1.6;
                        e.vel = e.pos.sub(player).direction_or(Vec2::new(1.0, 0.0)).scale(185.0);
                        e.hit_flash = 0.08;
                        e.attack_cd = 1.2;
                        parried_melee = true;
                    } else {
                        e.attack_cd = 1.0;
                        contact_damage += CONTACT_DAMAGE;
                    }
                    continue;
                }
                if dist <= 46.0 && e.attack_cd <= 0.0 {
                    e.windup_timer = 0.45;
                    e.lunge_dir = dir;
                    e.telegraph_target = Some(e.pos.add(dir.scale(44.0)));
                    continue;
                }
                let (pos, _, _) = self.step_body(e.pos, dir.scale(CHASE_SPEED * speed_mul), dt, ENEMY_HALF);
                e.pos = pos;
            } else if e.p2.sub(e.p1).norm() > 1.0 {
                let target = if e.to_p2 { e.p2 } else { e.p1 };
                let to_target = target.sub(e.pos);
                if to_target.norm() < 3.0 {
                    e.to_p2 = !e.to_p2;
                } else {
                    let dir = to_target.normalize();
                    e.facing = dir;
                    let (pos, _, _) = self.step_body(e.pos, dir.scale(PATROL_SPEED * speed_mul), dt, ENEMY_HALF);
                    e.pos = pos;
                }
            }
        }

        enemies.retain(|e| e.hp > 0.0);
        self.enemies = enemies;
        self.enemy_projectiles.extend(spawned);
        self.spotted_count += spotted;
        for (pos, text, color) in events {
            self.push_text(pos, text, color);
        }
        if parried_melee {
            self.hitstop_ms = self.hitstop_ms.max(55);
            self.shake = self.shake.max(4.5);
            self.rage = (self.rage + 15.0).min(100.0);
            self.push_text(player, "PERFECT PARRY!", "#fde047");
        }
        if contact_damage > 0.0 {
            self.damage_player(contact_damage);
        }
    }

    fn update_bosses(&mut self, dt: f32) {
        let mut bosses = std::mem::take(&mut self.bosses);
        let player = self.player_pos;
        let current_stage = self.stage_index();
        let mut spawned: Vec<EnemyProjectile> = Vec::new();
        let mut events: Vec<(Vec2, String, &'static str)> = Vec::new();
        let mut player_dmg = 0.0f32;
        let mut defeated_stages = Vec::new();

        for b in bosses.iter_mut() {
            b.status.slow = (b.status.slow - dt).max(0.0);
            b.status.stun = (b.status.stun - dt).max(0.0);
            if b.status.burn > 0.0 {
                b.status.burn = (b.status.burn - dt).max(0.0);
                if !b.eigen_shield_active {
                    b.hp -= BURN_DPS * dt;
                }
            }
            if b.stage == 3 && !b.shield_broken_once && b.hp <= b.max_hp * 0.5 {
                b.shield_broken_once = true;
                b.eigen_shield_active = true;
                events.push((b.pos, "SIGRUN: EIGEN AEGIS AKTIF!".into(), "#fde047"));
            }

            if b.vel.norm() > 5.0 {
                let (pos, vel, impact) = self.step_body(b.pos, b.vel, dt, BOSS_HALF);
                b.pos = pos;
                b.vel = vel.scale((1.0 - KNOCK_FRICTION * dt).max(0.0));
                if impact >= WALL_SLAM_MIN && b.slam_armed {
                    b.slam_armed = false;
                    b.charging = false;
                    b.status.stun = if b.stage == 0 { 3.0 } else { 1.8 };
                    b.hp -= 12.0;
                    events.push((b.pos, "BOSS WALL-SLAM STUN!".into(), "#fde047"));
                }
            } else {
                b.vel = Vec2::new(0.0, 0.0);
                b.slam_armed = false;
                b.charging = false;
            }

            if b.hp <= 0.0 {
                defeated_stages.push((b.stage, b.name, b.pos));
                continue;
            }
            if b.status.stun > 0.0 || b.stage != current_stage {
                continue;
            }

            let to_player = player.sub(b.pos);
            let dist = to_player.norm();
            if dist > 380.0 {
                continue;
            }
            let dir = to_player.direction_or(b.facing);
            let speed_mul = if b.status.slow > 0.0 { 0.55 } else { 1.0 };
            b.action_timer -= dt;

            match b.stage {
                // Stage 1: Mattugr Helson (Telegraph -> Bull Charge -> Wall-Slam sendiri jika meleset!)
                0 => {
                    if b.telegraph_target.is_some() {
                        if b.action_timer <= 0.0 {
                            b.telegraph_target = None;
                            b.charging = true;
                            b.slam_armed = true;
                            b.vel = b.charge_dir.scale(225.0);
                            b.action_timer = 2.8;
                        }
                    } else if b.action_timer <= 0.0 {
                        b.charge_dir = dir;
                        b.facing = dir;
                        b.telegraph_target = Some(b.pos.add(dir.scale(150.0)));
                        b.action_timer = 0.75;
                    } else {
                        b.facing = dir;
                        let (pos, _, _) = self.step_body(b.pos, dir.scale(34.0 * speed_mul), dt, BOSS_HALF);
                        b.pos = pos;
                    }
                    if dist < 17.0 {
                        if self.parry_timer > 0.0 && in_cone(player, self.parry_dir, b.pos, 42.0, 80.0) {
                            b.status.stun = 1.6;
                            b.charging = false;
                            b.vel = b.pos.sub(player).direction_or(Vec2::new(1.0, 0.0)).scale(175.0);
                            b.hit_flash = 0.08;
                            events.push((player, "PERFECT PARRY!".into(), "#fde047"));
                        } else {
                            player_dmg += 12.0 * dt * 4.0;
                        }
                    }
                }
                // Stage 2: Frost Ancient (Membuka inti dada & menembakkan sinar es untuk dipantulkan E)
                1 => {
                    b.facing = dir;
                    b.phase_timer += dt;
                    b.core_open = (b.phase_timer % 4.4) >= 1.6;
                    if b.core_open && b.action_timer <= 0.0 {
                        b.action_timer = 1.1;
                        spawned.push(EnemyProjectile {
                            pos: b.pos,
                            vel: dir.scale(145.0),
                            reflected: false,
                            from_ancient_boss: true,
                            life: 3.4,
                        });
                    }
                }
                // Stage 3: Svartaljofurr (Lincah menerjang & menembak tombak cahaya)
                2 => {
                    b.facing = dir;
                    if b.action_timer <= 0.0 {
                        b.action_timer = 2.1;
                        b.vel = dir.scale(195.0 * speed_mul);
                        spawned.push(EnemyProjectile {
                            pos: b.pos,
                            vel: dir.scale(150.0),
                            reflected: false,
                            from_ancient_boss: false,
                            life: 2.8,
                        });
                    } else {
                        let perp = Vec2::new(-dir.y, dir.x);
                        let (pos, _, _) = self.step_body(b.pos, perp.scale(48.0 * speed_mul), dt, BOSS_HALF);
                        b.pos = pos;
                    }
                }
                // Stage 4: Valkyrie Queen Sigrun (Siklus Markov [[0.8, 0.3], [0.2, 0.7]] + Dive / Wing Orbs)
                _ => {
                    b.facing = dir;
                    b.phase_timer += dt;
                    if b.phase_timer >= 3.8 {
                        b.phase_timer = 0.0;
                        let p_atk = 0.80 * b.markov_attack_prob + 0.30 * (1.0 - b.markov_attack_prob);
                        b.markov_attack_prob = p_atk;
                        b.rng_seed = b.rng_seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                        let draw = (b.rng_seed as f64 / 4_294_967_296.0) as f32;
                        b.markov_stance = if draw < p_atk { 0 } else { 1 };
                        if b.markov_stance == 0 {
                            b.charge_dir = dir;
                            b.telegraph_target = Some(player);
                            b.action_timer = 0.75;
                        } else {
                            for spread in [-0.32f32, 0.0, 0.32] {
                                let c = spread.cos();
                                let s = spread.sin();
                                let sdir = Vec2::new(dir.x * c - dir.y * s, dir.x * s + dir.y * c);
                                spawned.push(EnemyProjectile {
                                    pos: b.pos,
                                    vel: sdir.scale(150.0),
                                    reflected: false,
                                    from_ancient_boss: false,
                                    life: 3.2,
                                });
                            }
                        }
                    }
                    if b.telegraph_target.is_some() && b.action_timer <= 0.0 {
                        b.telegraph_target = None;
                        b.vel = b.charge_dir.scale(260.0 * speed_mul);
                    }
                    if dist < 17.0 {
                        if self.parry_timer > 0.0 && in_cone(player, self.parry_dir, b.pos, 42.0, 80.0) {
                            b.status.stun = 1.6;
                            b.vel = b.pos.sub(player).direction_or(Vec2::new(1.0, 0.0)).scale(185.0);
                            b.hit_flash = 0.08;
                            events.push((player, "PERFECT PARRY!".into(), "#fde047"));
                        } else {
                            player_dmg += 14.0 * dt * 4.0;
                        }
                    }
                }
            }
        }

        bosses.retain(|b| b.hp > 0.0);
        self.bosses = bosses;
        self.enemy_projectiles.extend(spawned);
        for (pos, text, color) in events {
            self.push_text(pos, text, color);
        }
        for (st, name, pos) in defeated_stages {
            self.boss_cleared_mask |= 1 << st;
            if st < 2 {
                self.runes_mask |= 1 << (st + 1);
            }
            self.hitstop_ms = 80;
            self.shake = 6.5;
            self.push_text(pos, format!("{name} DIKALAHKAN! GERBANG TERBUKA"), "#34d399");
        }
        if player_dmg > 0.0 {
            self.damage_player(player_dmg);
        }
    }

    fn collect_runes(&mut self) {
        for (i, rune_pos) in RUNE_POSITIONS.iter().enumerate() {
            // Rune 1 & 2 dijaga oleh Boss Stage 1 & 2; Rune 0 & 3 ditemukan lewat eksplorasi labirin Stage 1 & 3!
            if (i == 1 || i == 2) && (self.boss_cleared_mask & (1 << (i - 1)) == 0) {
                continue;
            }
            let bit = 1u8 << i;
            if self.runes_mask & bit == 0 && rune_pos.sub(self.player_pos).norm() <= RUNE_PICKUP_RADIUS {
                self.runes_mask |= bit;
                self.push_text(*rune_pos, BIFROST_RUNES[i].name, "#fde047");
            }
        }
    }

    fn respawn(&mut self) {
        self.player_pos = checkpoint_for_stage(self.stage_index());
        self.player_vel = Vec2::new(0.0, 0.0);
        self.hp = self.max_hp;
        if let Some(axe) = self.axe.take() {
            if let Some(gid) = axe.pinned_gear {
                for m in self.mechanisms.iter_mut().filter(|m| m.id == gid) {
                    m.active = false;
                }
            }
        }
        self.axe_in_hand = true;
        self.prism = None;
        self.enemy_projectiles.clear();
        self.dash_timer = 0.0;
        self.grace_timer = 1.0;
        self.respawn_flash = true;
        let at = self.player_pos;
        self.push_text(at, "KEMBALI KE CHECKPOINT STAGE", "#f8fafc");
    }

    pub fn calibrate_bifrost(&mut self, idx_a: usize, idx_b: usize, c1: f32, c2: f32) -> bool {
        if idx_a == idx_b || idx_a >= BIFROST_RUNES.len() || idx_b >= BIFROST_RUNES.len() {
            return false;
        }
        let need = (1u8 << idx_a) | (1u8 << idx_b);
        if self.runes_mask & need != need {
            return false;
        }
        let ok = verify_bifrost_beam(
            BIFROST_RUNES[idx_a].vec,
            BIFROST_RUNES[idx_b].vec,
            c1,
            c2,
            BIFROST_TARGET,
            0.05,
        );
        if ok {
            self.bridge_open = true;
            let at = self.player_pos;
            self.push_text(at, "JEMBATAN BIFROST TERBENTANG!", "#7dd3fc");
        }
        ok
    }

    pub fn calibrate_gjallarhorn(&mut self, det: f64, x: f64, y: f64) -> bool {
        if !det.is_finite() || !x.is_finite() || !y.is_finite() {
            return false;
        }
        let ok = (det - (-5.0)).abs() <= 1e-2 && (x - 2.0).abs() <= 1e-2 && (y - (-1.0)).abs() <= 1e-2;
        if ok {
            self.serpent_summoned = true;
            self.weapon_upgraded = true;
            self.shake = self.shake.max(6.5);
            let at = self.player_pos;
            self.push_text(at, "JORMUNGANDR BANGKIT: EITR IMBUED!", "#34d399");
        }
        ok
    }

    pub fn export_save_dto(&self) -> SaveDto {
        SaveDto {
            pos_x: self.player_pos.x,
            pos_y: self.player_pos.y,
            player_hp: self.hp,
            spotted_count: self.spotted_count,
            collected_runes_mask: self.runes_mask,
            serpent_summoned: self.serpent_summoned,
            bridge_open: self.bridge_open,
            weapon_upgraded: self.weapon_upgraded,
            current_weather: self.weather,
            eigen_shield_broken: self.bosses.iter().all(|b| b.stage != 3 || b.shield_broken_once),
            boss_defeated: self.boss_cleared_mask & (1 << 3) != 0,
            best_clear_ms: None,
        }
    }

    pub fn snapshot(&self) -> RenderSnapshot {
        let fov_mult = if self.weather == 1 { 0.7 } else { 1.0 };
        let st = self.stage_index();
        let (av_dir, eigen_locked) = Self::eigen_alignment(self.last_facing);

        let active_stage_boss = self
            .bosses
            .iter()
            .find(|b| b.stage == st && b.stage < 3)
            .map(|b| StageBossSnap {
                stage: b.stage,
                name: b.name.into(),
                kind: b.kind.into(),
                x: b.pos.x,
                y: b.pos.y,
                hp: b.hp,
                max_hp: b.max_hp,
                core_open: b.core_open,
                charging: b.charging,
                telegraph_target: b.telegraph_target.map(|t| [t.x, t.y]),
                telegraph_progress: if b.telegraph_target.is_some() { (1.0 - b.action_timer / 0.75).clamp(0.0, 1.0) } else { 0.0 },
                hit_flash: b.hit_flash > 0.0,
                facing_x: b.facing.x,
                slowed: b.status.slow > 0.0,
                burning: b.status.burn > 0.0,
                stunned: b.status.stun > 0.0,
            });

        let sigrun_snap = self
            .bosses
            .iter()
            .find(|b| b.stage == 3 && st == 3)
            .map(|b| BossSnap {
                x: b.pos.x,
                y: b.pos.y,
                hp: b.hp,
                max_hp: b.max_hp,
                stance: b.markov_stance,
                markov_next_attack_prob: 0.80 * b.markov_attack_prob + 0.30 * (1.0 - b.markov_attack_prob),
                eigen_shield_active: b.eigen_shield_active,
                shield_matrix: SIGRUN_SHIELD,
                telegraph_target: b.telegraph_target.map(|t| [t.x, t.y]),
                telegraph_progress: if b.telegraph_target.is_some() { (1.0 - b.action_timer / 0.75).clamp(0.0, 1.0) } else { 0.0 },
                hit_flash: b.hit_flash > 0.0,
                facing_x: b.facing.x,
                slowed: b.status.slow > 0.0,
                burning: b.status.burn > 0.0,
                stunned: b.status.stun > 0.0,
            });

        RenderSnapshot {
            stage_index: st,
            weather: self.weather,
            player: PlayerSnap {
                x: self.player_pos.x,
                y: self.player_pos.y,
                vx: self.player_vel.x,
                vy: self.player_vel.y,
                aim_x: self.last_aim.x,
                aim_y: self.last_aim.y,
                av_preview_x: av_dir.x,
                av_preview_y: av_dir.y,
                eigen_locked,
                hp: self.hp,
                max_hp: self.max_hp,
                rage: self.rage,
                axe_in_hand: self.axe_in_hand,
                dashing: self.dash_timer > 0.0,
                parrying: self.parry_timer > 0.0,
                combo_step: self.combo_step,
                spartan_rage: self.rage_timer > 0.0,
            },
            axe_projectile: self.axe.as_ref().map(|a| ProjectileSnap {
                x: a.pos.x,
                y: a.pos.y,
                vx: a.vel.x,
                vy: a.vel.y,
                kind: "leviathan_axe".into(),
                transformed: a.transformed,
                eitr_imbued: self.weapon_upgraded,
            }),
            enemy_projectiles: self
                .enemy_projectiles
                .iter()
                .map(|p| ProjectileSnap {
                    x: p.pos.x,
                    y: p.pos.y,
                    vx: p.vel.x,
                    vy: p.vel.y,
                    kind: if p.from_ancient_boss { "ancient_beam".into() } else { "wisp_bolt".into() },
                    transformed: p.reflected,
                    eitr_imbued: false,
                })
                .collect(),
            prism_field: self.prism.as_ref().map(|p| PrismFieldSnap {
                x: p.pos.x,
                y: p.pos.y,
                radius: p.radius,
                remaining_s: p.remaining,
                matrix: p.matrix,
            }),
            enemies: self
                .enemies
                .iter()
                .map(|e| EnemySnap {
                    id: e.id,
                    kind: e.kind.into(),
                    x: e.pos.x,
                    y: e.pos.y,
                    facing_x: e.facing.x,
                    facing_y: e.facing.y,
                    fov_range: e.fov_range * fov_mult,
                    fov_deg: e.fov_deg,
                    hp: e.hp,
                    max_hp: e.max_hp,
                    slowed: e.status.slow > 0.0,
                    burning: e.status.burn > 0.0,
                    stunned: e.status.stun > 0.0,
                    alerted: e.alerted,
                    telegraph_target: e.telegraph_target.map(|t| [t.x, t.y]),
                    telegraph_progress: if e.kind == "wisp" {
                        if e.telegraph_target.is_some() { (1.0 - e.shoot_cd / 0.48).clamp(0.0, 1.0) } else { 0.0 }
                    } else if e.windup_timer > 0.0 {
                        (1.0 - e.windup_timer / 0.45).clamp(0.0, 1.0)
                    } else {
                        0.0
                    },
                    hit_flash: e.hit_flash > 0.0,
                })
                .collect(),
            boss: sigrun_snap,
            props: self
                .props
                .iter()
                .map(|p| PropSnap { id: p.id, kind: p.kind.into(), x: p.pos.x, y: p.pos.y, intact: p.intact })
                .collect(),
            floating_texts: self
                .texts
                .iter()
                .map(|t| FloatingTextSnap { x: t.pos.x, y: t.pos.y, text: t.text.clone(), color: t.color.into() })
                .collect(),
            cooldowns: self.cooldowns,
            serpent_summoned: self.serpent_summoned,
            bridge_open: self.bridge_open,
            weapon_upgraded: self.weapon_upgraded,
            runes_mask: self.runes_mask,
            spotted_count: self.spotted_count,
            fx: FxCueSnap {
                hitstop_ms: self.hitstop_ms,
                shake_intensity: self.shake,
                slowmo_scale: if self.slowmo_timer > 0.0 { 0.3 } else { 1.0 },
                shockwave_origin: self.shockwave_origin,
                shockwave_progress: if self.shockwave_timer > 0.0 { 1.0 - (self.shockwave_timer / 0.85).min(1.0) } else { 0.0 },
            },
            cone_fx: self.cone_fx.map(|c| ConeFxSnap {
                origin_x: c.origin.x,
                origin_y: c.origin.y,
                dir_x: c.dir.x,
                dir_y: c.dir.y,
                range: W_RANGE,
                half_angle_deg: W_HALF_ANGLE,
                life_s: c.life,
            }),
            frozen_tiles: self.frozen.iter().map(|f| [f.0, f.1]).collect(),
            mechanisms: self
                .mechanisms
                .iter()
                .map(|m| MechanismSnap { id: m.id, kind: m.kind.into(), x: m.pos.x, y: m.pos.y, active: m.active })
                .collect(),
            runes_on_ground: RUNE_POSITIONS
                .iter()
                .enumerate()
                .map(|(i, p)| RunePickupSnap {
                    id: i as u8,
                    name: BIFROST_RUNES[i].name.into(),
                    x: p.x,
                    y: p.y,
                    collected: self.runes_mask & (1 << i) != 0,
                })
                .collect(),
            active_stage_boss,
            boss_cleared_mask: self.boss_cleared_mask,
            axe_pinned: self.axe.as_ref().and_then(|a| a.pinned_gear).is_some(),
            slash_fx: self.slash_fx.map(|s| SlashFxSnap {
                origin_x: s.origin.x,
                origin_y: s.origin.y,
                dir_x: s.dir.x,
                dir_y: s.dir.y,
                radius: s.radius,
                half_angle_deg: s.half_angle_deg,
                combo_step: s.combo_step,
                swing_dir: s.swing_dir,
                life_s: s.life,
            }),
            pickups: self
                .pickups
                .iter()
                .map(|pk| PickupSnap { id: pk.id, kind: pk.kind.into(), x: pk.pos.x, y: pk.pos.y })
                .collect(),
            stage_transition: self.stage_transition,
            respawn_flash: self.respawn_flash,
        }
    }
}
