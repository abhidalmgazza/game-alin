# God of War: Realms of Vector

Tugas Besar Praktikum Aljabar Linear (`25TI2103`) berbasis **Rust + WebAssembly + Axum/SQLite + Hybrid Canvas 2D & WebGL2 Post-FX**.

## Struktur Direktori & Kepemilikan Peran

```text
god-of-war-tubes/
├── docs/                      # PRD, Implementation Plan, dan Concept Art referensi
├── game_wasm/                 # [RUST - WASM] Simulasi real-time 60 FPS & 6 topik Alin
│   └── src/
│       ├── contract.rs        # [BERSAMA - Integrasi 0] Kontrak RenderSnapshot & DTO
│       ├── lib.rs             # [BERSAMA - Integrasi 0] Facade tipis #[wasm_bindgen]
│       ├── linalg.rs          # [PERAN 1 - Task 1] Vektor, proyeksi, Wall-Slam, Cone/FOV
│       ├── basis.rs           # [PERAN 1 - Task 1] Determinan 2x2, rentang bidang, basis R2
│       ├── arena.rs           # [PERAN 1 - Task 4] Dunia 4 Stage (termasuk Jormungandr)
│       ├── markov.rs          # [PERAN 2 - Task 2] Rantai Markov Boss & cuaca 3-state
│       ├── matrix_small.rs    # [PERAN 2 - Task 2] Invers & SPL 2x2 Tanduk Gjallarhorn
│       ├── linear_eigen.rs    # [PERAN 2 - Task 2] Transformasi A*v & Nilai/Vektor Eigen
│       └── effects.rs         # [PERAN 2 - Task 3] Cooldown Q/W/E/R, Slow/Burn/Stun, Eigen Aegis
├── migrations/                # [PERAN 2 - Task 5] Skema SQLite terpadu
├── server/                    # [PERAN 2 - Task 5] Backend Rust Axum + Argon2id + SQLite
└── public/                    # [PERAN 1 & 2] Canvas 2D, Shader WebGL2, Sprite PNG, HUD DOTA
```

## Perintah Pengujian & Build

1. **Uji Unit Matematika & Simulasi (`game_wasm`):**
   ```powershell
   cd game_wasm
   cargo test
   ```
2. **Kompilasi ke WebAssembly:**
   ```powershell
   cd game_wasm
   wasm-pack build --target web --out-dir ../public/pkg
   ```
3. **Menjalankan Backend Axum + SQLite (`server`):**
   ```powershell
   cd server
   cargo test
   cargo run
   ```

Lihat jadwal lengkap tenggat individu tiap peran dan 5 titik integrasi branch Git di `docs/superpowers/plans/2026-12-15-god-of-war-alin-realtime.md`.
