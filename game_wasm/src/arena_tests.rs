use super::*;
use crate::basis::BIFROST_RUNES;
use crate::contract::RenderSnapshot;
use crate::linalg::Vec2;

fn open_state() -> ArenaState {
    let mut s = ArenaState::new_default();
    s.enemies.clear();
    s.bosses.clear();
    s.mechanisms.clear();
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

#[test]
fn expanded_world_is_240x44_with_four_boss_gated_stages_and_dev_warp() {
    let mut s = ArenaState::new_default();
    assert_eq!((COLS, ROWS, STAGE_WIDTH_TILES), (240, 44, 60));
    assert_eq!(s.stage_index(), 0);
    assert!(s.is_solid_tile(60, 21), "Gerbang Boss Stage 1->2 terkunci sebelum Mattugr Helson kalah");
    assert!(s.is_solid_tile(75, 21), "Gerbang Roda Gigi Stage 2 terkunci sebelum kapak ditancapkan");
    assert!(s.is_solid_tile(90, 21), "Jalan batu Danau Sembilan terendam sebelum Jormungandr muncul");
    assert!(s.is_solid_tile(151, 21), "Jembatan Bifrost padam sebelum kalibrasi Altar");

    s.boss_cleared_mask |= 1;
    s.set_serpent_summoned(true);
    s.bridge_open = true;
    assert!(!s.is_solid_tile(60, 21));
    assert!(!s.is_solid_tile(90, 21));
    assert!(!s.is_solid_tile(151, 21));

    s.warp_to_stage(3);
    assert_eq!(s.stage_index(), 3);
    assert!(!s.blocked(s.player_pos, PLAYER_HALF));
}

#[test]
fn diagonal_input_is_normalized_so_it_is_not_faster_than_straight() {
    let mut diag = open_state();
    run_here(&mut diag, 0.2, MOVE_UP | MOVE_RIGHT);
    let mut straight = open_state();
    run_here(&mut straight, 0.2, MOVE_RIGHT);
    assert!(
        (diag.player_vel.norm() - straight.player_vel.norm()).abs() < 1e-3,
        "diagonal = {}, lurus = {}",
        diag.player_vel.norm(),
        straight.player_vel.norm()
    );
}

#[test]
fn wall_blocks_one_axis_and_player_slides_along_the_other() {
    let mut s = open_state();
    s.player_pos = Vec2::new(59.0 * TILE, 10.0 * TILE);
    run_here(&mut s, 0.4, MOVE_RIGHT | MOVE_DOWN);
    assert!(s.player_pos.x <= 60.0 * TILE - PLAYER_HALF + 0.01);
    assert!(s.player_pos.y > 10.0 * TILE + 12.0);
}

#[test]
fn ice_keeps_momentum_after_release_but_snow_stops_quickly() {
    let mut ice = open_state();
    ice.player_pos = Vec2::new(22.0 * TILE, 15.0 * TILE);
    run_here(&mut ice, 0.5, MOVE_RIGHT);
    run_here(&mut ice, 0.3, 0);

    let mut snow = open_state();
    snow.player_pos = Vec2::new(5.0 * TILE, 22.0 * TILE);
    run_here(&mut snow, 0.5, MOVE_RIGHT);
    run_here(&mut snow, 0.3, 0);

    assert!(ice.player_vel.norm() > 25.0);
    assert!(snow.player_vel.norm() < 10.0);
}

#[test]
fn gear_pinning_holds_gate_open_allows_shield_bash_and_q_recalls_axe() {
    let mut s = open_state();
    s.player_pos = Vec2::new(71.0 * TILE, 21.0 * TILE);
    s.mechanisms.push(Mechanism {
        id: 10,
        kind: "rune_gear",
        stage: 1,
        pos: Vec2::new(74.0 * TILE, 17.0 * TILE),
        active: false,
        timer: 0.0,
        group: 1,
    });
    assert!(s.is_solid_tile(75, 21), "Gerbang besi masih terkunci");

    // Lempar kapak Q ke roda gigi -> kapak menancap & gerbang terbuka!
    assert!(s.cast_q(Vec2::new(74.0 * TILE, 17.0 * TILE)));
    run_here(&mut s, 0.35, 0);
    assert!(!s.axe_in_hand);
    assert!(s.snapshot().axe_pinned, "kapak harus menancap di roda gigi");
    assert!(!s.is_solid_tile(75, 21), "gerbang roda gigi terbuka selama kapak menancap");

    // Tekan Q kedua kali untuk memanggil kapak kembali ke tangan!
    assert!(s.cast_q(s.player_pos));
    run_here(&mut s, 0.5, 0);
    assert!(s.axe_in_hand, "kapak kembali ke tangan Kratos");
    assert!(s.is_solid_tile(75, 21), "gerbang menutup lagi setelah kapak dicabut");
}

#[test]
fn hel_bramble_burns_with_w_and_three_rune_bells_open_nornir_chest_hp_upgrade() {
    let mut s = open_state();
    let p = s.player_pos;
    s.mechanisms.push(Mechanism {
        id: 1,
        kind: "hel_bramble",
        stage: 0,
        pos: Vec2::new(p.x + 36.0, p.y),
        active: true,
        timer: 0.0,
        group: 0,
    });
    assert!(s.blocked(Vec2::new(p.x + 36.0, p.y), PLAYER_HALF));
    assert!(s.cast_w(Vec2::new(p.x + 50.0, p.y)));
    assert!(!s.mechanisms[0].active, "semak Hel-Bramble harus habis terbakar oleh W");
    assert!(!s.blocked(Vec2::new(p.x + 36.0, p.y), PLAYER_HALF));

    // 3 Lonceng Rune + 1 Peti Nornir (group 1)
    let base_max = s.max_hp;
    for i in 0..3 {
        s.mechanisms.push(Mechanism {
            id: 20 + i,
            kind: "rune_bell",
            stage: 0,
            pos: Vec2::new(p.x + 45.0, p.y),
            active: false,
            timer: 0.0,
            group: 1,
        });
    }
    s.mechanisms.push(Mechanism {
        id: 30,
        kind: "nornir_chest",
        stage: 0,
        pos: Vec2::new(p.x + 20.0, p.y),
        active: false,
        timer: 0.0,
        group: 1,
    });
    assert!(s.cast_q(Vec2::new(p.x + 45.0, p.y)));
    run_here(&mut s, 1.2, 0);
    assert!((s.max_hp - (base_max + 25.0)).abs() < 0.01, "Peti Nornir menambah +25 Max HP");
}

#[test]
fn stage1_troll_resists_frontal_hits_stuns_on_wall_slam_and_unlocks_stage_gate() {
    let mut s = open_state();
    s.player_pos = Vec2::new(56.5 * TILE, 20.0 * TILE);
    s.bosses.push(ArenaState::make_stage_boss(0));
    s.bosses[0].pos = Vec2::new(58.0 * TILE, 20.0 * TILE);
    s.bosses[0].facing = Vec2::new(-1.0, 0.0);
    let start_hp = s.bosses[0].hp;

    // W mendorong Troll ke dinding timur c=60 -> Wall-Slam Stun!
    assert!(s.cast_w(Vec2::new(60.0 * TILE, 20.0 * TILE)));
    run_here(&mut s, 0.3, 0);
    assert!(s.bosses[0].status.stun > 1.5, "Mattugr Helson harus terkena Wall-Slam Stun");
    assert!(s.bosses[0].hp < start_hp);

    // Saat HP Troll habis, Boss Gate Stage 1->2 terbuka dan Rune 1 didapat/tersedia
    s.bosses[0].hp = 4.0;
    s.melee_cd = 0.0;
    s.player_pos = Vec2::new(s.bosses[0].pos.x - 18.0, s.bosses[0].pos.y);
    assert!(s.cast_melee(s.bosses[0].pos));
    run_here(&mut s, 0.05, 0);
    assert!(s.boss_cleared_mask & 1 != 0);
    assert!(!s.is_solid_tile(60, 21));
}

#[test]
fn stage2_frost_ancient_takes_massive_stun_damage_from_reflected_beam_via_prism_e() {
    let mut s = open_state();
    s.warp_to_stage(1);
    let mut ancient = ArenaState::make_stage_boss(1);
    ancient.pos = Vec2::new(s.player_pos.x + 110.0, s.player_pos.y);
    ancient.core_open = true;
    let start_hp = ancient.hp;
    let ancient_pos = ancient.pos;
    s.bosses.push(ancient);

    assert!(s.cast_e(ancient_pos));
    let prism_pos = s.prism.as_ref().unwrap().pos;
    s.enemy_projectiles.push(EnemyProjectile {
        pos: Vec2::new(prism_pos.x + 12.0, prism_pos.y),
        vel: Vec2::new(-140.0, 0.0),
        reflected: false,
        from_ancient_boss: true,
        life: 3.0,
    });
    run_here(&mut s, 0.6, 0);
    assert!(s.bosses[0].status.stun > 2.0, "Sinar pantulan A*v harus meng-overload inti Frost Ancient");
    assert!(s.bosses[0].hp <= start_hp - 35.0);
}

#[test]
fn stage4_valkyrie_sigrun_activates_eigen_aegis_and_shatters_on_eigenvector_r() {
    let mut s = open_state();
    s.warp_to_stage(3);
    let mut sigrun = ArenaState::make_stage_boss(3);
    sigrun.pos = Vec2::new(s.player_pos.x + 60.0, s.player_pos.y + 60.0); // arah (1, 1) = vektor eigen lambda=5!
    sigrun.hp = sigrun.max_hp * 0.48;
    sigrun.eigen_shield_active = true;
    let sigrun_pos = sigrun.pos;
    s.bosses.push(sigrun);

    // Bidik sepanjang (1, 1) -> eigen_locked harus true di snapshot!
    s.step(0.025, 0, sigrun_pos);
    assert!(s.snapshot().player.eigen_locked, "arah (1,1) adalah vektor eigen dari [[4,1],[2,3]]");

    // Tekan R pada arah yang BUKAN vektor eigen (misal (1, 0)) -> gagal memecahkan perisai
    assert!(!s.cast_r(Vec2::new(s.player_pos.x + 80.0, s.player_pos.y)));
    assert!(s.bosses[0].eigen_shield_active);

    // Tekan R pada arah vektor eigen (1, 1) -> Eigen Aegis HANCUR + Stun 4 detik!
    assert!(s.cast_r(sigrun_pos));
    assert!(!s.bosses[0].eigen_shield_active);
    assert!(s.bosses[0].status.stun >= 3.9);
}

#[test]
fn axe_flying_over_pond_freezes_it_and_non_finite_inputs_stay_safe() {
    let mut s = open_state();
    s.player_pos = Vec2::new(23.0 * TILE, 33.0 * TILE);
    assert!(s.is_solid_tile(25, 33));
    s.cast_q(Vec2::new(31.0 * TILE, 33.0 * TILE));
    run(&mut s, 0.3, 0, Vec2::new(f32::NAN, f32::INFINITY));
    assert!(!s.is_solid_tile(25, 33));
    let json = serde_json::to_string(&s.snapshot()).unwrap();
    let back: RenderSnapshot = serde_json::from_str(&json).unwrap();
    assert_eq!(back.stage_index, 0);
    assert_eq!(BIFROST_RUNES.len(), 4);
}

#[test]
fn dense_sephiria_world_has_at_least_32_enemies_and_75_props() {
    let s = ArenaState::new_default();
    assert!(s.enemies.len() >= 32, "enemies = {}", s.enemies.len());
    assert!(s.props.len() >= 75, "props = {}", s.props.len());
}

#[test]
fn three_hit_combo_crescent_slash_emits_fx_and_breaks_crates_into_healthstones() {
    let mut s = open_state();
    s.hp = 60.0;
    let p = s.player_pos;
    s.props.push(Prop { id: 99, kind: "crate", pos: Vec2::new(p.x + 22.0, p.y), intact: true });
    s.enemies.push(Enemy::stationary(99, "draugr", Vec2::new(p.x + 20.0, p.y), Vec2::new(-1.0, 0.0)));

    assert!(s.cast_melee(Vec2::new(p.x + 40.0, p.y)));
    let snap1 = s.snapshot();
    assert_eq!(snap1.slash_fx.as_ref().unwrap().combo_step, 1);
    assert!(snap1.enemies[0].hit_flash);
    assert!(!s.props[0].intact);
    assert!(!s.pickups.is_empty());

    // Dekati pickup agar HP bertambah +15
    s.player_pos = s.pickups[0].pos;
    s.step(0.025, 0, s.player_pos);
    assert!(s.hp >= 75.0 || s.rage >= 15.0);

    run_here(&mut s, 0.3, 0);
    assert!(s.cast_melee(Vec2::new(s.player_pos.x + 40.0, s.player_pos.y)));
    assert_eq!(s.snapshot().slash_fx.as_ref().unwrap().combo_step, 2);

    run_here(&mut s, 0.3, 0);
    assert!(s.cast_melee(Vec2::new(s.player_pos.x + 40.0, s.player_pos.y)));
    assert_eq!(s.snapshot().slash_fx.as_ref().unwrap().combo_step, 3);
}

#[test]
fn dash_grants_iframes_and_space_parry_reflects_projectiles_and_stuns_melee() {
    let mut s = open_state();
    let p = s.player_pos;
    let start_hp = s.hp;
    // Dash I-frames kebal proyektil
    s.step(0.025, MOVE_RIGHT | MOVE_DASH, Vec2::new(p.x + 50.0, p.y));
    assert!(s.dash_timer > 0.0);
    s.enemy_projectiles.push(EnemyProjectile {
        pos: s.player_pos,
        vel: Vec2::new(-100.0, 0.0),
        reflected: false,
        from_ancient_boss: false,
        life: 2.0,
    });
    s.step(0.025, 0, Vec2::new(s.player_pos.x + 50.0, s.player_pos.y));
    assert!((s.hp - start_hp).abs() < 0.01, "Dash I-frames harus kebal damage");

    // Reset dash & uji Perfect Parry Space pada proyektil & musuh melee
    s.dash_timer = 0.0;
    s.player_vel = Vec2::new(0.0, 0.0);
    s.enemy_projectiles.clear();
    let aim = Vec2::new(s.player_pos.x + 60.0, s.player_pos.y);
    assert!(s.cast_parry(aim));
    s.enemy_projectiles.push(EnemyProjectile {
        pos: Vec2::new(s.player_pos.x + 12.0, s.player_pos.y),
        vel: Vec2::new(-120.0, 0.0),
        reflected: false,
        from_ancient_boss: false,
        life: 2.0,
    });
    let mut attacker = Enemy::stationary(50, "draugr", Vec2::new(s.player_pos.x + 10.0, s.player_pos.y), Vec2::new(-1.0, 0.0));
    attacker.alerted = true;
    s.enemies.push(attacker);
    s.step(0.025, 0, aim);
    assert!(s.enemy_projectiles[0].reflected && s.enemy_projectiles[0].vel.x > 150.0);
    assert!(s.enemies[0].status.stun >= 1.5);
    assert!((s.hp - start_hp).abs() < 0.01);
}

#[test]
fn entering_unlocked_boss_gate_portal_transitions_to_next_stage_checkpoint() {
    let mut s = open_state();
    s.boss_cleared_mask |= 1;
    s.player_pos = Vec2::new(59.4 * TILE, 21.0 * TILE);
    run_here(&mut s, 0.2, MOVE_RIGHT);
    assert_eq!(s.stage_index(), 1);
    assert!(s.player_pos.x >= 63.0 * TILE);
}

#[test]
fn solid_props_block_movement_until_destructible_crate_is_smashed() {
    let mut s = open_state();
    let p = s.player_pos;
    s.props.push(Prop { id: 200, kind: "snowy_boulder", pos: Vec2::new(p.x + 12.0, p.y), intact: true });
    assert!(s.blocked(Vec2::new(p.x + 10.0, p.y), PLAYER_HALF));

    s.props.clear();
    s.props.push(Prop { id: 201, kind: "crate", pos: Vec2::new(p.x + 12.0, p.y), intact: true });
    assert!(s.blocked(Vec2::new(p.x + 10.0, p.y), PLAYER_HALF));
    assert!(s.cast_melee(Vec2::new(p.x + 25.0, p.y)));
    assert!(!s.props[0].intact);
    assert!(!s.blocked(Vec2::new(p.x + 10.0, p.y), PLAYER_HALF));
}

#[test]
fn winding_biome_labyrinth_blocks_straight_line_rush_and_enforces_clean_stage_flow() {
    let s = ArenaState::new_default();

    // 1. Tiap stage harus berupa labirin berkelok (bukan lorong lurus y=22 dari kiri ke kanan):
    let stage1_blocked_straight = (12..=45).any(|c| s.is_solid_tile(c, 22));
    let stage2_blocked_straight = (66..=74).any(|c| s.is_solid_tile(c, 22));
    let stage3_blocked_straight = (128..=142).any(|c| s.is_solid_tile(c, 22));
    let stage4_split_hall = (187..=194).any(|c| s.is_solid_tile(c, 22));
    assert!(stage1_blocked_straight, "Stage 1 harus memaksa eksplorasi berkelok melewati hutan/danau es");
    assert!(stage2_blocked_straight, "Stage 2 harus memaksa rute pesisir berkelok menuju gerbang dermaga");
    assert!(stage3_blocked_straight, "Stage 3 harus memaksa rute pulau melayang berkelok menuju Altar");
    assert!(stage4_split_hall, "Stage 4 harus membelah serambi menjadi dua koridor kembar Einherjar");

    // 2. Alur bersih tanpa gerbang sub-stage tempelan atau portal ganda yang membingungkan:
    for m in &s.mechanisms {
        assert!(
            m.kind != "rune_seal_gate"
                && m.kind != "valhalla_seal_gate"
                && m.kind != "stage_portal",
            "mekanisme membingungkan masih tersisa: {}",
            m.kind
        );
    }

    // 3. Urutan klimaks Stage 3 benar: Batu Rune ke-4 & Altar/Jembatan Bifrost berada SEBELUM pulau Boss Svartaljofurr!
    let altar = s.props.iter().find(|p| p.kind == "bifrost_altar").expect("Altar Bifrost harus ada");
    let dark_elf = s.bosses.iter().find(|b| b.stage == 2).expect("Boss Stage 3 harus ada");
    assert!(
        RUNE_POSITIONS[3].x < altar.pos.x && altar.pos.x < 151.0 * TILE && 151.0 * TILE < dark_elf.pos.x,
        "Urutan Stage 3 harus: Eksplorasi & Rune 4 ({}) -> Altar ({}) -> Jembatan Bifrost -> Pulau Boss ({})",
        RUNE_POSITIONS[3].x,
        altar.pos.x,
        dark_elf.pos.x
    );

    // 4. Tidak ada lagi prop segitiga/kotak raksasa tempelan yang merusak perspektif top-down,
    //    dan tidak ada prop atau musuh yang menumpuk di dalam dinding/air/jurang!
    for p in &s.props {
        assert!(
            p.kind != "mountain_peak" && p.kind != "yggdrasil_root" && p.kind != "giant_rune_arch",
            "prop tempelan belum dihapus: {}",
            p.kind
        );
        let is_boundary_landmark = matches!(
            p.kind,
            "pine_cluster_large"
                | "glacier_outcrop_large"
                | "moss_cliff_large"
                | "astral_monolith_large"
                | "valhalla_pillar_large"
        );
        if p.kind != "jormungandr_head" && !is_boundary_landmark {
            let tc = (p.pos.x / TILE).floor() as i32;
            let tr = (p.pos.y / TILE).floor() as i32;
            assert!(
                !matches!(s.tile_at(tc, tr), Tile::Wall | Tile::Lake | Tile::Chasm),
                "prop {} ({}) berada di ubin tidak valid ({}, {})",
                p.id,
                p.kind,
                tc,
                tr
            );
        }
    }
    for e in &s.enemies {
        let tc = (e.pos.x / TILE).floor() as i32;
        let tr = (e.pos.y / TILE).floor() as i32;
        assert!(
            !matches!(s.tile_at(tc, tr), Tile::Wall | Tile::Lake | Tile::Chasm),
            "musuh {} berada di ubin tidak valid ({}, {})",
            e.id,
            tc,
            tr
        );
    }
}

#[test]
fn props_are_strictly_biome_pure_per_stage_and_include_large_boundary_landmarks() {
    let s = ArenaState::new_default();
    let boundary_kinds = [
        "pine_cluster_large",
        "glacier_outcrop_large",
        "moss_cliff_large",
        "astral_monolith_large",
        "valhalla_pillar_large",
    ];
    for bk in boundary_kinds {
        assert!(
            s.props.iter().any(|p| p.kind == bk),
            "prop besar pembatas labirin '{}' harus tersedia",
            bk
        );
    }

    for p in &s.props {
        let stage = ((p.pos.x / TILE).floor() as usize) / STAGE_WIDTH_TILES;
        let allowed = match stage {
            0 => matches!(
                p.kind,
                "pine_cluster_large"
                    | "glacier_outcrop_large"
                    | "frost_pine"
                    | "small_pine"
                    | "snowy_boulder"
                    | "blue_torch"
                    | "ice_crystal"
                    | "small_crystal"
                    | "rune_tablet"
                    | "crate"
                    | "urn"
            ),
            1 => matches!(
                p.kind,
                "moss_cliff_large"
                    | "moss_boulder"
                    | "gjallarhorn"
                    | "jormungandr_head"
                    | "brazier"
                    | "stone_pillar"
                    | "broken_pillar"
                    | "rune_tablet"
                    | "weapon_rack"
                    | "barrel"
                    | "crate"
                    | "urn"
            ),
            2 => matches!(
                p.kind,
                "astral_monolith_large"
                    | "bifrost_altar"
                    | "crystal_receptor"
                    | "blue_torch"
                    | "stone_pillar"
                    | "broken_pillar"
                    | "rune_tablet"
                    | "ice_crystal"
                    | "small_crystal"
                    | "astral_urn"
            ),
            _ => matches!(
                p.kind,
                "valhalla_pillar_large"
                    | "brazier"
                    | "einherjar_statue"
                    | "shield_rack"
                    | "weapon_rack"
                    | "stone_pillar"
                    | "broken_pillar"
                    | "fire_crystal"
                    | "valhalla_urn"
            ),
        };
        assert!(
            allowed,
            "prop nyasar lintas-bioma ditemukan: '{}' di Stage {} ({}, {})",
            p.kind,
            stage + 1,
            p.pos.x / TILE,
            p.pos.y / TILE
        );
    }
}

#[test]
fn spartan_rage_activates_boosts_damage_heals_on_hit_and_grace_blocks_cheap_hits() {
    let mut s = open_state();
    s.hp = 60.0;
    s.rage = 100.0;
    let p = s.player_pos;
    s.enemies.push(Enemy::stationary(77, "einherjar", Vec2::new(p.x + 20.0, p.y), Vec2::new(-1.0, 0.0)));
    let e_hp_before = s.enemies[0].hp;

    assert!(s.cast_rage());
    assert!(s.snapshot().player.spartan_rage);
    // Ledakan aktivasi + tebasan melee diperkuat (> 14 dmg) & memulihkan HP Kratos!
    assert!(s.cast_melee(Vec2::new(p.x + 35.0, p.y)));
    assert!(s.enemies[0].hp < e_hp_before - 20.0);
    assert!(s.hp > 60.0, "tebasan Spartan Rage harus memberi life-leech HP");

    // Grace period pasca Tactical Pause mencegah proyektil langsung melukai Kratos
    let hp_now = s.hp;
    s.grant_grace(0.5);
    s.enemy_projectiles.push(EnemyProjectile {
        pos: s.player_pos,
        vel: Vec2::new(-90.0, 0.0),
        reflected: false,
        from_ancient_boss: false,
        life: 1.5,
    });
    s.step(0.025, 0, s.player_pos);
    assert!((s.hp - hp_now).abs() < 0.01, "grace period harus melindungi Kratos sesaat setelah kartu ditutup");
}
