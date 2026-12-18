# God of War: Realms of Vector Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build a portfolio-grade 2D real-time action RPG in Rust/WASM + Axum/SQLite + Hybrid Canvas2D/WebGL2 with DOTA-style skill combos (`Q/W/E/R`) powered by 6 Linear Algebra topics from Starters 1-5, 100% finished, tested, and packaged by **4 Januari 2027** (leaving 5-9 Januari strictly free for writing the final report).

**Architecture:** All 60 FPS movement, projectile vectors, dot-product cone hitboxes, linear transform fields, Markov Boss AI, and eigenvalue shield mechanics execute in a single Rust crate (`god-of-war-tubes/game_wasm`) compiled to WebAssembly. A native Rust `axum` + `rusqlite` backend (`god-of-war-tubes/server`) reuses the same math modules via `#[path]` to verify mathematical sessions and persist progress/leaderboards in `server/game.db`, while a zero-bundler frontend renders pixel-art sprites and `Tab` Vector Sight on Canvas 2D piped through an optional ~80-line WebGL2 post-processing shader (`webgl-fx.js`).

**Tech Stack:** Rust (2021 edition), `wasm-bindgen` / `wasm-pack` (`--target web`), `serde` / `serde_json`, `axum` 0.7, `tower-http`, `rusqlite` (`bundled`), `argon2`, Vanilla ES Modules, HTML5 Canvas 2D, WebGL2 GLSL, Web Audio API.

**Spec:** `docs/PRD_GOD_OF_WAR_REALTIME_DOTA_ALIN.md`

## Global Constraints

- **Hard Development Deadline:** **4 Januari 2027** (100% code, sprites, WebGL2 shaders, `cargo test`, `server/game.db` persistence proof, and `.zip` build completed by 4 Januari so **5-9 Januari 2027** is 100% free of coding and dedicated solely to writing the report).
- **Project Root:** Create all new project files inside `god-of-war-tubes/` so original reference starters (`25ti2103-alin-main/`, `starter2/`, `starter3/`, `starter4/`, `starter5/`) remain untouched.
- **Mandatory Rust Core:** No JavaScript math shortcuts for the 6 Linear Algebra topics; all vector, basis, Markov, matrix/SPL, linear transform, and eigen calculations live in `god-of-war-tubes/game_wasm/src/` and pass `cargo test`.
- **Zero JS Build Step:** Serve `god-of-war-tubes/public/` directly from Axum `ServeDir` (no Node.js/Vite/Webpack dependency).
- **2-Person Git Isolation:** Peran 1 owns `linalg.rs`, `basis.rs`, `arena.rs`, `renderer.js`, `webgl-fx.js`, and `public/sprites/`; Peran 2 owns `markov.rs`, `matrix_small.rs`, `linear_eigen.rs`, `effects.rs`, `server/`, `migrations/`, `index.html`, and `ui-sessions.js`. `game_wasm/src/lib.rs` is the thin shared facade.

## 1. Pembagian Peran & Tenggat Masing-Masing Peran (15 Des 2026 - 4 Jan 2027)

Tenggat tiap peran dipasang **H-1 sebelum hari integrasi** agar masing-masing anggota selesai menguji kodenya sendiri sebelum digabung ke `main`.

### A. Peran 1: Real-Time Arena, Physics & Hybrid WebGL Lead
- **Cakupan Topik Alin:** Topik 1 (Vektor, Norma, Proyeksi Ortogonal), Topik 2 (*Dot Product* Kerucut `W` & FOV), Topik 3 (Basis & Koordinat $\mathbb{R}^2$ Jembatan Bifrost).
- **Kepemilikan File:** `game_wasm/src/{linalg.rs, basis.rs, arena.rs}`, `public/{renderer.js, webgl-fx.js}`, `public/sprites/*`.

| Tahap / Task | Rincian Pekerjaan Peran 1 | Branch Kerja | Tenggat Peran 1 |
| :--- | :--- | :--- | :---: |
| **Setup Awal** | Kerangka folder `god-of-war-tubes/`, `Cargo.toml`, `.gitignore`, & kontrak `RenderSnapshot` di `lib.rs` (bersama Peran 2). | `chore/init-scaffold` | **16 Des 2026** |
| **Task 1** | Implementasi & uji unit `linalg.rs` (Topik 1 & 2) serta `basis.rs` (Topik 3) hingga `cargo test` hijau. | `abhidal` | **19 Des 2026** |
| **Task 4** | Simulasi 60 FPS `arena.rs`: peta 4 Stage (`64x32`, termasuk surutnya Danau Sembilan Jörmungandr), gerak `WASD` + *Dash*, kapak lepas-tangan `Q`, kerucut `W` (*Wall-Slam*), kubah `E`, patroli FOV. | `abhidal` | **23 Des 2026** |
| **Task 6** | Canvas 2D `renderer.js`, sprite `.png` (Kratos, kapak, kepala raksasa Jörmungandr, musuh, Boss), dekorasi hidup 4 Stage, serta hologram `Tab: Mimir's Vector Sight`. | `abhidal` | **26 Des 2026** |
| **Task 7** | Layer shader WebGL2 `webgl-fx.js` (*bloom*, cahaya api/es/tungku, riak air & `mat2` kubah `E`, *shockwave* `R`) + toggle fallback `Shader FX: ON/OFF` & *hit-stop/screen-shake*. | `abhidal` | **31 Des 2026** |
| **Task 9A** | Uji lintas browser/GPU, polesan akhir dekorasi 4 Stage, dan perekaman video/GIF demo portofolio. | `release/v1.0-tubes` | **3 Jan 2027** |

