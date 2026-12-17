use super::*;
use crate::basis::BIFROST_RUNES;
use crate::contract::RenderSnapshot;
use crate::linalg::Vec2;

/// Dunia kosong tanpa musuh/proyektil/prop agar tiap uji terisolasi.
fn open_state() -> ArenaState {
    let mut s = ArenaState::new_default();
    s.enemies.clear();
    s.enemy_projectiles.clear();
    s.props.clear();
    s
}

fn run(s: &mut ArenaState, seconds: f32, mask: u8, aim: Vec2) {
    let dt = 0.025;
    let steps = (seconds / dt).round() as usize;
    for _ in 0..steps {
        s.step(dt, mask, aim);
    }
}

fn run_here(s: &mut ArenaState, seconds: f32, mask: u8) {
    let dt = 0.025;
    for _ in 0..((seconds / dt).round() as usize) {
        let aim = s.player_pos;
        s.step(dt, mask, aim);
    }
}

fn dummy(id: u32, pos: Vec2, facing: Vec2) -> Enemy {
    Enemy::stationary(id, "draugr", pos, facing)
}

#[test]
fn world_has_four_stages_with_gated_causeway_and_bridge() {
    let mut s = open_state();
    assert!(!s.blocked(s.player_pos, PLAYER_HALF));
    assert_eq!(s.stage_index(), 0);
    assert!(s.is_solid_tile(16, 5), "pembatas stage 1 dan 2 harus dinding");
    assert!(!s.is_solid_tile(16, 15), "lorong antar stage harus terbuka");
    assert!(s.is_solid_tile(24, 15), "jalan batu terendam sebelum Jormungandr muncul");
    assert!(s.is_solid_tile(39, 15), "jembatan Bifrost padam sebelum dibentangkan");
    assert!(s.is_solid_tile(39, 5), "jurang Bifrost memutus jalur di luar jembatan");
    s.set_serpent_summoned(true);
    s.bridge_open = true;
    assert!(!s.is_solid_tile(24, 15));
    assert!(!s.is_solid_tile(39, 15));
    assert!(s.is_solid_tile(39, 5), "jurang tetap berbahaya walau jembatan terbuka");
}

#[test]
fn diagonal_input_is_normalized_so_it_is_not_faster_than_straight() {
    let mut s = open_state();
    run_here(&mut s, 0.2, MOVE_UP | MOVE_RIGHT);
    let speed = s.player_vel.norm();
    assert!(speed > 85.0 && speed < 98.0, "kecepatan diagonal = {speed}");
}

#[test]
fn wall_blocks_one_axis_and_player_slides_along_the_other() {
    let mut s = open_state();
    s.player_pos = Vec2::new(240.0, 100.0);
    run_here(&mut s, 0.4, MOVE_RIGHT | MOVE_DOWN);
    assert!(s.player_pos.x <= 256.0 - PLAYER_HALF + 0.01, "x = {}", s.player_pos.x);
    assert!(s.player_pos.y > 110.0, "harus meluncur sepanjang dinding, y = {}", s.player_pos.y);
    assert!(!s.blocked(s.player_pos, PLAYER_HALF));
}

#[test]
fn ice_keeps_momentum_after_release_but_snow_stops_quickly() {
    let mut ice = open_state();
    ice.player_pos = Vec2::new(100.0, 100.0);
    run_here(&mut ice, 0.5, MOVE_RIGHT);
    run_here(&mut ice, 0.3, 0);

    let mut snow = open_state();
    snow.player_pos = Vec2::new(40.0, 328.0);
    run_here(&mut snow, 0.5, MOVE_RIGHT);
    run_here(&mut snow, 0.3, 0);

    assert!(ice.player_vel.norm() > 25.0, "es: {}", ice.player_vel.norm());
    assert!(snow.player_vel.norm() < 10.0, "salju: {}", snow.player_vel.norm());
}

#[test]
fn dash_is_a_burst_with_cooldown() {
    let mut s = open_state();
    s.step(0.025, MOVE_RIGHT | MOVE_DASH, s.player_pos);
    assert!(s.dash_timer > 0.0);
    assert!(s.player_vel.norm() > 200.0);
    run_here(&mut s, 0.5, 0);
    assert!(s.dash_timer <= 0.0);
    let before = s.dash_cd;
    s.step(0.025, MOVE_RIGHT | MOVE_DASH, s.player_pos);
    assert!(before > 0.0);
    assert!(s.dash_timer <= 0.0, "dash kedua harus menunggu cooldown");
}

#[test]
fn zero_offset_aim_uses_last_facing_and_q_throws_axe_through_prism_e() {
    let mut s = open_state();
    let p = s.player_pos;
    assert!(s.cast_e(p), "bidikan tepat di Kratos tidak boleh menghasilkan NaN");
    assert!(s.cast_q(p));
    assert!(!s.axe_in_hand, "kapak harus lepas dari tangan");
    run(&mut s, 0.5, 0, p);
    let axe = s.axe.as_ref().expect("kapak masih terbang");
    assert!(axe.pos.x.is_finite() && axe.pos.y.is_finite());
    assert!(axe.transformed, "kapak yang melewati kubah E harus ditransformasi A*v");
    assert!(!s.cast_q(p), "Q tidak boleh dilempar lagi sebelum kapak kembali");
}

