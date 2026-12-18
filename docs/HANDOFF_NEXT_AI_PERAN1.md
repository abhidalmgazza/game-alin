# Panduan Handoff AI Berikutnya: God of War - Realms of Vector (Peran 1 / Branch `abhidal`)

Dokumen ini disiapkan pada **18 Desember 2026** agar agen AI berikutnya dapat langsung melanjutkan pekerjaan **tanpa mengulang pertanyaan konsep dari awal**.

---

## 1. Identitas Proyek & Lokasi Folder
- **Judul Game:** *God of War: Realms of Vector* (2D Top-Down Real-Time Action RPG bergaya **Sephiria** + Skill DOTA + Mekanik Lingkungan God of War + 6 Topik Aljabar Linear POLBAN `25TI2103`).
- **Folder Proyek Aktif ( tempat menulis kode ):** `d:\dal\TINGKAT 2\ALIN\PR\god-of-war-tubes`
- **Folder Referensi Starter 1-5 ( read-only referensi ):** `d:\dal\TINGKAT 2\ALIN\PR\tubes`
- **Tenggat Keras Selesai Game:** **4 Januari 2027** (5-9 Januari 2027 dikhususkan untuk penulisan laporan akademik).
- **Dokumen Wajib Dibaca AI Berikutnya Sebelum Menulis Kode:**
  1. `docs/HANDOFF_NEXT_AI_PERAN1.md` (file ini)
  2. `LOG_PERCAKAPAN_KONSEP.md` (khususnya Poin #13, #14, #15, dan #16)
  3. `docs/PRD_GOD_OF_WAR_REALTIME_DOTA_ALIN.md`
  4. `docs/superpowers/plans/2026-12-15-god-of-war-alin-realtime.md`
  5. Gambar target kualitas visual (bila AI mendukung pembacaan gambar): `docs/references/target_4_stages_visual.jpg` dan `docs/references/target_combat_vfx_visual.jpg`

---

## 2. Aturan Keras Tim & Batasan Peran (WAJIB DIPATUHI)
1. **DILARANG Menjalankan Git Write:** Pengguna melakukan **semua** `git commit`, `git push`, `git pull`, `git merge`, dan pembuatan branch secara mandiri. AI hanya boleh menjalankan `git status` atau `git diff` (read-only) dan memberikan panduan perintah commit.
2. **Jangan Sertakan `dokumen_perencanaan.zip`:** Di root repo ada file lokal `dokumen_perencanaan.zip` milik pengguna; jangan pernah sarankan `git add .`, selalu sebutkan path spesifik saat memberi panduan `git add`.
3. **Isolasi Peran 1 (`abhidal`) vs Peran 2 (`zidane`):**
   - Pengguna adalah **Peran 1** di branch **`abhidal`**. Rekan timnya adalah **Peran 2** di branch **`zidane`**.
   - **File milik Peran 1 (`abhidal` - BOLEH diubah):**
     - `game_wasm/src/linalg.rs`, `game_wasm/src/basis.rs`
     - `game_wasm/src/arena.rs`, `game_wasm/src/arena_sim.rs`, `game_wasm/src/arena_tests.rs`
     - `game_wasm/src/contract.rs` dan `game_wasm/src/lib.rs` (hanya boleh menambah field/method secara **backward-compatible** dengan `#[serde(default)]` agar kode Peran 2 tidak pernah rusak!)
     - `public/sprites/*`, `public/renderer.js`, `public/webgl-fx.js`, `public/dev-arena.html`
   - **File milik Peran 2 (`zidane` - JANGAN disentuh/ditimpa):**
     - `public/index.html`, `public/ui-sessions.js`, `public/story.js`
     - `game_wasm/src/markov.rs`, `matrix_small.rs`, `linear_eigen.rs`, `effects.rs`
     - `server/src/main.rs`, `migrations/01_full_schema.sql`
4. **Disiplin Log & Gaya Bahasa:**
   - Bahasa Indonesia ringkas dan jelas.
   - **Selalu catat setiap keputusan/penyelesaian penting ke `LOG_PERCAKAPAN_KONSEP.md`.**

---

## 3. Status Kode Saat Ini di `god-of-war-tubes`
- **Sudah di-commit sebelumnya:**
  - `main` (`43fbec2`): Kerangka awal `Integrasi 0` (`.gitignore`, `README.md`, `contract.rs`, stub `server`, `docs/`).
  - `abhidal` (`3df938a`): **Task 1** (`linalg.rs` & `basis.rs` lulus TDD).
- **Sudah selesai di Working Tree branch `abhidal` (18/18 Rust unit tests LULUS + `wasm-pack` terkompilasi ke `public/pkg/`):**
  - **Task 4 (`arena.rs`, `arena_sim.rs`, `arena_tests.rs`, `contract.rs`, `lib.rs`):** Dunia kontinu `240 x 44` ubin (`60 x 44` per stage), 4 Stage Bosses (*Mattugr Helson*, *Frost Ancient*, *Svartaljofurr*, *Valkyrie Queen Sigrun*), mekanik *Gear Pinning* (`Q`), *Hel-Bramble* (`W`), *Peti Nornir* (3 lonceng -> `+25 Max HP`), kalibrasi Tanduk Gjallarhorn (memanggil Jormungandr & upgrade *Eitr Imbued*), kalibrasi Altar Bifrost, dan `warp_to_stage(0..=3)`.
  - **Task 6 Versi 1 (`public/sprites/*.png` [26 sprite transparan], `public/renderer.js`, `public/dev-arena.html`):** Sudah berjalan penuh di browser (`python -m http.server 8090 --directory "d:\dal\TINGKAT 2\ALIN\PR\god-of-war-tubes\public"` -> `http://localhost:8090/dev-arena.html`), **TETAPI pengguna meminta perombakan visual & rasa bertarung bergaya game *Sephiria* (Team Horay) sebelum Task 6 dianggap final**.

---

## 4. TUGAS LANGSUNG AI BERIKUTNYA: Perombakan Task 4 & Task 6 Bergaya *Sephiria* (Opsi 1 + Dunia Hidup)

Pengguna telah menyetujui rancangan **Opsi 1 + Dunia Padat Hidup** (lihat `LOG_PERCAKAPAN_KONSEP.md` Poin #16). Eksekusi langsung 3 pilar berikut:

### Pilar A: Pahat Ruangan Bertahap & Padatkan Dunia (`arena.rs` & `arena_sim.rs`)
Saat ini tiap stage `60x44` masih terlalu lapang seperti kotak kosong dengan hanya 12 musuh dan 24 prop di seluruh game.
1. **Pahat Arsitektur Ruangan di `build_map()` (`arena.rs`):**
   - Bentuk tiap stage `60x44` menjadi **3-4 ruangan, lorong tebing, jembatan, ceruk rahasia, dan pelataran Boss** memakai dinding (`Tile::Wall`), air danau (`Tile::Lake`), atau jurang kosmik (`Tile::Chasm`) di sisi utara/selatan jalur sehingga kamera selalu membingkai arsitektur dungeon 2.5D yang padat seperti *Sephiria*.
   - **PENTING - Jaga Koordinat Uji `arena_tests.rs` Tetap Valid:**
     Pastikan koordinat yang diuji di `arena_tests.rs` tetap terbuka/sesuai tipe ubinnya:
     - `SPAWN` `(4.0*16, 22.0*16)` beserta area timur `+50px` tetap lantai `Snow` terbuka;
     - `(22, 15)` tetap `Tile::Ice`, `(5, 22)` tetap `Tile::Snow`;
     - `(23, 33)` terbuka, `(25, 33)` `Tile::Pond`, jalur lemparan ke `(31, 33)` bebas dinding;
     - `(59, 10..=13)` terbuka di kiri dinding `c=60`; `(56.5, 20)` & `(58, 20)` terbuka di arena Troll dekat dinding `c=60`;
     - Gerbang `BossGate` di `c=60, 120, 180` (`r=19..=24`), `GearGate` di `c=75` (`r=19..=24`), `(71, 21) -> (74, 17)` bebas halangan lempar kapak, `Causeway` di `(90, 21)`, `Bridge` di `(168, 21)`, dan semua titik `checkpoint_for_stage(0..=3)` bebas tabrakan.
2. **Padatkan Isi Dunia (`arena_sim.rs`):**
   - Naikkan populasi musuh menjadi **32-36 musuh** tersebar per ruangan (regu Draugr dengan *wind-up telegraph* sebelum menerjang, Frost/Bifrost Wisp dengan garis bidik, pengawal Einherjar).
   - Naikkan objek dunia menjadi **75+ prop interaktif**:
     - Peti kayu & guci/barel yang bisa dihancurkan dan memunculkan pickup **Yggdrasil Healthstone (`+15 HP`)** atau **Spartan Ember (`+15 Rage`)** saat didekati;
     - **Kristal Es / Kristal Bara Peledak** yang meledak membekukan atau membakar musuh dalam radius AoE saat terkena tebasan/kapak `Q`/api `W`;
     - Pohon pinus es, obor biru Helheim, tungku api Valhalla, patung Einherjar, pilar batu, dan rak senjata.

### Pilar B: Rasa Bertarung *Sephiria* (`arena_sim.rs` & `contract.rs`)
Tambahkan semua field baru di `contract.rs` dengan `#[serde(default)]`:
1. **`Klik Kiri` (Tahan atau Klik) - 3-Hit Combo Crescent Slash:**
   - Ayunan senjata bergantian kiri-kanan (`swing_dir: +1 / -1`, `combo_step: 1..=3`), *finisher* tebasan ke-3 sedikit lebih lebar & kuat, disertai **micro-lunge** maju singkat ke arah kursor, emit `SlashFx` ke `RenderSnapshot` untuk digambar sebagai busur tebasan sabit bercahaya, serta `hit_flash` (`0.08s`) pada musuh/Boss yang terkena pukulan.
2. **`Shift` - Dodge-Dash dengan I-Frames:**
   - Selama `dash_timer > 0.0`, Kratos kebal terhadap kontak musuh & proyektil (*Invulnerability Frames*).
3. **`Space` - Perfect Guard / Parry (*Guardian Shield*):**
   - Slot aksi baru `"PARRY"` di `RealmEngine::cast_skill`: membuka perisai emas selama `0.25s` menghadap kursor (cek `in_cone` *dot product*!).
   - Bila proyektil musuh atau serangan jarak dekat mengenai kerucut depan Kratos saat jendela *Parry* aktif: tampilkan `"PERFECT PARRY!"`, `hitstop_ms = 55`, pantulkan proyektil `1.6x` lebih cepat ke arah kursor (`reflected = true`), dan berikan `stun = 1.6s` + *knockback* pada penyerang jarak dekat!
4. **Gerak Lebih Responsif:**
   - Tingkatkan kelincahan gerak darat (`WALK_SPEED ~ 128-134`, akselerasi darat responsif) sambil memastikan fisika licin di `Tile::Ice` tetap meluncur (`ice.player_vel.norm() > 25.0` dan `snow.player_vel.norm() < 10.0` pada `arena_tests.rs`).

### Pilar C: Visual 2.5D Pixel-Art HD `960x540` (`public/renderer.js`, `public/sprites/`, `public/dev-arena.html`)
1. **Naikkan Resolusi Internal Kanvas ke `960 x 540` (`SCALE = 2`, `32x32` px layar per ubin):**
   - Seluruh koordinat dunia Rust (`240x44` x `16px`) dikalikan `2` saat merender (dan dibagi `2` di `screenToWorld`), sehingga detail sprite PNG `64x64`-`112x112` tampil 4x lebih tajam tanpa pecah!
2. **Hapus Kotak-Kotak `fillRect` Polos -> Buat Tekstur Tileset Bioma & Dinding Autotile 2.5D:**
   - Buat/render tekstur pixel-art organik yang di-*cache* pada offscreen tile atlas (atau `.png` tileset di `public/sprites/`):
     - **Lantai tanpa garis grid kotak-kotak:** lempeng batu pahatan acak multi-ukuran, retakan lumut, salju organik, es retak berlapis, papan kayu dermaga berurat dengan buih ombak air bergerak, dan relief besar pohon Yggdrasil di Valhalla.
     - **Dinding & Tebing Autotile 2.5D Sejati:** bedakan ubin atap/dalam dinding (gelap menyatu dengan bingkai tepi batu/salju hanya di batas lantai) vs **muka depan dinding vertikal** (ketika ubin di bawahnya `r+1` bukan dinding, gambar tekstur muka bata kuil/tebing batu setinggi ubin + bayangan jatuh *ambient occlusion* ke lantai di bawahnya). Tidak boleh ada lagi garis kuning berulang di setiap baris dinding!
   - Tambahkan dekorasi lantai deterministik berbasis hash di pinggir dinding (tumpukan salju sudut, kerikil, lumut, retakan, halo cahaya hangat berlapis di tiap obor/tungku).
3. **VFX Pertarungan, Kamera *Look-Ahead* & Telegraph Lantai *Sephiria*:**
   - **Kamera *Look-Ahead*:** geser target kamera ~12% ke arah posisi kursor (`aimWorld`) agar medan pandang ke arah bidikan lebih luas seperti *Sephiria*.
   - **Telegraph di Lapisan Lantai (di bawah karakter):** gambar area serangan musuh/Boss di atas lantai namun **di bawah** karakter, menggunakan garis tepi tajam menyala + warna isi tipis + sapuan progres waktu isi serangan.
   - **Busur Tebasan Sabit (*Crescent Slash Smear*), Siluet Putih *Hit-Flash* (`globalCompositeOperation = 'source-atop'`), Ayunan Orbit Senjata 360°, Lingkaran Sihir Rune Nordik Berputar untuk `E`, dan Busur Kobaran Api Berlapis untuk `W`.**
   - Di `dev-arena.html`, dukung **tahan Klik Kiri** untuk kombo beruntun, **`Space`** untuk *Guardian Shield Parry*, **`Klik Kanan` / `C` / `2`** untuk *Chaos Flame Cone* (`W`), **`Q`** Kapak, **`E`** Prisma, **`R`** Eigen-Breaker, **`Shift`** Dash.

---

## 5. Cara Build & Verifikasi di Lingkungan Windows Ini
- **Jalankan Unit Test Rust & Cek Target WASM:**
  ```powershell
  cd "d:\dal\TINGKAT 2\ALIN\PR\god-of-war-tubes\game_wasm"
  cargo test
  cargo check --target wasm32-unknown-unknown
  ```
  *(Catatan: bila terminal belum memuat MSVC `link.exe`, panggil `"C:\Program Files\Microsoft Visual Studio\2022\Community\VC\Auxiliary\Build\vcvars64.bat"` terlebih dahulu sebelum `cargo test`).*
- **Build Paket WebAssembly ke `public/pkg`:**
  ```powershell
  wasm-pack build "d:\dal\TINGKAT 2\ALIN\PR\god-of-war-tubes\game_wasm" --target web --out-dir "d:\dal\TINGKAT 2\ALIN\PR\god-of-war-tubes\public\pkg"
  ```
- **Uji di Browser:**
  ```powershell
  python -m http.server 8090 --directory "d:\dal\TINGKAT 2\ALIN\PR\god-of-war-tubes\public"
  ```
  Buka `http://localhost:8090/dev-arena.html`.

---

## 6. Sisa Tugas Peran 1 Setelah Perombakan Ini Selesai
1. Berikan panduan commit mandiri kepada pengguna untuk branch `abhidal` (Task 4 + Task 6 *Sephiria Overhaul*).
2. Lanjut ke **Task 7 (`public/webgl-fx.js`)**: ~80 baris Hybrid WebGL2 Post-FX Shader (threshold bloom api/es/Bifrost, radial point-light, distorsi `mat2` di dalam kubah `E`, dan gelombang kejut radial `R`) lengkap dengan fallback aman `setEnabled(false)` bila WebGL2 dimatikan/tidak tersedia.
3. Setelah Peran 2 (`zidane`) menyelesaikan Task 2, 3, 5, dan 8, bantu proses **Integrasi `main` & Task 9 Smoke Test** sebelum tenggat **4 Januari 2027**.
