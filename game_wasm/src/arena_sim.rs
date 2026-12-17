//! Task 4 (Peran 1): perilaku simulasi real-time 60 FPS.
//! Memakai `linalg` (Topik 1 dan 2) dan `basis` (Topik 3). Boss dan Eigen-Breaker `R`
//! adalah milik Peran 2 (`effects.rs`) dan belum ada di sini.

use crate::arena::*;
use crate::basis::{verify_bifrost_beam, BIFROST_RUNES, BIFROST_TARGET};
use crate::contract::*;
use crate::linalg::{in_cone, trainer_can_see, Vec2};

const WALK_SPEED: f32 = 96.0;
const DASH_SPEED: f32 = 260.0;
const DASH_TIME: f32 = 0.16;
const DASH_COOLDOWN: f32 = 0.8;
const GROUND_RATE: f32 = 14.0;
const ICE_RATE: f32 = 1.6;
const WIND_PUSH: f32 = 38.0;

const AXE_SPEED: f32 = 290.0;
const AXE_RETURN_SPEED: f32 = 310.0;
const AXE_RANGE: f32 = 170.0;
const AXE_CATCH: f32 = 14.0;
const AXE_HIT_RADIUS: f32 = 14.0;
const AXE_DAMAGE: f32 = 11.0;
const AXE_SLOW: f32 = 2.5;
const AXE_BOOST: [[f32; 2]; 2] = [[1.5, 0.0], [0.0, 1.5]];
const POND_FREEZE_SECONDS: f32 = 4.0;

const W_RANGE: f32 = 72.0;
const W_HALF_ANGLE: f32 = 35.0;
const W_DAMAGE: f32 = 14.0;
const W_BURN_SECONDS: f32 = 3.0;
const W_KNOCKBACK: f32 = 240.0;
const BURN_DPS: f32 = 3.0;
const KNOCK_FRICTION: f32 = 4.0;
const WALL_SLAM_MIN: f32 = 60.0;

const PRISM_REACH: f32 = 68.0;
const PRISM_RADIUS: f32 = 38.0;
const PRISM_SECONDS: f32 = 3.5;
const HOSTILE_REFLECT: [[f32; 2]; 2] = [[-1.35, 0.0], [0.0, -1.35]];

const CHASE_SPEED: f32 = 44.0;
const PATROL_SPEED: f32 = 30.0;
const CONTACT_RANGE: f32 = 12.0;
const CONTACT_DAMAGE: f32 = 8.0;
const WISP_SHOT_SPEED: f32 = 110.0;
const WISP_SHOT_DAMAGE: f32 = 7.0;
const RUNE_PICKUP_RADIUS: f32 = 12.0;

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
        Enemy::patrolling(1, "draugr", Vec2::new(104.0, 80.0), Vec2::new(104.0, 240.0)),
        Enemy::patrolling(2, "draugr", Vec2::new(200.0, 300.0), Vec2::new(200.0, 420.0)),
        Enemy::patrolling(3, "draugr", Vec2::new(288.0, 80.0), Vec2::new(288.0, 200.0)),
        Enemy::stationary(4, "wisp", Vec2::new(584.0, 168.0), Vec2::new(-1.0, 0.0)),
        Enemy::stationary(5, "wisp", Vec2::new(584.0, 360.0), Vec2::new(-1.0, 0.0)),
    ]
}

fn default_props() -> Vec<Prop> {
    vec![
        Prop { id: 1, kind: "ice_pillar", pos: Vec2::new(220.0, 150.0), intact: true },
        Prop { id: 2, kind: "crate", pos: Vec2::new(72.0, 330.0), intact: true },
        Prop { id: 3, kind: "crate", pos: Vec2::new(300.0, 430.0), intact: true },
    ]
}