### B. Peran 2: DOTA Effects, Boss Markov/Eigen & Rust Backend Lead
- **Cakupan Topik Alin:** Topik 4 (Rantai Markov Boss & Cuaca), Topik 5 (Matriks/SPL $2\times 2$ Tanduk Gjallarhorn Jörmungandr), Topik 6 (Transformasi Linear $A\mathbf{v}$ & Nilai/Vektor Eigen `R`).
- **Kepemilikan File:** `game_wasm/src/{markov.rs, matrix_small.rs, linear_eigen.rs, effects.rs}`, `server/src/main.rs`, `migrations/01_full_schema.sql`, `public/{index.html, ui-sessions.js}`.

| Tahap / Task | Rincian Pekerjaan Peran 2 | Branch Kerja | Tenggat Peran 2 |
| :--- | :--- | :--- | :---: |
| **Setup Awal** | Review kontrak `RenderSnapshot` di `lib.rs` & skema data save/load bersama Peran 1. | `chore/init-scaffold` | **16 Des 2026** |
| **Task 2** | Implementasi & uji unit `markov.rs` (Topik 4), `matrix_small.rs` (Topik 5), dan `linear_eigen.rs` (Topik 6) hingga `cargo test` hijau. | `zidane` | **18 Des 2026** |
| **Task 3** | Implementasi `effects.rs`: mesin *cooldown* `Q/W/E/R`, *status effects* DOTA (*Frost Slow, Burn DoT, Stun*), cuaca Fimbulwinter, berkah *Eitr Imbued*, AI Boss & perisai *Eigen Aegis*. | `zidane` | **19 Des 2026** |
| **Task 5** | Backend Rust `server/src/main.rs` (Axum + Argon2id) & `01_full_schema.sql`: simpan/muat `game.db`, validator server via `#[path]`, serta endpoint *Hall of Valhalla* leaderboard. | `zidane` | **26 Des 2026** |
| **Task 8** | `index.html`, `ui-sessions.js` & `story.js`: HUD DOTA `Q/W/E/R`, *1-Click Guest Mode*, pemicu Tanduk Gjallarhorn Jörmungandr, tuas *live* Bifrost, *lock-on* Eigen `R`, SFX Web Audio API, serta Title Screen, Main Menu, Pause, Game Over, Victory, kartu pembuka stage, dan dialog bertema lore God of War (PRD Bagian 4A). | `zidane` | **31 Des 2026** |
| **Task 9B** | Pengujian *restart* `server/game.db` dengan akun uji, penulisan `README.md` & `REFERENSI_HITUNGAN_LAPORAN.md`, serta pengemasan arsip `.zip` bersih. | `release/v1.0-tubes` | **3 Jan 2027** |

---

## 2. Jadwal Integrasi Branch Git ke `main`

**Penamaan Branch (Final):** `abhidal` = branch kerja Peran 1, `zidane` = branch kerja Peran 2, `main` = branch integrasi, `release/v1.0-tubes` = branch rilis bersama. Tiap orang memakai satu branch pribadi sepanjang proyek dan di-*merge* ke `main` pada tiap titik integrasi (bukan satu branch per fitur).

Setiap branch dari Peran 1 dan Peran 2 **wajib diintegrasikan ke `main` sehari setelah tenggat individu** pada 5 jadwal berikut:

| Titik Integrasi | Tanggal Integrasi | Branch yang Di-merge ke `main` | Syarat Lolos Merge (*Merge Gate*) |
| :--- | :---: | :--- | :--- |
| **Integrasi 0** | **16 Des 2026** | `chore/init-scaffold` | Kerangka proyek, `.gitignore`, dan kontrak `RenderSnapshot` di `lib.rs` aktif di `main`. |
| **Integrasi 1** | **20 Des 2026** | `abhidal` + `zidane` | `cd game_wasm && cargo test` lulus 100% untuk ke-6 topik matematika & `effects.rs`. |
| **Integrasi 2** | **27 Des 2026** | `abhidal` + `zidane` | `wasm-pack build` sukses, `cd server && cargo test` lulus, dunia 4 Stage tampil di browser & tersimpan ke SQLite. |
| **Integrasi 3** | **1 Jan 2027** | `abhidal` + `zidane` | *Guest Mode*, Login SQLite, HUD DOTA `Q/W/E/R`, pemicu Jörmungandr, shader WebGL2 + toggle `OFF`, dan *Hall of Valhalla* menyatu penuh. |
| **Integrasi 4 (Final)** | **4 Jan 2027** | `release/v1.0-tubes` -> Tag `v1.0-final` | Game 100% tuntas, bukti `server/game.db` terverifikasi setelah *restart*, paket `.zip` siap. **(5 - 9 Jan 2027: *Code Freeze*, fokus menyusun laporan)**. |

**3 Protokol Anti-Konflik saat Integrasi:**
1. Sebelum membuka PR ke `main`, jalankan `git fetch origin && git rebase origin/main` di branch masing-masing lalu pastikan `cargo test` hijau.
2. Masukkan `**/target/` dan `public/pkg/` ke `.gitignore` selama pengembangan fitur agar file biner `.wasm` tidak memicu konflik biner di Git (cukup kompilasi `wasm-pack` secara lokal atau commit paket rilis di Integrasi 4 bila diminta dosen).
3. Hanya `game_wasm/src/lib.rs` yang disentuh kedua peran, dan isinya dibatasi pada deklarasi `pub mod` serta *wrapper* tipis `RealmEngine`.