#[test]
fn axe_returns_and_is_caught_by_kratos() {
    let mut s = open_state();
    let p = s.player_pos;
    s.cast_q(Vec2::new(p.x + 100.0, p.y));
    run(&mut s, 2.0, 0, p);
    assert!(s.axe_in_hand);
    assert!(s.axe.is_none());
}

#[test]
fn axe_hit_damages_and_slows_enemy() {
    let mut s = open_state();
    let p = s.player_pos;
    s.enemies.push(dummy(1, Vec2::new(p.x + 100.0, p.y), Vec2::new(1.0, 0.0)));
    let max_hp = s.enemies[0].max_hp;
    s.cast_q(Vec2::new(p.x + 100.0, p.y));
    run(&mut s, 0.5, 0, p);
    let e = &s.enemies[0];
    assert!((e.hp - (max_hp - 11.0)).abs() < 0.01, "hp = {}", e.hp);
    assert!(e.status.slow > 0.0);
}

#[test]
fn axe_flying_over_pond_freezes_it_into_walkable_ice() {
    let mut s = open_state();
    s.player_pos = Vec2::new(56.0, 376.0);
    assert!(s.is_solid_tile(5, 23));
    s.cast_q(Vec2::new(200.0, 376.0));
    run_here(&mut s, 0.3, 0);
    assert!(!s.is_solid_tile(5, 23), "kolam yang dilewati kapak harus membeku");
    assert!(!s.snapshot().frozen_tiles.is_empty());
}

#[test]
fn w_cone_burns_only_targets_inside_the_dot_product_cone() {
    let mut s = open_state();
    let p = s.player_pos;
    s.enemies.push(dummy(1, Vec2::new(p.x + 40.0, p.y + 8.0), Vec2::new(1.0, 0.0)));
    s.enemies.push(dummy(2, Vec2::new(p.x - 40.0, p.y), Vec2::new(-1.0, 0.0)));
    s.enemies.push(dummy(3, Vec2::new(p.x + 40.0, p.y + 60.0), Vec2::new(1.0, 0.0)));
    let max_hp = s.enemies[0].max_hp;
    assert!(s.cast_w(Vec2::new(p.x + 50.0, p.y)));
    assert!((s.enemies[0].hp - (max_hp - 14.0)).abs() < 0.01);
    assert!(s.enemies[0].status.burn > 0.0);
    assert_eq!(s.enemies[1].hp, max_hp, "di belakang Kratos, di luar kerucut");
    assert_eq!(s.enemies[2].hp, max_hp, "terlalu menyamping, di luar kerucut");
    assert!(!s.cast_w(Vec2::new(p.x + 50.0, p.y)), "W harus menunggu cooldown");
}

#[test]
fn w_knockback_into_wall_stuns_but_open_space_does_not() {
    let mut s = open_state();
    s.player_pos = Vec2::new(205.0, 488.0);
    s.enemies.push(dummy(1, Vec2::new(240.0, 488.0), Vec2::new(1.0, 0.0)));
    s.cast_w(Vec2::new(300.0, 488.0));
    run_here(&mut s, 0.4, 0);
    assert!(s.enemies[0].status.stun > 0.5, "stun = {}", s.enemies[0].status.stun);

    let mut open = open_state();
    open.player_pos = Vec2::new(60.0, 488.0);
    open.enemies.push(dummy(1, Vec2::new(95.0, 488.0), Vec2::new(1.0, 0.0)));
    open.cast_w(Vec2::new(200.0, 488.0));
    run_here(&mut open, 1.0, 0);
    assert_eq!(open.enemies[0].status.stun, 0.0);
}

#[test]
fn prism_e_reflects_enemy_projectiles_with_matrix_times_velocity() {
    let mut s = open_state();
    let p = s.player_pos;
    s.cast_e(Vec2::new(p.x + 100.0, p.y));
    let prism_pos = s.prism.as_ref().unwrap().pos;
    s.enemy_projectiles.push(EnemyProjectile {
        pos: Vec2::new(prism_pos.x + 20.0, prism_pos.y),
        vel: Vec2::new(-100.0, 0.0),
        reflected: false,
        life: 3.0,
    });
    s.step(0.025, 0, p);
    let proj = &s.enemy_projectiles[0];
    assert!(proj.reflected);
    assert!((proj.vel.x - 135.0).abs() < 1.0 && proj.vel.y.abs() < 1e-3, "vel = {:?}", proj.vel);
}

#[test]
fn patrol_spots_player_once_and_fog_shortens_its_view() {
    let mut s = open_state();
    let p = s.player_pos;
    s.enemies.push(dummy(1, Vec2::new(p.x + 60.0, p.y), Vec2::new(-1.0, 0.0)));
    run(&mut s, 0.1, 0, p);
    assert_eq!(s.spotted_count, 1);
    assert!(s.enemies[0].alerted);
    run(&mut s, 0.3, 0, p);
    assert_eq!(s.spotted_count, 1, "terdeteksi berkelanjutan dihitung satu kali");

    let mut fog = ArenaState::new_with(SPAWN, 0, false, false, 1);
    fog.enemies.clear();
    fog.enemies.push(dummy(1, Vec2::new(SPAWN.x + 60.0, SPAWN.y), Vec2::new(-1.0, 0.0)));
    run(&mut fog, 0.1, 0, SPAWN);
    assert_eq!(fog.spotted_count, 0, "kabut memangkas jarak pandang jadi 70%");
}

