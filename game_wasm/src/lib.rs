pub mod arena;
mod arena_sim;
pub mod basis;
pub mod contract;
pub mod linalg;

// Slot integrasi Sprint 1 & 2:
// - Peran 2 (Task 2 & 3): pub mod markov; pub mod matrix_small; pub mod linear_eigen; pub mod effects;

use arena::ArenaState;
use linalg::Vec2;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct RealmEngine {
    state: ArenaState,
}

#[wasm_bindgen]
impl RealmEngine {
    #[wasm_bindgen(constructor)]
    pub fn new(
        pos_x: f32,
        pos_y: f32,
        runes_mask: u8,
        bridge_open: bool,
        upgraded: bool,
        weather: u8,
    ) -> RealmEngine {
        let mut state = ArenaState::new_with(
            Vec2::new(pos_x, pos_y),
            runes_mask,
            bridge_open,
            upgraded,
            weather,
        );
        if upgraded {
            state.set_serpent_summoned(true);
        }
        RealmEngine { state }
    }

    pub fn tick(&mut self, dt: f32, move_mask: u8, aim_x: f32, aim_y: f32) -> String {
        self.state.step(dt, move_mask, Vec2::new(aim_x, aim_y));
        serde_json::to_string(&self.state.snapshot()).expect("RenderSnapshot serializable")
    }

    pub fn cast_skill(&mut self, slot: &str, aim_x: f32, aim_y: f32) -> String {
        let aim = Vec2::new(aim_x, aim_y);
        match slot.trim().to_ascii_uppercase().as_str() {
            "Q" => {
                self.state.cast_q(aim);
            }
            "W" => {
                self.state.cast_w(aim);
            }
            "E" => {
                self.state.cast_e(aim);
            }
            "R" => {
                self.state.cast_r(aim);
            }
            "MELEE" | "BASIC" => {
                self.state.cast_melee(aim);
            }
            "PARRY" | "SPACE" => {
                self.state.cast_parry(aim);
            }
            "RAGE" | "X" => {
                self.state.cast_rage();
            }
            _ => {}
        }
        serde_json::to_string(&self.state.snapshot()).expect("RenderSnapshot serializable")
    }

    pub fn grant_grace(&mut self, seconds: f32) {
        self.state.grant_grace(seconds);
    }

    pub fn warp_to_stage(&mut self, stage: u8) -> String {
        self.state.warp_to_stage(stage);
        serde_json::to_string(&self.state.snapshot()).expect("RenderSnapshot serializable")
    }

    pub fn calibrate_bifrost(&mut self, idx_a: usize, idx_b: usize, c1: f32, c2: f32) -> bool {
        self.state.calibrate_bifrost(idx_a, idx_b, c1, c2)
    }

    pub fn calibrate_forge(&mut self, det: f64, x: f64, y: f64) -> bool {
        self.state.calibrate_gjallarhorn(det, x, y)
    }

    pub fn set_weather(&mut self, weather: u8) {
        self.state.weather = weather.min(2);
    }

    pub fn export_save(&self) -> String {
        serde_json::to_string(&self.state.export_save_dto()).expect("SaveDto serializable")
    }

    pub fn map_cols(&self) -> usize {
        arena::COLS
    }

    pub fn map_rows(&self) -> usize {
        arena::ROWS
    }

    /// Mengirim grid peta statis sekali saat inisialisasi agar `renderer.js` menggambar
    /// ubin yang 100% identik dengan grid tabrakan Rust tanpa duplikasi logika peta.
    pub fn map_tiles(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(arena::COLS * arena::ROWS);
        for r in 0..arena::ROWS {
            for c in 0..arena::COLS {
                let code = match self.state.map[r][c] {
                    arena::Tile::Snow => 0,
                    arena::Tile::Ice => 1,
                    arena::Tile::Wind => 2,
                    arena::Tile::Wall => 3,
                    arena::Tile::Pond => 4,
                    arena::Tile::Lake => 5,
                    arena::Tile::Causeway => 6,
                    arena::Tile::Pier => 7,
                    arena::Tile::Chasm => 8,
                    arena::Tile::Bridge => 9,
                    arena::Tile::Stone => 10,
                    arena::Tile::BossGate => 11,
                    arena::Tile::GearGate => 12,
                };
                out.push(code);
            }
        }
        out
    }
}

#[cfg(test)]
mod facade_tests {
    use super::*;
    use crate::contract::{RenderSnapshot, SaveDto};

    #[test]
    fn realm_engine_facade_drives_skills_bifrost_and_jormungandr_horn() {
        let mut eng = RealmEngine::new(56.0, 264.0, 0b1001, false, false, 0);
        let snap_json = eng.tick(0.016, arena::MOVE_RIGHT, 140.0, 264.0);
        let snap: RenderSnapshot = serde_json::from_str(&snap_json).unwrap();
        assert!(snap.player.x > 56.0 && snap.player.axe_in_hand);

        let after_q: RenderSnapshot =
            serde_json::from_str(&eng.cast_skill("Q", 180.0, 264.0)).unwrap();
        assert!(!after_q.player.axe_in_hand && after_q.axe_projectile.is_some());

        // Resonansi Tanduk Gjallarhorn: A = [[1, 2], [2, -1]], b = [0, 5] => det = -5, (x, y) = (2, -1)
        assert!(!eng.calibrate_forge(0.0, 2.0, -1.0));
        assert!(eng.calibrate_forge(-5.0, 2.0, -1.0));

        // Rune 0 (2, -1) & Rune 3 (1, 2) sudah ada di mask 0b1001 => c1 = 1.2, c2 = 1.6 membuka Bifrost
        assert!(eng.calibrate_bifrost(0, 3, 1.2, 1.6));

        let save: SaveDto = serde_json::from_str(&eng.export_save()).unwrap();
        assert!(save.serpent_summoned && save.weapon_upgraded && save.bridge_open);
    }
}