## Review Focus

1. **Zero-norm aim/movement vectors (`aim == player_pos` when casting `Q` or `W`):** `Vec2::normalize()` on norm `< 1e-6` returns `(0.0, 0.0)`, and skill casting falls back to `last_facing` unit vector `(1.0, 0.0)` instead of propagating `NaN` into projectile positions (tested in Task 1 & Task 4).
2. **Collinear Rune vectors or singular $2\times 2$ matrix (`|det| <= 1e-6`):** `coordinates_in_basis` and `inverse_2x2` return `None` cleanly without `Infinity` values or unlocking the Bifrost bridge / Forge upgrade (tested in Task 1 & Task 2).
3. **Scaled or zero eigenvector inputs & brute-force hits against Boss Eigen Aegis:** `verify_eigenvector` accepts any non-zero scalar multiple ($c\mathbf{v}$, including negative $c$) within relative tolerance while rejecting `(0.0, 0.0)`, and normal `Q/W` hits deal `0` HP damage while `eigen_shield_active` is true (tested in Task 2 & Task 3).
4. **Out-of-range API payloads or duplicate session log submissions to Axum:** Server rejects `weather` outside `0..=2` or non-finite coordinates with `400 Bad Request` and stores `session_logs` safely inside SQLite transactions that survive server restarts (tested in Task 5).
5. **Missing WebGL2 support on older GPUs / lab machines:** If `canvas.getContext('webgl2')` returns `null` or `Shader FX` is toggled off, `webgl-fx.js` bypasses the shader pass cleanly and leaves the primary 2D `<canvas>` visible with zero runtime exceptions (tested in Task 7).

---

### Task 1: `[PERAN 1]` Project Scaffold & Vector/Basis Modules (Topics 1, 2, 3)

**Files:**
- Create: `god-of-war-tubes/game_wasm/Cargo.toml`
- Create: `god-of-war-tubes/game_wasm/src/linalg.rs`
- Create: `god-of-war-tubes/game_wasm/src/basis.rs`
- Create: `god-of-war-tubes/game_wasm/src/lib.rs`

**Interfaces:**
- Produces:
  - `linalg::Vec2 { pub x: f32, pub y: f32 }` with `new`, `dot(self, other: Vec2) -> f32`, `norm(self) -> f32`, `normalize(self) -> Vec2`, `project_onto(self, axis: Vec2) -> Vec2`, `slide_along_wall(self, normal: Vec2) -> Vec2`, `in_cone(origin: Vec2, facing: Vec2, target: Vec2, range: f32, half_angle_deg: f32) -> bool`
  - `basis::determinant(a: Vec2, b: Vec2) -> f32`, `basis::spans_plane(a: Vec2, b: Vec2) -> bool`, `basis::coordinates_in_basis(a: Vec2, b: Vec2, target: Vec2) -> Option<Vec2>`

- [x] **Step 1: Scaffold `god-of-war-tubes/game_wasm/Cargo.toml` and write failing unit tests in `linalg.rs` and `basis.rs`**

Configure `Cargo.toml` with `crate-type = ["cdylib", "rlib"]`, `wasm-bindgen = "0.2"`, `serde = { version = "1.0", features = ["derive"] }`, `serde_json = "1.0"`. Add unit tests in `linalg.rs` and `basis.rs`:

```rust
#[test]
fn zero_vector_normalizes_safely_without_nan() {
    let z = Vec2::new(0.0, 0.0).normalize();
    assert_eq!(z, Vec2::new(0.0, 0.0));
}

#[test]
fn wall_slide_removes_only_normal_component_and_cone_checks_angle() {
    let v = Vec2::new(3.0, -4.0);
    let slid = v.slide_along_wall(Vec2::new(0.0, 1.0));
    assert!((slid.x - 3.0).abs() < 1e-5 && slid.y.abs() < 1e-5);
    assert!(in_cone(Vec2::new(0.0, 0.0), Vec2::new(1.0, 0.0), Vec2::new(50.0, 20.0), 80.0, 35.0));
    assert!(!in_cone(Vec2::new(0.0, 0.0), Vec2::new(1.0, 0.0), Vec2::new(50.0, 60.0), 80.0, 35.0));
}

#[test]
fn dependent_runes_return_none_and_valid_basis_solves_coordinates() {
    assert_eq!(coordinates_in_basis(Vec2::new(2.0, -1.0), Vec2::new(6.0, -3.0), Vec2::new(4.0, 2.0)), None);
    assert_eq!(coordinates_in_basis(Vec2::new(2.0, 1.0), Vec2::new(3.0, 2.0), Vec2::new(5.0, 1.0)), Some(Vec2::new(7.0, -3.0)));
}
```

- [x] **Step 2: Run `cargo test` to verify failure**

Run: `cd god-of-war-tubes/game_wasm; cargo test`
Expected: FAIL (`todo!()` or missing function bodies).

- [x] **Step 3: Implement `linalg.rs` and `basis.rs` and export modules in `lib.rs`**

Use tolerance `1e-6` for zero-norm and zero-determinant guards; `in_cone` returns `true` iff `0 < dist <= range` (or `dist <= 1e-6`) and `dir.dot(facing.normalize()) >= half_angle_deg.to_radians().cos()`.

- [x] **Step 4: Run `cargo test` to verify pass**