#[test]
fn runes_are_collected_and_bifrost_needs_independent_collected_runes() {
    let mut s = open_state();
    assert!(!s.calibrate_bifrost(0, 3, 1.2, 1.6), "Rune belum dikumpulkan");
    for i in [0usize, 1, 3] {
        s.player_pos = RUNE_POSITIONS[i];
        s.step(0.025, 0, s.player_pos);
    }
    assert_eq!(s.runes_mask, 0b1011);
    assert!(!s.calibrate_bifrost(0, 1, 2.0, 0.0), "Rune 0 dan 1 kolinear");
    assert!(!s.calibrate_bifrost(0, 0, 1.2, 1.6), "indeks kembar ditolak");
    assert!(!s.calibrate_bifrost(0, 9, 1.2, 1.6), "indeks di luar jangkauan ditolak");
    assert!(!s.calibrate_bifrost(0, 3, 1.0, 1.0), "koefisien salah ditolak");
    assert!(!s.bridge_open);
    assert!(s.calibrate_bifrost(0, 3, 1.2, 1.6));
    assert!(s.bridge_open);
    assert_eq!(BIFROST_RUNES.len(), 4);
}

#[test]
fn death_respawns_at_stage_checkpoint_and_keeps_progress() {
    let mut s = open_state();
    s.runes_mask = 0b0011;
    s.player_pos = Vec2::new(300.0, 264.0);
    s.hp = 0.0;
    s.step(0.025, 0, s.player_pos);
    assert_eq!(s.hp, s.max_hp);
    assert_eq!(s.runes_mask, 0b0011);
    assert_eq!(s.stage_index(), 1);
    assert!((s.player_pos.x - checkpoint_for_stage(1).x).abs() < 1.0);
    assert!(s.axe_in_hand);
}

#[test]
fn non_finite_inputs_never_poison_the_simulation() {
    let mut s = open_state();
    s.step(f32::NAN, MOVE_RIGHT, Vec2::new(f32::NAN, f32::INFINITY));
    s.step(0.025, MOVE_RIGHT, Vec2::new(f32::NAN, f32::INFINITY));
    assert!(s.cast_q(Vec2::new(f32::NAN, 1.0)));
    run(&mut s, 0.2, MOVE_RIGHT, Vec2::new(f32::NAN, f32::NAN));
    assert!(s.player_pos.x.is_finite() && s.player_pos.y.is_finite());
    let json = serde_json::to_string(&s.snapshot()).unwrap();
    let parsed: RenderSnapshot = serde_json::from_str(&json).expect("snapshot harus bisa di-parse ulang");
    assert_eq!(parsed.stage_index, 0);
}

#[test]
fn snapshot_roundtrips_json_with_default_world_content() {
    let s = ArenaState::new_default();
    let snap = s.snapshot();
    assert!(!snap.enemies.is_empty() && !snap.props.is_empty());
    assert!(snap.boss.is_none(), "Boss dikerjakan Peran 2 (effects.rs)");
    assert_eq!(snap.cooldowns, [0.0; 4]);
    let json = serde_json::to_string(&snap).unwrap();
    let back: RenderSnapshot = serde_json::from_str(&json).unwrap();
    assert_eq!(back, snap);
}

#[test]
fn basic_attack_switches_to_shield_bash_knockback_while_axe_is_detached() {
    let mut s = open_state();
    let p = s.player_pos;
    s.enemies.push(dummy(1, Vec2::new(p.x + 20.0, p.y), Vec2::new(-1.0, 0.0)));
    let max_hp = s.enemies[0].max_hp;

    // Saat kapak di tangan: ayunan kapak jarak dekat (damage 10, tanpa knockback besar)
    assert!(s.cast_melee(Vec2::new(p.x + 30.0, p.y)));
    assert!((s.enemies[0].hp - (max_hp - 10.0)).abs() < 0.01);
    assert!(s.enemies[0].vel.norm() < 60.0);

    // Setelah cooldown singkat selesai dan kapak dilempar ke arah lain, melee berubah jadi Shield Bash!
    run_here(&mut s, 0.45, 0);
    assert!(s.cast_q(Vec2::new(p.x, p.y - 100.0)));
    assert!(!s.axe_in_hand);
    assert!(s.cast_melee(Vec2::new(p.x + 30.0, p.y)));
    assert!((s.enemies[0].hp - (max_hp - 16.0)).abs() < 0.01);
    assert!(s.enemies[0].vel.norm() > 150.0, "Shield Bash harus mendorong musuh kuat");
    assert!(s.enemies[0].slam_armed, "Shield Bash juga bisa memicu Wall-Slam jika dekat tembok");
}