impl ArenaState {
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
            axe_in_hand: true,
            dash_timer: 0.0,
            dash_cd: 0.0,
            dash_dir: Vec2::new(1.0, 0.0),
            melee_cd: 0.0,
            axe: None,
            prism: None,
            cone_fx: None,
            enemies: default_enemies(),
            enemy_projectiles: Vec::new(),
            props: default_props(),
            texts: Vec::new(),
            frozen: Vec::new(),
            cooldowns: [0.0; 4],
            runes_mask: runes_mask & 0b1111,
            spotted_count: 0,
            serpent_summoned: false,
            bridge_open,
            weapon_upgraded: upgraded,
            weather: weather.min(2),
            hitstop_ms: 0,
            shake: 0.0,
        };
        let wanted = finite_or(pos, SPAWN);
        s.player_pos = if s.blocked(wanted, PLAYER_HALF) { SPAWN } else { wanted };
        s.last_aim = s.player_pos;
        s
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

    pub fn is_solid_tile(&self, col: i32, row: i32) -> bool {
        match self.tile_at(col, row) {
            Tile::Wall | Tile::Lake | Tile::Chasm => true,
            Tile::Causeway => !self.serpent_summoned,
            Tile::Bridge => !self.bridge_open,
            Tile::Pond => !self.is_frozen(col, row),
            _ => false,
        }
    }

    pub fn blocked(&self, pos: Vec2, half: f32) -> bool {
        let eps = 0.001;
        let x0 = ((pos.x - half) / TILE).floor() as i32;
        let x1 = ((pos.x + half - eps) / TILE).floor() as i32;
        let y0 = ((pos.y - half) / TILE).floor() as i32;
        let y1 = ((pos.y + half - eps) / TILE).floor() as i32;
        (y0..=y1).any(|r| (x0..=x1).any(|c| self.is_solid_tile(c, r)))
    }

    pub fn stage_index(&self) -> u8 {
        ((self.player_pos.x / (STAGE_WIDTH_TILES as f32 * TILE)) as i32).clamp(0, 3) as u8
    }

    pub fn set_serpent_summoned(&mut self, value: bool) {
        self.serpent_summoned = value;
    }

    /// Gerak per sumbu dengan tabrakan dinding. Komponen kecepatan yang menabrak dibuang lewat
    /// `slide_along_wall`, dan besar benturannya (`wall_slam_speed`) dikembalikan sebagai ketiga.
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
        self.texts.push(FloatText { pos, text: text.into(), color, life: 1.0 });
    }

    fn aim_dir(&self, aim: Vec2) -> Vec2 {
        finite_or(aim, self.player_pos)
            .sub(self.player_pos)
            .direction_or(self.last_facing)
    }

    fn damage_player(&mut self, amount: f32) {
        if self.dash_timer > 0.0 {
            return;
        }
        self.hp -= amount;
        self.hitstop_ms = self.hitstop_ms.max(40);
        self.shake = self.shake.max(3.0);
        let at = self.player_pos;
        self.push_text(at, format!("-{}", amount.round()), "#f87171");
    }

    pub fn step(&mut self, dt: f32, move_mask: u8, aim: Vec2) {
        if !dt.is_finite() || dt <= 0.0 {
            return;
        }
        let dt = dt.min(0.1);
        let aim = finite_or(aim, self.player_pos);
        self.last_aim = aim;
        self.last_facing = aim.sub(self.player_pos).direction_or(self.last_facing);
        self.tick_timers(dt);
        self.move_player(dt, move_mask);
        self.update_axe(dt);
        self.update_enemy_projectiles(dt);
        self.update_enemies(dt);
        self.collect_runes();
        if self.hp <= 0.0 {
            self.respawn();
        }
    }

    fn tick_timers(&mut self, dt: f32) {
        self.hitstop_ms = 0;
        self.shake *= 0.85;
        for cd in self.cooldowns.iter_mut() {
            *cd = (*cd - dt).max(0.0);
        }
        self.dash_cd = (self.dash_cd - dt).max(0.0);
        self.dash_timer = (self.dash_timer - dt).max(0.0);
        self.melee_cd = (self.melee_cd - dt).max(0.0);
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
            let target = input_dir.scale(WALK_SPEED);
            let blend = (rate * dt).min(1.0);
            self.player_vel = self.player_vel.add(target.sub(self.player_vel).scale(blend));
        }
        let wind = self.wind_at(self.player_pos);
        let (pos, total, _) = self.step_body(self.player_pos, self.player_vel.add(wind), dt, PLAYER_HALF);
        self.player_pos = pos;
        self.player_vel = total.sub(wind);
    }

    pub fn cast_q(&mut self, aim: Vec2) -> bool {
        if !self.axe_in_hand || self.cooldowns[0] > 0.0 {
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
        let mut hits = Vec::new();
        for e in self.enemies.iter_mut() {
            if in_cone(origin, dir, e.pos, W_RANGE, W_HALF_ANGLE) {
                e.hp -= W_DAMAGE;
                e.status.burn = W_BURN_SECONDS;
                e.vel = dir.scale(W_KNOCKBACK);
                e.slam_armed = true;
                hits.push(e.pos);
            }
        }
        if !hits.is_empty() {
            self.hitstop_ms = self.hitstop_ms.max(50);
            self.shake = self.shake.max(3.0);
        }
        for p in hits {
            self.push_text(p, format!("-{} BURN", W_DAMAGE.round()), "#fb923c");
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
        self.push_text(at, "KUBAH MATRIKS", "#c084fc");
        true
    }

    pub fn cast_melee(&mut self, aim: Vec2) -> bool {
        if self.melee_cd > 0.0 {
            return false;
        }
        let dir = self.aim_dir(aim);
        self.last_facing = dir;
        self.melee_cd = 0.35;
        let origin = self.player_pos;
        let (range, half_ang, dmg, knock, arm_slam, label, color) = if self.axe_in_hand {
            let d = if self.weapon_upgraded { 13.0 } else { 10.0 };
            (30.0, 50.0, d, 35.0, false, "-10 CLEAVE", "#e2e8f0")
        } else {
            (28.0, 55.0, 6.0, 200.0, true, "SHIELD BASH!", "#fbbf24")
        };

        let mut hit_positions = Vec::new();
        for e in self.enemies.iter_mut() {
            if in_cone(origin, dir, e.pos, range, half_ang) {
                e.hp -= dmg;
                e.vel = dir.scale(knock);
                if arm_slam {
                    e.slam_armed = true;
                }
                hit_positions.push(e.pos);
            }
        }
        for prop in self.props.iter_mut() {
            if prop.intact && in_cone(origin, dir, prop.pos, range, half_ang) {
                prop.intact = false;
            }
        }
        if !hit_positions.is_empty() {
            self.hitstop_ms = self.hitstop_ms.max(35);
            self.shake = self.shake.max(2.0);
        }
        for p in hit_positions {
            self.push_text(p, label, color);
        }
        true
    }

    /// Kalibrasi resonansi Tanduk Gjallarhorn (Stage 2 Danau Sembilan):
    /// A = [[1, 2], [2, -1]], b = [0, 5] -> det(A) = -5, solusi unik (x, y) = (2, -1).
    /// Saat integrasi branch `zidane`, dapat dihubungkan langsung ke `matrix_small::solve_spl_2x2`.
    pub fn calibrate_gjallarhorn(&mut self, det: f64, x: f64, y: f64) -> bool {
        if !det.is_finite() || !x.is_finite() || !y.is_finite() {
            return false;
        }
        let ok = (det - (-5.0)).abs() <= 1e-2 && (x - 2.0).abs() <= 1e-2 && (y - (-1.0)).abs() <= 1e-2;
        if ok {
            self.serpent_summoned = true;
            self.weapon_upgraded = true;
            self.shake = self.shake.max(6.0);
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
            eigen_shield_broken: false,
            boss_defeated: false,
            best_clear_ms: None,
        }
    }

    fn update_axe(&mut self, dt: f32) {
        let Some(mut axe) = self.axe.take() else {
            return;
        };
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

        let prism = self.prism.as_ref().map(|p| (p.pos, p.radius));
        if let Some((center, radius)) = prism {
            if !axe.transformed && axe.pos.sub(center).norm() <= radius {
                axe.transformed = true;
                axe.vel = apply_matrix(AXE_BOOST, axe.vel);
                self.push_text(center, "A*v BOOST", "#e879f9");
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
            dmg *= 1.5;
        }
        if self.weapon_upgraded {
            dmg += 4.0;
        }
        let mut hits = Vec::new();
        for e in self.enemies.iter_mut() {
            if !axe.hit_ids.contains(&e.id) && e.pos.sub(axe.pos).norm() <= AXE_HIT_RADIUS {
                e.hp -= dmg;
                e.status.slow = AXE_SLOW;
                axe.hit_ids.push(e.id);
                hits.push(e.pos);
            }
        }
        if !hits.is_empty() {
            self.hitstop_ms = self.hitstop_ms.max(50);
            self.shake = self.shake.max(2.0);
        }
        for p in hits {
            self.push_text(p, format!("-{} FROST SLOW", dmg.round()), "#38bdf8");
        }

        let mut broken = Vec::new();
        for prop in self.props.iter_mut() {
            if prop.intact && prop.pos.sub(axe.pos).norm() <= AXE_HIT_RADIUS {
                prop.intact = false;
                broken.push(prop.pos);
            }
        }
        for p in broken {
            self.push_text(p, "HANCUR", "#cbd5e1");
        }
        self.axe = Some(axe);
    }

    fn update_enemy_projectiles(&mut self, dt: f32) {
        let projectiles = std::mem::take(&mut self.enemy_projectiles);
        let prism = self.prism.as_ref().map(|p| (p.pos, p.radius, p.matrix));
        let mut keep = Vec::new();
        let mut player_damage = 0.0f32;
        let mut reflect_at: Option<Vec2> = None;
        for mut pr in projectiles {
            pr.life -= dt;
            if pr.life <= 0.0 {
                continue;
            }
            if !pr.reflected {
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
                if pr.pos.sub(self.player_pos).norm() < 8.0 {
                    player_damage += WISP_SHOT_DAMAGE;
                    continue;
                }
            } else if let Some(e) = self.enemies.iter_mut().find(|e| e.pos.sub(pr.pos).norm() <= 10.0) {
                e.hp -= 12.0;
                let at = e.pos;
                self.texts.push(FloatText { pos: at, text: "-12 DEFLECT".into(), color: "#c084fc", life: 1.0 });
                continue;
            }
            keep.push(pr);
        }
        self.enemy_projectiles = keep;
        if let Some(at) = reflect_at {
            self.push_text(at, "REFLEKSI A*v", "#c084fc");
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
                let (pos, vel, impact) = self.step_body(e.pos, e.vel, dt, ENEMY_HALF);
                e.pos = pos;
                e.vel = vel.scale((1.0 - KNOCK_FRICTION * dt).max(0.0));
                if impact >= WALL_SLAM_MIN && e.slam_armed {
                    e.slam_armed = false;
                    e.status.stun = (0.9 + impact / 200.0).min(2.5);
                    e.hp -= 6.0 + impact * 0.04;
                    events.push((e.pos, "WALL-SLAM STUN!".into(), "#facc15"));
                }
            } else {
                e.vel = Vec2::new(0.0, 0.0);
                e.slam_armed = false;
            }
            if e.status.stun > 0.0 {
                continue;
            }

            let speed_mul = if e.status.slow > 0.0 { 0.6 } else { 1.0 };
            let to_player = player.sub(e.pos);
            let dist = to_player.norm();

            if e.kind == "wisp" {
                e.facing = to_player.direction_or(e.facing);
                e.alerted = dist <= e.fov_range * fov_mult;
                if e.alerted && e.shoot_cd <= 0.0 {
                    e.shoot_cd = 2.2;
                    spawned.push(EnemyProjectile {
                        pos: e.pos,
                        vel: e.facing.scale(WISP_SHOT_SPEED),
                        reflected: false,
                        life: 3.0,
                    });
                }
                continue;
            }

            let range = e.fov_range * fov_mult;
            if trainer_can_see(e.pos, e.facing, player, range, e.fov_deg) && !e.alerted {
                e.alerted = true;
                spotted += 1;
                events.push((e.pos, "!".into(), "#f87171"));
            } else if e.alerted && dist > e.fov_range * 2.5 {
                e.alerted = false;
            }

            if e.alerted {
                let dir = to_player.direction_or(e.facing);
                e.facing = dir;
                let (pos, _, _) = self.step_body(e.pos, dir.scale(CHASE_SPEED * speed_mul), dt, ENEMY_HALF);
                e.pos = pos;
                if dist < CONTACT_RANGE && e.attack_cd <= 0.0 {
                    e.attack_cd = 1.0;
                    contact_damage += CONTACT_DAMAGE;
                }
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
        if contact_damage > 0.0 {
            self.damage_player(contact_damage);
        }
    }

    fn collect_runes(&mut self) {
        for (i, rune_pos) in RUNE_POSITIONS.iter().enumerate() {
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
        self.axe = None;
        self.axe_in_hand = true;
        self.prism = None;
        self.enemy_projectiles.clear();
        self.dash_timer = 0.0;
        let at = self.player_pos;
        self.push_text(at, "KEMBALI KE CHECKPOINT", "#f8fafc");
    }

    /// Altar Bifrost: dua Rune yang sudah dikumpulkan dan bebas linear, dengan koefisien
    /// `(c1, c2)` sehingga `c1*a + c2*b` mengenai kristal sasaran.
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
            self.push_text(at, "JEMBATAN BIFROST TERBENTANG", "#7dd3fc");
        }
        ok
    }

    pub fn snapshot(&self) -> RenderSnapshot {
        let fov_mult = if self.weather == 1 { 0.7 } else { 1.0 };
        RenderSnapshot {
            stage_index: self.stage_index(),
            weather: self.weather,
            player: PlayerSnap {
                x: self.player_pos.x,
                y: self.player_pos.y,
                vx: self.player_vel.x,
                vy: self.player_vel.y,
                aim_x: self.last_aim.x,
                aim_y: self.last_aim.y,
                av_preview_x: 0.0,
                av_preview_y: 0.0,
                eigen_locked: false,
                hp: self.hp,
                max_hp: self.max_hp,
                rage: 0.0,
                axe_in_hand: self.axe_in_hand,
                dashing: self.dash_timer > 0.0,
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
                    kind: "wisp_bolt".into(),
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
                })
                .collect(),
            boss: None,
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
                slowmo_scale: 1.0,
                shockwave_origin: None,
                shockwave_progress: 0.0,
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
        }
    }
}