Run: `cd god-of-war-tubes/game_wasm; cargo test`
Expected: PASS (all `linalg` and `basis` tests ok).

- [ ] **Step 5: Commit**

```powershell
git add god-of-war-tubes/game_wasm
git commit -m "feat(math): add Euclidean vector and R2 basis modules with edge-case tests"
```

---

### Task 2: `[PERAN 2]` Markov, $2\times 2$ Forge Matrix & Linear/Eigen Modules (Topics 4, 5, 6)

**Files:**
- Create: `god-of-war-tubes/game_wasm/src/markov.rs`
- Create: `god-of-war-tubes/game_wasm/src/matrix_small.rs`
- Create: `god-of-war-tubes/game_wasm/src/linear_eigen.rs`
- Modify: `god-of-war-tubes/game_wasm/src/lib.rs`

**Interfaces:**
- Produces:
  - `markov::Distribution<const N: usize = 2> = [f64; N]`, `markov::Transition<const N: usize = 2> = [[f64; N]; N]`
  - `markov::advance<const N: usize>(dist: Distribution<N>, p: Transition<N>) -> Distribution<N>`
  - `markov::stationary_2x2(p: Transition<2>) -> Distribution<2>`
  - `markov::stationary_3x3(p: Transition<3>) -> Distribution<3>` (power iteration / linear solve to `1e-9`)
  - `markov::sample<const N: usize>(dist: Distribution<N>, seed: u32) -> (usize, u32)`
  - `matrix_small::Mat2 = [[f64; 2]; 2]`, `det2(a: Mat2) -> f64`, `inverse_2x2(a: Mat2) -> Option<Mat2>`, `solve_spl_2x2(a: Mat2, b: [f64; 2]) -> Option<[f64; 2]>`
  - `linear_eigen::apply_linear_transform(a: Mat2, v: [f64; 2]) -> [f64; 2]`, `eigenvalues_2x2(a: Mat2) -> Option<(f64, f64)>`, `eigenspace_basis_2x2(a: Mat2, lambda: f64) -> Option<[f64; 2]>`, `verify_eigenvector(a: Mat2, lambda: f64, v: [f64; 2], tol: f64) -> bool`

- [ ] **Step 1: Write failing unit tests in `markov.rs`, `matrix_small.rs`, and `linear_eigen.rs`**

```rust
#[test]
fn markov_advances_and_finds_2x2_and_3x3_stationary() {
    let p2 = [[0.8, 0.3], [0.2, 0.7]];
    let s2 = stationary_2x2(p2);
    assert!((s2[0] - 0.6).abs() < 1e-9 && (s2[1] - 0.4).abs() < 1e-9);
    let p3 = [[0.70, 0.25, 0.10], [0.25, 0.50, 0.35], [0.05, 0.25, 0.55]];
    let s3 = stationary_3x3(p3);
    let next = advance(s3, p3);
    for i in 0..3 { assert!((s3[i] - next[i]).abs() < 1e-7); }
}

#[test]
fn singular_2x2_returns_none_and_valid_forge_solves() {
    assert_eq!(inverse_2x2([[1.0, 2.0], [2.0, 4.0]]), None);
    assert_eq!(solve_spl_2x2([[1.0, 2.0], [2.0, -1.0]], [0.0, 5.0]), Some([2.0, -1.0]));
}

#[test]
fn eigen_shield_accepts_negative_scaled_eigenvectors_and_rejects_zero() {
    let shield = [[4.0, 1.0], [2.0, 3.0]];
    assert_eq!(eigenvalues_2x2(shield), Some((2.0, 5.0)));
    assert!(verify_eigenvector(shield, 5.0, [-3.0, -3.0], 1e-4));
    assert!(verify_eigenvector(shield, 2.0, [2.0, -4.0], 1e-4));
    assert!(!verify_eigenvector(shield, 5.0, [0.0, 0.0], 1e-4));
}
```

- [ ] **Step 2: Run `cargo test` to verify failure**

Run: `cd god-of-war-tubes/game_wasm; cargo test`
Expected: FAIL.

- [ ] **Step 3: Implement `markov.rs`, `matrix_small.rs`, and `linear_eigen.rs`**

Follow Starter 3 column-stochastic convention (`p[dest][src]`), Cramer/adjugate formula with `|det| > 1e-6` in `matrix_small.rs`, and trace-determinant quadratic + relative residual check `||A*v - lambda*v|| <= tol * ||v||` in `linear_eigen.rs`.

- [ ] **Step 4: Run `cargo test` to verify pass**

Run: `cd god-of-war-tubes/game_wasm; cargo test`
Expected: PASS.

- [ ] **Step 5: Commit**

```powershell
git add god-of-war-tubes/game_wasm/src
git commit -m "feat(math): add Markov, 2x2 matrix/SPL, linear transform, and eigen modules"
```

---

### Task 3: `[PERAN 2]` DOTA Cooldowns, Status Effects & Boss Markov/Eigen State (`effects.rs`)

**Files:**
- Create: `god-of-war-tubes/game_wasm/src/effects.rs`
- Modify: `god-of-war-tubes/game_wasm/src/lib.rs`

