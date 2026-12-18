use serde::{Deserialize, Serialize};

/// Kontrak bersama Integrasi 0 antara simulasi Rust (Peran 1 & 2),
/// renderer Canvas 2D / WebGL2 (Peran 1), dan HUD / Backend Axum (Peran 2).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RenderSnapshot {
    pub stage_index: u8,
    pub weather: u8,
    pub player: PlayerSnap,
    pub axe_projectile: Option<ProjectileSnap>,
    pub enemy_projectiles: Vec<ProjectileSnap>,
    pub prism_field: Option<PrismFieldSnap>,
    pub enemies: Vec<EnemySnap>,
    pub boss: Option<BossSnap>,
    pub props: Vec<PropSnap>,
    pub floating_texts: Vec<FloatingTextSnap>,
    pub cooldowns: [f32; 4],
    pub serpent_summoned: bool,
    pub bridge_open: bool,
    pub weapon_upgraded: bool,
    pub runes_mask: u8,
    pub spotted_count: u32,
    pub fx: FxCueSnap,
    /// Tambahan Task 4 (kompatibel mundur lewat serde default): kerucut Skill W yang sedang aktif.
    #[serde(default)]
    pub cone_fx: Option<ConeFxSnap>,
    /// Tambahan Task 4: petak kolam Stage 1 yang sedang membeku akibat Skill Q (kolom, baris).
    #[serde(default)]
    pub frozen_tiles: Vec<[i32; 2]>,
    /// Tambahan dunia luas 4-Stage: mekanisme interaktif (roda gigi kapak, Hel-Bramble, Peti Nornir, lonceng, gerbang).
    #[serde(default)]
    pub mechanisms: Vec<MechanismSnap>,
    /// Posisi 4 Batu Rune di dunia agar bisa digambar di peta sebelum dipungut.
    #[serde(default)]
    pub runes_on_ground: Vec<RunePickupSnap>,
    /// Boss penjaga aktif pada Stage 1-3 (Mattugr Helson, Frost Ancient, Svartaljofurr).
    #[serde(default)]
    pub active_stage_boss: Option<StageBossSnap>,
    /// Bitmask Boss tiap stage yang sudah dikalahkan (bit 0..=3).
    #[serde(default)]
    pub boss_cleared_mask: u8,
    /// Menandakan kapak sedang tertancap menahan roda gigi gerbang.
    #[serde(default)]
    pub axe_pinned: bool,
    /// Efek tebasan sabit kombo 3-hit ala Sephiria.
    #[serde(default)]
    pub slash_fx: Option<SlashFxSnap>,
    /// Pickup yang jatuh dari peti/guci pecah (Yggdrasil Healthstone & Spartan Ember).
    #[serde(default)]
    pub pickups: Vec<PickupSnap>,
    /// Menandakan Kratos baru saja memasuki Portal/Tangga perpindahan ke Stage berikutnya (`0..=3`).
    #[serde(default)]
    pub stage_transition: Option<u8>,
    /// Menandakan Kratos baru saja bangkit kembali di checkpoint awal stage.
    #[serde(default)]
    pub respawn_flash: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SlashFxSnap {
    pub origin_x: f32,
    pub origin_y: f32,
    pub dir_x: f32,
    pub dir_y: f32,
    pub radius: f32,
    pub half_angle_deg: f32,
    pub combo_step: u8,
    pub swing_dir: i8,
    pub life_s: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PickupSnap {
    pub id: u32,
    pub kind: String,
    pub x: f32,
    pub y: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MechanismSnap {
    pub id: u32,
    pub kind: String,
    pub x: f32,
    pub y: f32,
    pub active: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RunePickupSnap {
    pub id: u8,
    pub name: String,
    pub x: f32,
    pub y: f32,
    pub collected: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StageBossSnap {
    pub stage: u8,
    pub name: String,
    pub kind: String,
    pub x: f32,
    pub y: f32,
    pub hp: f32,
    pub max_hp: f32,
    pub core_open: bool,
    pub charging: bool,
    pub telegraph_target: Option<[f32; 2]>,
    #[serde(default)]
    pub telegraph_progress: f32,
    #[serde(default)]
    pub hit_flash: bool,
    #[serde(default)]
    pub facing_x: f32,
    pub slowed: bool,
    pub burning: bool,
    pub stunned: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ConeFxSnap {
    pub origin_x: f32,
    pub origin_y: f32,
    pub dir_x: f32,
    pub dir_y: f32,
    pub range: f32,
    pub half_angle_deg: f32,
    pub life_s: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PlayerSnap {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub aim_x: f32,
    pub aim_y: f32,
    pub av_preview_x: f32,
    pub av_preview_y: f32,
    pub eigen_locked: bool,
    pub hp: f32,
    pub max_hp: f32,
    pub rage: f32,
    pub axe_in_hand: bool,
    pub dashing: bool,
    #[serde(default)]
    pub parrying: bool,
    #[serde(default)]
    pub combo_step: u8,
    #[serde(default)]
    pub spartan_rage: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ProjectileSnap {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub kind: String,
    pub transformed: bool,
    pub eitr_imbued: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PrismFieldSnap {
    pub x: f32,
    pub y: f32,
    pub radius: f32,
    pub remaining_s: f32,
    pub matrix: [[f32; 2]; 2],
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct EnemySnap {
    pub id: u32,
    pub kind: String,
    pub x: f32,
    pub y: f32,
    pub facing_x: f32,
    pub facing_y: f32,
    pub fov_range: f32,
    pub fov_deg: f32,
    pub hp: f32,
    pub max_hp: f32,
    pub slowed: bool,
    pub burning: bool,
    pub stunned: bool,
    pub alerted: bool,
    #[serde(default)]
    pub telegraph_target: Option<[f32; 2]>,
    #[serde(default)]
    pub telegraph_progress: f32,
    #[serde(default)]
    pub hit_flash: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BossSnap {
    pub x: f32,
    pub y: f32,
    pub hp: f32,
    pub max_hp: f32,
    pub stance: u8,
    pub markov_next_attack_prob: f32,
    pub eigen_shield_active: bool,
    pub shield_matrix: [[f32; 2]; 2],
    pub telegraph_target: Option<[f32; 2]>,
    #[serde(default)]
    pub telegraph_progress: f32,
    #[serde(default)]
    pub hit_flash: bool,
    #[serde(default)]
    pub facing_x: f32,
    pub slowed: bool,
    pub burning: bool,
    pub stunned: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PropSnap {
    pub id: u32,
    pub kind: String,
    pub x: f32,
    pub y: f32,
    pub intact: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FloatingTextSnap {
    pub x: f32,
    pub y: f32,
    pub text: String,
    pub color: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct FxCueSnap {
    pub hitstop_ms: u16,
    pub shake_intensity: f32,
    pub slowmo_scale: f32,
    pub shockwave_origin: Option<[f32; 2]>,
    pub shockwave_progress: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SaveDto {
    pub pos_x: f32,
    pub pos_y: f32,
    pub player_hp: f32,
    pub spotted_count: u32,
    pub collected_runes_mask: u8,
    pub serpent_summoned: bool,
    pub bridge_open: bool,
    pub weapon_upgraded: bool,
    pub current_weather: u8,
    pub eigen_shield_broken: bool,
    pub boss_defeated: bool,
    pub best_clear_ms: Option<u64>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shared_save_contract_roundtrips_json() {
        let dto = SaveDto {
            pos_x: 48.0,
            pos_y: 128.0,
            player_hp: 100.0,
            spotted_count: 1,
            collected_runes_mask: 0b0101,
            serpent_summoned: true,
            bridge_open: false,
            weapon_upgraded: true,
            current_weather: 2,
            eigen_shield_broken: false,
            boss_defeated: false,
            best_clear_ms: Some(95_400),
        };
        let json = serde_json::to_string(&dto).expect("harus serializable");
        let parsed: SaveDto = serde_json::from_str(&json).expect("harus deserializable");
        assert_eq!(parsed, dto);
    }
}