**Interfaces:**
- Consumes: `markov::{advance, sample, Distribution, Transition}`, `linear_eigen::{apply_linear_transform, eigenvalues_2x2, verify_eigenvector}`, `matrix_small::Mat2`
- Produces:
  - `SkillSlot { Q, W, E, R }`, `WeatherState` (`Clear = 0`, `Fog = 1`, `Blizzard = 2`)
  - `UnitStatus { pub slow_timer: f32, pub burn_timer: f32, pub burn_tick_accum: f32, pub stun_timer: f32 }`
  - `BossBrain`: holds `hp: f32`, `max_hp: f32`, `stance: u8` (`0 = AerialDive`, `1 = WingOrb`), `markov_dist: Distribution<2>`, `eigen_shield_active: bool`, `shield_broken_once: bool`, `shield_matrix: Mat2` (`[[4.0, 1.0], [2.0, 3.0]]`), `rage_meter: f32`
  - `BossBrain::apply_damage(&mut self, raw_dmg: f32) -> f32` (triggers `eigen_shield_active = true` at `<= 50%` HP once, returns `0.0` while shield active)
  - `BossBrain::try_eigen_break(&mut self, aim_unit: [f64; 2]) -> Option<f64>` (checks if `aim_unit` aligns with any eigenvector of `shield_matrix` within `tol = 0.08` for live aim lock-on; breaks shield and sets `stun_timer = 4.0`)
  - `BossBrain::try_manual_eigen_break(&mut self, l1: f64, l2: f64, v1: [f64; 2], v2: [f64; 2]) -> bool` (exact `1e-3` academic verification mode)

- [ ] **Step 1: Write failing unit tests in `effects.rs`**

```rust
#[test]
fn boss_activates_eigen_aegis_at_half_hp_and_blocks_damage_until_eigen_break() {
    let mut boss = BossBrain::new(200.0);
    let dealt = boss.apply_damage(110.0);
    assert!(dealt > 0.0 && boss.eigen_shield_active);
    assert_eq!(boss.apply_damage(25.0), 0.0);
    let inv_sqrt2 = std::f64::consts::FRAC_1_SQRT_2;
    assert!(boss.try_eigen_break([inv_sqrt2, inv_sqrt2]).is_some());
    assert!(!boss.eigen_shield_active && boss.status.stun_timer >= 3.9);
    assert!(boss.apply_damage(25.0) > 0.0);
}
```

- [ ] **Step 2: Run `cargo test` to verify failure**

Run: `cd god-of-war-tubes/game_wasm; cargo test`
Expected: FAIL.

- [ ] **Step 3: Implement `effects.rs`**

Include cooldown timers (`Q: 3.0s`, `W: 5.0s`, `E: 7.0s`, `R: 12.0s`), weather modifiers (`Clear` -> `+25%` W burn damage, `Fog` -> `0.7x` patrol FOV range, `Blizzard` -> `1.3x` wind push & `+1.0s` Q frost slow), and `BossBrain` Markov 5-second stance advance.

- [ ] **Step 4: Run `cargo test` to verify pass**

Run: `cd god-of-war-tubes/game_wasm; cargo test`
Expected: PASS.

- [ ] **Step 5: Commit**

```powershell
git add god-of-war-tubes/game_wasm/src
git commit -m "feat(combat): add DOTA status effects, weather modifiers, and Boss Eigen Aegis"
```

---

### Task 4: `[PERAN 1]` Real-Time 60 FPS Arena, Detached Axe, Combos & WASM Facade (`arena.rs` & `lib.rs`)

**Files:**
- Create: `god-of-war-tubes/game_wasm/src/arena.rs`
- Modify: `god-of-war-tubes/game_wasm/src/lib.rs`

**Interfaces:**
- Consumes: `linalg::*`, `basis::*`, `matrix_small::*`, `linear_eigen::apply_linear_transform`, `effects::*`
- Produces (`#[wasm_bindgen] pub struct RealmEngine` in `lib.rs`):
  - `RealmEngine::new(pos_x: f32, pos_y: f32, runes_mask: u8, bridge_open: bool, upgraded: bool, weather: u8) -> RealmEngine`
  - `RealmEngine::tick(&mut self, dt: f32, move_mask: u8, aim_x: f32, aim_y: f32) -> String` (JSON `RenderSnapshot`: Kratos pos/vel/dash, `axe_in_hand`, `aim_dir`, `av_preview_dir` for live Eigen sighting, active projectiles, active `PrismField`, enemies + FOV cones, Boss + telegraph + Markov probs, dynamic frozen/ember tiles, hitstop/shake/slowmo cues)
  - `RealmEngine::cast_skill(&mut self, slot: &str, aim_x: f32, aim_y: f32) -> String`
  - `RealmEngine::calibrate_bifrost(&mut self, idx_a: usize, idx_b: usize, c1: f32, c2: f32) -> bool`
  - `RealmEngine::calibrate_forge(&mut self, det: f64, x: f64, y: f64) -> bool`

- [x] **Step 1: Write failing simulation tests in `arena.rs`**

```rust
#[test]
fn throwing_q_detaches_axe_freezes_water_and_prism_e_transforms_velocity() {
    let mut eng = ArenaState::new_default();
    eng.cast_e(Vec2::new(80.0, 128.0));
    eng.cast_q(Vec2::new(32.0, 128.0)); // zero-offset aim must safely use last_facing!
    assert!(!eng.axe_in_hand);
    for _ in 0..20 { eng.step(0.05, 0, Vec2::new(120.0, 128.0)); }
    assert!(eng.axe_projectile.as_ref().map_or(true, |p| p.x.is_finite() && p.transformed));
}

#[test]
fn w_cone_knockback_into_wall_triggers_projection_wall_slam_stun() {
    let mut eng = ArenaState::new_with_test_dummy_near_wall();
    eng.cast_w(Vec2::new(eng.player_pos.x + 40.0, eng.player_pos.y));
    eng.step(0.1, 0, Vec2::new(eng.player_pos.x + 40.0, eng.player_pos.y));
    assert!(eng.enemies[0].status.stun_timer > 0.5);
}
```

- [x] **Step 2: Run `cargo test` to verify failure**

Run: `cd god-of-war-tubes/game_wasm; cargo test`
Expected: FAIL.

- [x] **Step 3: Implement `arena.rs` and `#[wasm_bindgen]` methods in `lib.rs`**

Build the `240x44` 4-Stage grid (`60x44` per stage: Stage 1 Helheim Ice/Wind/Walls + Draugr FOV scouts + Gear Pinning/Hel-Bramble/Nornir + *Mattugr Helson* Frost Troll Boss; Stage 2 Lake of Nine / Jörmungandr Pier + Gjallarhorn Horn + sunken causeway unlocked when `serpent_summoned == true` + *Eitr Imbued* axe upgrade + *Frost Ancient* Boss; Stage 3 Bifrost Chasm + Altar + *Svartáljofurr* Dark Elf Boss; Stage 4 Valhalla Boss Pit + *Valkyrie Queen Sigrun*). Ensure `axe_in_hand == false` switches basic attack to short-range `Shield Bash` knockback until boomerang axe reaches `< 14px` of Kratos, and expose `map_cols`, `map_rows`, `map_tiles`, and `warp_to_stage` on `RealmEngine`.

- [x] **Step 4: Run `cargo test` and test WASM compilation**

Run: `cd god-of-war-tubes/game_wasm; cargo test; wasm-pack build --target web --out-dir ../public/pkg`
Expected: PASS and `god-of-war-tubes/public/pkg/game_wasm_bg.wasm` generated cleanly.

- [ ] **Step 5: Commit**

```powershell
git add god-of-war-tubes/game_wasm
git commit -m "feat(arena): implement 60fps 3-zone simulation, detached axe, prism transform, and wall-slam"
```

---

### Task 5: `[PERAN 2]` Rust Axum Server, Argon2id Auth, SQLite & Hall of Valhalla (`server/` & `migrations/`)

**Files:**
- Create: `god-of-war-tubes/migrations/01_full_schema.sql`
- Create: `god-of-war-tubes/server/Cargo.toml`
- Create: `god-of-war-tubes/server/src/main.rs`

**Interfaces:**
- Consumes: `#[path = "../../game_wasm/src/linalg.rs"]`, `basis.rs`, `matrix_small.rs`, `linear_eigen.rs`
- Produces HTTP JSON Endpoints (serving `../public` at `/`):
  - `POST /api/auth` `{ username, password }` -> sets `HttpOnly` session cookie, returns `{ user_id, save, logs_count }`
  - `GET /api/state` -> returns current `PlayerSave` + solved session flags
  - `POST /api/save` `SavePayload` -> validates finite `pos_x/pos_y`, `weather in 0..=2`, updates `player_saves` and `best_clear_ms`
  - `POST /api/log-session` `{ session_kind, params_json, passed }` -> records academic calculation proof in `session_logs`
  - `GET /api/leaderboard` -> returns top 10 fastest `best_clear_ms` rows from `player_saves JOIN users`

- [ ] **Step 1: Write `01_full_schema.sql`, `server/Cargo.toml`, and failing server validation/persistence tests in `server/src/main.rs`**

```rust
#[test]
fn rejects_invalid_weather_or_nan_and_persists_save_and_logs_across_reopen() {
    let mut conn = setup_in_memory_db().unwrap();
    let uid = register_or_login_db(&mut conn, "kratos_01", "Valhalla-2026!").unwrap();
    assert!(validate_save(&SavePayload::with_weather(9)).is_err());
    save_progress_db(&mut conn, uid, &SavePayload::valid_victory(42_500)).unwrap();
    log_session_db(&mut conn, uid, "boss_eigen", "{\"l1\":2,\"l2\":5}", true).unwrap();
    let loaded = load_progress_db(&conn, uid).unwrap();
    assert!(loaded.boss_defeated && loaded.best_clear_ms == Some(42_500));
}
```

- [ ] **Step 2: Run `cargo test` in `server/` to verify failure**

Run: `cd god-of-war-tubes/server; cargo test`
Expected: FAIL.

- [ ] **Step 3: Implement `server/src/main.rs` using `axum`, `rusqlite` (`bundled`), and `argon2`**

Default port `43110` (overridable via `PORT` env var), `ServeDir::new("../public")`, immediate SQLite transactions, and Argon2id password hashing following `starter3/server/src/main.rs`.

- [ ] **Step 4: Run `cargo test` in `server/` to verify pass**

Run: `cd god-of-war-tubes/server; cargo test`
Expected: PASS.

- [ ] **Step 5: Commit**

```powershell
git add god-of-war-tubes/migrations god-of-war-tubes/server
git commit -m "feat(server): add Axum Argon2id auth, unified SQLite persistence, and Hall of Valhalla"
```

---

### Task 6: `[PERAN 1]` Sprite Set, Canvas 2D Renderer, Procedural Matrix Dash & `Tab` Vector Sight (`renderer.js`)

**Files:**
- Create: `god-of-war-tubes/public/renderer.js`
- Create: `god-of-war-tubes/public/sprites/` (pixel-art `.png` set or procedural pixel-art sprite atlas generator script producing crisp `.png` assets: `kratos.png`, `leviathan-axe.png`, `draugr.png`, `troll.png`, `valkyrie.png`, `runes.png`, `tiles.png`)

**Interfaces:**
- Consumes: `RenderSnapshot` JSON/object returned by `RealmEngine::tick`
- Produces: `export class ArenaRenderer` with `render(snapshot, options)` (`options.vectorSight: boolean`), `screenToWorld(clientX, clientY) -> { x, y }`

- [x] **Step 1: Create crisp Norse pixel-art `.png` sprites in `god-of-war-tubes/public/sprites/` and implement `ArenaRenderer` in `renderer.js`**

Include:
- Scrolling `480x270` logical 16:9 pixel-art viewport (`image-rendering: pixelated`) over the `3840x704` (`240x44` tile = `60x44` per stage) 4-Stage world with **distinct per-stage biome scenery, GoW mechanisms (Gear Pinning, Hel-Bramble, Nornir Chests), & 4 Stage Bosses** (*Mattugr Helson*, *Frost Ancient*, *Svartáljofurr*, *Valkyrie Queen Sigrun*):
  - *Stage 1 (Helheim):* Cracked ice lake detail, frost pines, glowing ice crystal clusters, flickering blue Helheim torches, wind-blown snow streaks, and destructible ice pillars/crates that shatter into debris particles on `Q` or `Wall-Slam` impact.
  - *Stage 2 (Lake of Nine - Jörmungandr):* Deep dark lake water with a massive shadowy serpent silhouette gliding beneath the surface before summoning; wooden pier, golden Tyr's Temple spire, and Gjallarhorn horn pedestal; rising cinematic camera tremor + colossal bearded/scaled **Jörmungandr head sprite** (`64x64`+) with glowing golden eyes breathing gently beside the pier once summoned, lowering the water level to reveal the sunken stone causeway and adding green-cyan *Eitr Imbued* glow particles to the Leviathan Axe.
  - *Stage 3 (Bifrost Chasm):* Cosmic chasm starfield depth + floating rock silhouettes below the cliff edge, engraved Rune Altar circle, pulsing crystal receptor, and animated Bifrost energy bridge.
  - *Stage 4 (Valhalla):* Carved circular Nordic arena floor with central Yggdrasil rune sigil, Einherjar guardian statues, destructible stone pillars, and 6 animated fire braziers around the perimeter whose flame/light color shifts to golden-cyan during Boss `Eigen Aegis` phase.
- Detached `leviathan-axe.png` drawn rotated at `atan2(aim_dir.y, aim_dir.x)` on Kratos's hand only when `snapshot.axe_in_hand === true`, and spinning along projectile `(x, y)` when thrown.
- 2D canvas `ctx.transform(1, 0, shearX, squashY, px, py)` matrix animation + translucent crimson/frost dash afterimages and `50ms` hitstop / screen-shake offset.
- `Tab` **Mimir's Vector Sight** layer: draws velocity arrows $\mathbf{v}$, dot-product cone boundaries ($\pm 35^\circ$), wall normal projection vector $\text{proj}_{\mathbf{n}}\mathbf{v}$, live Eigen aiming rays ($\mathbf{v}$ in cyan vs $A\mathbf{v}$ in gold, pulsing bright gold when locked on!), and Boss Markov transition badge.

- [x] **Step 2: Smoke-check module syntax & asset loading**

Verify `renderer.js` imports cleanly as an ES module with zero hardcoded external CDN images.

- [ ] **Step 3: Commit**

```powershell
git add god-of-war-tubes/public/renderer.js god-of-war-tubes/public/sprites
git commit -m "feat(render): add 3-zone pixel-art Canvas2D renderer, detached axe, and Mimir Vector Sight"
```

---

### Task 7: `[PERAN 1]` Hybrid WebGL2 Post-FX Shader Pass with Safe Fallback (`webgl-fx.js`)

**Files:**
- Create: `god-of-war-tubes/public/webgl-fx.js`

**Interfaces:**
- Consumes: source 2D `<canvas>` + active FX uniforms `{ lights, prismCenter, prismRadius, shockwaveCenter, shockwaveTime, weather }`
- Produces: `export function createPostFX(sourceCanvas, glCanvas)` returning `{ enabled: boolean, setEnabled(on: boolean), render(fxUniforms) }`

- [x] **Step 1: Implement `webgl-fx.js` (~80 lines GLSL WebGL2 post-processor + graceful fallback)**

- Upload `sourceCanvas` via `gl.texImage2D`.
- Fragment shader applies: (a) threshold bloom on Bifrost/fire/ice highlights, (b) dynamic radial point-light tint around Kratos's axe/flame cone, (c) `mat2` UV swirl/refraction inside `prismRadius` (`E`), and (d) expanding radial UV shockwave ring when `shockwaveTime > 0` (`R` Eigen-Break).
- Fallback rule (Review Focus #5): If `!gl` or `setEnabled(false)`, hide `glCanvas` (`glCanvas.hidden = true`) and show `sourceCanvas` (`sourceCanvas.hidden = false`) without throwing.

- [x] **Step 2: Verify `setEnabled(false)` and null-WebGL2 fallback path**

Test toggling `setEnabled(false)` -> `setEnabled(true)` and passing a mock canvas whose `getContext('webgl2')` returns `null` to confirm zero exceptions.

- [ ] **Step 3: Commit**

```powershell
git add god-of-war-tubes/public/webgl-fx.js
git commit -m "feat(webgl): add hybrid WebGL2 bloom, mat2 prism distortion, and shockwave post-fx with fallback"
```

---

### Task 8: `[PERAN 2]` DOTA Skill HUD, 1-Click Guest Mode, Live Bifrost/Forge Controls & Web Audio (`index.html` & `ui-sessions.js`)

**Files:**
- Create: `god-of-war-tubes/public/index.html`
- Create: `god-of-war-tubes/public/ui-sessions.js`
- Create: `god-of-war-tubes/public/story.js`

**Interfaces:**
- Consumes: `init, { RealmEngine }` from `./pkg/game_wasm.js`, `ArenaRenderer` from `./renderer.js`, `createPostFX` from `./webgl-fx.js`, `/api/*` endpoints from Task 5.

- [ ] **Step 1: Build `index.html` and `ui-sessions.js`**

Wire together:
- Landing card with **two entry paths**: **"Instant Play (Portfolio Demo)"** (1-click local session) and **Login / Register Akun SQLite** (`POST /api/auth`) + **Hall of Valhalla** top clear times (`GET /api/leaderboard`).
- Bottom **DOTA HUD Bar**: Kratos HP & Spartan Rage bars, 4 skill boxes (`Q`, `W`, `E`, `R`) with live cooldown radial/timer overlays, Weather badge + `Stationary Px=x` readout, Boss Markov live `% Dive / % Guard` Mimir forecast, `Tab: Vector Sight` toggle, `Shader FX: ON/OFF` toggle, and `Simpan ke SQLite` button.
- **Interactive Bifrost Laser Lever (`F` near Altar):** Real-time sliders for $(c_1, c_2)$ showing live beam $c_1\mathbf{a} + c_2\mathbf{b}$ reaching crystal target (plus expandable *Mode Input Angka Manual* for Bifrost, Brok-Sindri Forge $2\times 2$ SPL/Det, and Eigen-Breaker so academic grading can also test explicit typed wrong/right answers and log them via `POST /api/log-session`).
- Lightweight Web Audio API procedural sound effects (`playAxeThrow`, `playFlameCone`, `playEigenLock`, `playShieldShatter`).
- **Alur layar (PRD Bagian 4A):** `Title Screen -> Main Menu (Mulai Baru / Lanjutkan / Instant Demo / Hall of Valhalla / Pengaturan / Kredit / Masuk) -> Kartu Pembuka Stage -> Gameplay <-> Pause (Esc) -> Game Over / Victory`. `Lanjutkan` hanya aktif bila ada save. Game Over mengulang dari awal stage berjalan tanpa menghapus progres Rune, jembatan, atau upgrade.
- **`story.js`:** data murni berisi 4 kartu pembuka stage (judul, 2-3 baris narasi, tujuan), dialog kunci (Mimir, Atreus, Jörmungandr, Sigrun), teks Game Over, dan kartu penutup. Kartu pembuka hanya tampil otomatis sekali per save lewat `stage_intro_seen_mask`, dan bisa dibuka ulang dari menu Pause. Dialog kecil tampil di bawah layar tanpa menghentikan gerak dan bisa dilewati.
- Review Focus tambahan: `Lanjutkan` tanpa save harus nonaktif (bukan error); menekan `Esc` saat kartu pembuka atau dialog tampil tidak boleh membuat game berjalan di belakang menu; Guest Mode tanpa login tetap bisa menampilkan menu dan narasi.

- [ ] **Step 2: Build WASM & run end-to-end local server check**

Run:
```powershell
cd god-of-war-tubes/game_wasm; wasm-pack build --target web --out-dir ../public/pkg
cd ../server; cargo test
```
Expected: Clean WASM build and passing server tests.

- [ ] **Step 3: Commit**

```powershell
git add god-of-war-tubes/public
git commit -m "feat(ui): wire DOTA HUD, 1-click guest mode, live Bifrost/Eigen controls, and Web Audio SFX"
```

---

### Task 9: `[BERSAMA - 2 s.d. 4 Jan]` Final Game Verification, `game.db` Proof & Clean `.zip` Release

**Files:**
- Create: `god-of-war-tubes/README.md`
- Create: `docs/REFERENSI_HITUNGAN_LAPORAN.md`

- [ ] **Step 1: Execute full verification & populate `god-of-war-tubes/server/game.db` before 4 Januari**

1. Run `cargo test` in both `god-of-war-tubes/game_wasm` and `god-of-war-tubes/server`.
2. Start `cargo run` in `god-of-war-tubes/server`, test **1-Click Guest Mode**, then log in with team NIM/test account, complete Zone 1 -> Bifrost Altar -> Brok-Sindri Forge -> Valkyrie Eigen-Break & victory, click **Simpan ke SQLite**, restart `cargo run`, and confirm full state + `session_logs` + `Hall of Valhalla` reload intact.

- [ ] **Step 2: Write `god-of-war-tubes/README.md` and `docs/REFERENSI_HITUNGAN_LAPORAN.md`**

Document build/run instructions, 2-person role breakdown, and exact in-game matrix/vector parameters + worked answers for all 6 Linear Algebra topics so writing the report on **5-9 Januari** requires zero code changes.

- [ ] **Step 3: Final Release Commit (Max 4 Januari 2027)**

```powershell
git add god-of-war-tubes/README.md docs/REFERENSI_HITUNGAN_LAPORAN.md
git commit -m "docs: finalize v1.0 release README and calculation reference for report"
```
