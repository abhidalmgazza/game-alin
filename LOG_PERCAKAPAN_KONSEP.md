# Log Percakapan & Rancangan Konsep Tugas Besar Aljabar Linear

- **Tanggal:** 12 Desember 2026
- **Mata Kuliah:** Aljabar Linear Praktikum (`25TI2103`)
- **Tema Game:** *God of War* (Norse Mythology, 2D Sprite bergaya GBA `240x160`)
- **Stack Dasar Starter:** Rust + WebAssembly (WASM), HTML5 Canvas, Axum (Rust Backend), SQLite (Argon2id Auth)

---

## 1. Ringkasan Temuan dari Kode Starter (Workspace)

Di dalam folder proyek terdapat tiga starter yang harus digabungkan menjadi satu game utuh:

1. **Starter 1 (`25ti2103-alin-main/`) - Bab 3: Ruang Vektor Euclidean**
   - File inti: `game_wasm/src/linalg.rs` dan `game_wasm/src/lib.rs`.
   - Materi & fitur: `dot`, `norm`, `normalize`, `project_onto`, `slide_along_wall`, `trainer_can_see`. Mencakup lantai es (momentum & interpolasi kecepatan), zona angin/arus (vektor dorong konstan), seluncur sejajar dinding (proyeksi ortogonal), serta NPC patroli dengan kerucut pandang (FOV).
   - Rendering: Menggambar piksel langsung di *framebuffer* RGBA `240x160` di sisi Rust/WASM.

2. **Starter 2 (`starter2/`) - Bab 4: Basis & Koordinat di $\mathbb{R}^2$**
   - File inti: `game_wasm/src/basis.rs`, `game_wasm/src/vector_items.rs`, `game_wasm/src/tower.rs`.
   - Materi & fitur: `determinant`, `spans_plane`, `coordinates_in_basis`. Pemain memungut item vektor di map lalu memilih dua vektor bebas linear ($\det \neq 0$) dan menghitung skalar $(c_1, c_2)$ agar kombinasi linear $c_1\mathbf{a} + c_2\mathbf{b} = \mathbf{t}$ membuka jembatan.
   - Rendering & Sprite: Menggunakan kamera *scrolling* di *framebuffer* Rust/WASM dengan aset sprite mentah `.rgba` (`16x16` piksel untuk karakter/monster) melalui `include_bytes!`, ditambah pratinjau vektor di `public/vector-preview.js`.

3. **Starter 3 (`starter3/`) - Bab 5: Rantai Markov (Sistem Dinamik)**
   - File inti: `game_wasm/src/markov.rs`, `game_wasm/src/lib.rs`, `public/courtyard.js`, `migrations/03_weather_and_battle.sql`.
   - Materi & fitur: `advance`, `stationary`, `sample`. Mencakup sistem cuaca 3-state berbasis matriks stokastik $3 \times 3$ dan duel *turn-based* dengan matriks transisi aksi musuh $2 \times 2$ (*Attack* vs *Guard*), fitur tebak peluang giliran berikutnya, serta mekanik menangkap (*Capture*) Slime liar ke dalam *party*.
   - Catatan Arsitektur Penting: Berbeda dari Starter 1 dan 2, Starter 3 merender map overworld (`48x32` tile) dan sprite `.png` di sisi JavaScript Canvas (`public/courtyard.js`), sedangkan Rust/WASM khusus menjalankan mesin Markov cuaca dan duel. Penyeragaman arsitektur ini akan diputuskan pada tahap teknis berikutnya.

---

## 2. Riwayat Keputusan Konsep

1. **Pemilihan Gaya Gameplay & Pertempuran -> Dipilih: Opsi A (Eksplorasi Real-Time + Duel Turn-Based Taktis)**
   - *Opsi A (Dipilih):* Eksplorasi dan teka-teki vektor berjalan *real-time* di map, sedangkan pertarungan melawan musuh/Boss masuk ke layar duel *turn-based* berbasis prediksi Rantai Markov. Dipilih karena materi Bab 5 (matriks Markov) tampak jelas untuk penilaian dosen dan kebutuhan animasi sprite jauh lebih terkendali.
   - *Opsi B (Ditolak):* *Full real-time hack-and-slash* langsung di map.
2. **Adaptasi Mekanik Party/Capture Starter 3 -> Dipilih: Mekanik "Segel Runic" (Runic Seal / Summon)**
   - Menggantikan konsep "Tangkap Slime" di Starter 3 menjadi **Segel Runic** agar selaras dengan tema *God of War* tanpa membuang logika kode & tabel SQLite dari Starter 3.
   - Roster senjata awal (*Leviathan Axe*, *Blades of Chaos*), 3 Segel Runic (*Wrath of Draugr*, *Mist of Niflheim*, *Frost Giant's Endurance*), serta Boss Utama (*Valkyrie Queen*) **telah disetujui**.
3. **Pemilihan Arsitektur Teknis Penyatuan Engine -> Dipilih: Pendekatan 1 (Simulasi Matematika Penuh di Rust/WASM + Rendering Sprite `.png` di JS Canvas)**
   - Dipilih karena mempermudah pengelolaan aset sprite `.png` tanpa konversi biner `.rgba`, menjaga 100% uji unit Aljabar Linear (`cargo test`) tetap di Rust, dan meminimalkan konflik Git bagi tim 2 orang.
   - Dokumen spesifikasi desain lengkap telah ditulis di `docs/superpowers/specs/2026-12-12-god-of-war-alin-design.md`.

---

## 3. Rancangan Konsep Utuh (Draft Opsi A)

### A. Struktur Dunia & Mekanik Map (3 Zona Terhubung)
1. **Zona 1 - Lembah Es Helheim (Fokus Bab 3):**
   - Navigasi lantai es (momentum), hembusan angin badai (vektor gaya konstan), dan tebing batu (*wall-sliding* via proyeksi ortogonal).
   - **Draugr Pengintai** berpatroli bolak-balik di antara dua titik dengan kerucut FOV (*dot product*). Bila Kratos terdeteksi (`!`), terpicu *Ambush Duel*.
2. **Zona 2 - Jurang Bifrost (Fokus Bab 4):**
   - Kratos mengumpulkan **Batu Rune Vektor** yang tersebar di Zona 1 dan Zona 2.
   - Di Altar Bifrost, pemain memilih 2 Rune yang merentang $\mathbb{R}^2$ ($\det \neq 0$) dan memasukkan koefisien $(c_1, c_2)$ untuk menembakkan sinar Bifrost ke kristal seberang dan membuka jembatan.
3. **Zona 3 - Pelataran Valhalla (Fokus Bab 5 & Klimaks):**
   - Area pertarungan melawan musuh liar (untuk memperkaya koleksi **Segel Runic**) dan duel puncak melawan Boss utama.

### B. Integrasi Cuaca Fimbulwinter (Bab 5 Lintas Mode)
- Cuaca berganti antar 3 state (*Cerah Midgard*, *Kabut Niflheim*, *Badai Fimbulwinter*) menggunakan matriks transisi Markov $3 \times 3$.
- Dampak ke gameplay: *Kabut* memperpendek jarak pandang FOV patroli Draugr di map, sedangkan *Badai* memberi bonus efek serangan es di dalam duel.

### C. Mekanik Duel Turn-Based: "Foresight Mimir" & Segel Runic (Bab 5)
- **Bisikan Mimir (Prediksi Markov):** Sebelum giliran musuh, Mimir memperlihatkan matriks transisi $P$ dan vektor peluang state musuh saat ini ($x_k$). Pemain menghitung peluang aksi *Serangan Berat* musuh pada giliran berikutnya ($x_{k+1} = P x_k$). Prediksi yang akurat memicu **Perfect Parry / Critical Strike** dan poin taktis.
- **Aksi Kratos di Duel:**
  1. `Serang` (menggunakan senjata / *Runic Stance* aktif)
  2. `Perisai (Guard/Parry)` (meredam *damage* masuk)
  3. `Segel Runic` (tersedia pada musuh non-Boss saat HP musuh $\le 50\%$, tersimpan permanen ke SQLite).

### D. Daftar Kebutuhan Aset Sprite
- **Overworld (`16x16` piksel):** Sprite Kratos (4 arah), Draugr patroli, musuh liar, Boss overworld, Batu Rune Vektor, Altar Bifrost, serta tileset (salju, es, angin, tebing batu, jembatan cahaya Bifrost).
- **Layar Duel (`32x32` atau `48x48` piksel):** Sprite tempur Kratos, 2-3 tipe musuh/Boss, ikon *Segel Runic*/senjata, dan indikator cuaca.

### E. Usulan Roster Senjata & Segel Runic (Adaptasi `SLIMES` & `ENCOUNTERS` Starter 3)
Mengadaptasi struktur 5 anggota *party* dan 4 *encounter* di `starter3/game_wasm/src/lib.rs`:
- **2 Kekuatan Awal Kratos (Starter IDs `0` & `4`):**
  1. `Leviathan Axe` (HP `36`, Attack `10` - seimbang, mendapat bonus saat cuaca *Badai Fimbulwinter*).
  2. `Blades of Chaos` (HP `42`, Attack `8` - tahan banting, efektif di cuaca *Cerah Midgard*).
- **3 Musuh Liar yang Bisa Disegel menjadi *Segel Runic* (IDs `1..=3`, saat HP $\le 50\%$):**
  1. `Draugr Prajurit` -> membuka *Runic Seal: Wrath of Draugr* (HP `28`, Attack `12`, matriks awal agresif `[0.75, 0.25]`).
  2. `Nightmare / Wisp Niflheim` -> membuka *Runic Seal: Mist of Niflheim* (HP `40`, Attack `8`, matriks awal seimbang `[0.50, 0.50]`).
  3. `Frost Troll / Revenant` -> membuka *Runic Seal: Frost Giant's Endurance* (HP `32`, Attack `11`, matriks awal defensif `[0.25, 0.75]`).
- **Boss Utama (Encounter `0`, tidak bisa disegel, wajib dikalahkan):**
  - `Thor / Valkyrie Queen` di Pelataran Valhalla (HP tinggi, mulai dengan *stance* menyerbu `[1.0, 0.0]`, menguji prediksi *Foresight Mimir*).
  - *(Tambahan dari Bab 3)*: `Draugr Pengintai` di Lembah Es Helheim yang berpatroli dengan FOV; jika memergoki Kratos (`spotted_count` bertambah), memicu *Ambush Duel*.

### F. Usulan Pembagian Peran Tim (2 Orang)
- **Peran 1 - World, Vector & Puzzle Lead:**
  - Menggarap map 3 zona, gerak & fisika es/angin/dinding + patroli FOV Draugr (Bab 3), sistem pungut Batu Rune & puzzle Altar Bifrost (Bab 4), serta tileset & sprite overworld `16x16`.
- **Peran 2 - Combat, Markov & Backend/UI Lead:**
  - Menggarap mesin duel *turn-based*, Rantai Markov musuh & cuaca (Bab 5), sistem **Segel Runic**, antarmuka HUD/Battle/Login, skema migrasi SQLite & endpoint Axum terpadu, serta sprite layar duel.

---

## 4. Temuan Skema SQLite Gabungan & Opsi Arsitektur Engine

### A. Pemetaan Tabel SQLite dari Ketiga Starter (Siap Disatukan)
Hasil pemeriksaan `migrations/` dan `server/src/main.rs` di ketiga starter menunjukkan seluruh progres dapat disatukan bersih ke satu `game.db`:
1. `users`: `id`, `username`, `password_hash` (Argon2id).
2. `player_saves`: `user_id`, `pos_x`, `pos_y`, `map_id` (zona aktif), `spotted_count` (Bab 3), `bridge_open` (Bab 4), `current_weather` (`0..=2`, Bab 5), `active_seal` (senjata/Segel Runic aktif), `updated_at`.
3. `player_vectors` (dari Starter 2): menyimpan Batu Rune Vektor (`item_id`, `label`, `x`, `y`) yang sudah dipungut pemain.
4. `player_runic_seals` (adaptasi `player_catches` Starter 3): menyimpan ID musuh (`1..=3`) yang sudah berhasil disegel Kratos.
5. `battle_logs` (dari Starter 3): menyimpan riwayat tiap giliran duel (`battle_id`, `turn_no`, `encounter`, `action`, `enemy_action`, `player_hp`, `enemy_hp`, `outcome`) dengan constraint `UNIQUE (user_id, battle_id, turn_no)` anti-duplikat.

### B. Dua Opsi Arsitektur Teknis Penyatuan Engine (Menunggu Keputusan)
- **Pendekatan 1: Simulasi Matematika Penuh di Rust/WASM + Rendering Sprite `.png` di JS Canvas (Direkomendasikan)**
  - Seluruh rumus & simulasi (`linalg.rs`, `basis.rs`, `markov.rs`, fisika es/angin/dinding, FOV patroli, state jembatan, duel) berjalan di Rust/WASM (`cargo test` 100% teruji di Rust).
  - Penggambaran map `240x160`, kerucut FOV, dan sprite menggunakan HTML5 Canvas 2D + file `.png` langsung (seperti Starter 3), ditambah panel HTML untuk Altar Bifrost & Duel.
  - *Plus:* Ganti/tambah sprite God of War cukup menaruh `.png` di `public/sprites/` tanpa konversi biner `.rgba` dan tanpa kompilasi ulang WASM; pembagian kerja 2 orang sangat minim konflik file.
  - *Minus:* Perlu fungsi jembatan *snapshot* ringan dari Rust ke JS setiap *frame* untuk posisi Kratos, NPC patroli, dan arah FOV.
- **Pendekatan 2: Framebuffer Piksel Rust `.rgba` untuk Overworld + HTML Overlay untuk Altar & Duel (Gaya Starter 2 + Starter 3)**
  - Overworld `240x160` digambar piksel-demi-piksel di `Vec<u8>` Rust dengan `include_bytes!("*.rgba")` seperti Starter 1 dan 2, lalu layar duel & Altar Bifrost muncul sebagai panel HTML di atas/menggantikan canvas seperti Starter 3.
  - *Plus:* Kode gambar lantai es, FOV piksel, dan animasi jembatan dari Starter 1 dan 2 hampir langsung terpakai ulang.
  - *Minus:* Setiap aset sprite baru wajib dikonversi ke file raw `.rgba` dengan ukuran byte eksak (`W * H * 4`) dan wajib `wasm-pack build` setiap kali merevisi gambar; kedua anggota tim akan lebih sering menyentuh `game_wasm/src/lib.rs` yang sama.

---

## 5. Pembaruan Besar Konsep (15 Desember 2026) - Pivot ke Real-Time Action ala DOTA + Starter 1-5

Setelah folder `starter4` (Matriks OBE, Invers, SPL, Rank/Nulitas, Cross Product) dan `starter5` (Subruang, Gram-Schmidt, Transformasi Linear $A\mathbf{v}$, Nilai & Vektor Eigen) ditambahkan ke workspace, konsep diperbarui sesuai arahan terbaru:

1. **Perubahan Gaya Pertarungan -> Real-Time Action dengan Efek Skill ala DOTA:**
   - Menggantikan duel *turn-based* murni dengan pertarungan *real-time* 60 FPS di arena (gerak `WASD` + bidik kursor mouse + 4 skill aktif `Q / W / E / R` ber-*cooldown*, indikator AoE/kerucut, dan *status effects* **Frost Slow**, **Chaos Burn DoT**, **Matrix Reflect**, serta **Eigen Break / Stun**).
2. **Tetap Mempertahankan Sesi Interaktif Khas Starter 1-5:**
   - Di momen progresi kunci, pemain membuka **Sesi Kalibrasi Rune** (Altar Basis Bifrost dari Starter 2, Brankas Upgrade Matriks/SPL $2\times 2$ dari Starter 4, serta Sesi *Eigen-Breaker* `R` dari Starter 5 saat menghancurkan perisai kebal *Eigen Aegis* milik Boss di `50%` HP).
3. **Pemilihan 6 Topik Aljabar Linear (Melampaui Syarat Minimal 4 Topik Tanpa Overengineering):**
   - (1) Vektor, Norma & Proyeksi Ortogonal (Starter 1), (2) Dot Product untuk Hitbox Kerucut `W` & FOV (Starter 1), (3) Basis & Kombinasi Linear $\mathbb{R}^2$ (Starter 2), (4) Rantai Markov AI Stance Boss & Aura Cuaca (Starter 3), (5) Determinan/Invers & SPL $2\times 2$ (Starter 4), serta (6) Transformasi Linear Proyektil $A\mathbf{v}$ & Nilai/Vektor Eigen Perisai Boss (Starter 5).
   - *Anti-Overengineering:* Kuis input 12-kolom Gram-Schmidt $\mathbb{R}^3$, subruang abstrak, dan invers manual $3\times 3$ dipangkas agar tidak menghambat ritme *action*; juga tidak memakai engine eksternal berat atau fitur *shop/creep lane* MOBA.
4. **Wajib Rust:**
   - Simulasi *real-time* + seluruh 6 modul matematika berjalan di **Rust/WASM (`game_wasm`)**, sedangkan autentikasi Argon2id, verifikasi server, dan database SQLite berjalan di **Rust Native (`server` Axum)**.
5. **Target Kualitas Baru -> Standar Portofolio ("Living Indie Action Game", Bukan Sekadar Game Tugas):**
   - Menghilangkan kesan "kuis LKS di tengah pertarungan" dengan mengubah interaksi matematika menjadi **mekanik visual *real-time* di arena**:
     - *Eigen-Breaker (`R`)* dilakukan dengan membidik sudut kursor hingga sinar $\mathbf{v}$ dan sinar terdistorsi $A\mathbf{v}$ berhimpit sejajar (*live eigenvector lock-on*), bukan mengetik di form pop-up (dengan opsi panel detail tetap bisa dilihat untuk pembuktian dosen).
     - *Altar Bifrost* menggunakan penyelarasan tuas sinar kombinasi linear $c_1\mathbf{a} + c_2\mathbf{b}$ secara *live*.
     - *Kombo Antar-Skill DOTA:* *Wall-Slam Stun* berbasis besar proyeksi ortogonal ke normal dinding ($\text{proj}_{\mathbf{n}}\mathbf{v}$) ala *Mars Spear*, serta kombo lempar kapak `Q` menembus kubah matriks `E` (*Prism Slingshot*).
   - **Lapisan "Living Game & Portfolio Showcase" Hemat Kode (Tanpa Overengineering):**
     1. *Detached Weapon & Matrix Procedural Animation:* Kapak Leviathan berputar mengikuti sudut mouse dan benar-benar lepas dari tangan saat `Q` terbang (serangan jarak dekat Kratos otomatis menjadi tinju perisai sampai kapak tertangkap kembali), ditambah efek *shear matrix* & bayangan *afterimage* saat *Dash*.
     2. *Mimir's Vector Sight (`Tab` Toggle):* Layar utama bersih & sinematik seperti game indie komersial, namun saat tombol `Tab` ditekan muncul lapisan hologram vektor, kerucut *dot-product*, kisi matriks $A\mathbf{v}$, sumbu eigen, dan peluang Markov secara *real-time* (sangat kuat untuk demo dosen maupun *tech showcase* ke *recruiter*).
     3. *Reaksi Lingkungan Dinamis:* Kapak es `Q` membekukan permukaan sesaat, api `W` meninggalkan bara, dan pilar retak saat terkena *Wall-Slam*.
     4. *Game Juice:* *Hit-stop* (`50ms`), *micro screen-shake*, *bullet-time slow-mo* (`0.3s`) saat perisai Eigen Boss pecah, indikator *telegraph* serangan Boss, dan SFX sintetis Web Audio API.
     5. *One-Click Guest Play + Hall of Valhalla Leaderboard:* Tombol main instan tanpa daftar akun untuk pengunjung portofolio (di samping Login Argon2id resmi untuk penilaian SQLite) serta papan rekor waktu/skor di SQLite.
6. **Keputusan Pipeline Grafis -> Dipilih: Opsi C (Hybrid Canvas 2D + WebGL2 Post-Processing Shader Pass):**
   - Map, sprite `.png`, teks *damage*, dan hologram `Tab` (*Mimir's Vector Sight*) tetap digambar cepat dan aman di Canvas 2D (`renderer.js`), kemudian diproses oleh 1 lapisan tipis WebGL2 GLSL (`webgl-fx.js`, ~80 baris) untuk efek *GPU bloom*, pencahayaan dinamis api `W` / es `Q`, distorsi ruang matriks `mat2` pada kubah `E`, serta *shockwave* saat perisai *Eigen Aegis* Boss pecah.
   - Dilengkapi tombol `Shader FX: ON/OFF` agar aman berjalan di laptop tanpa akselerasi GPU.
7. **Dokumen PRD Final & Tenggat Waktu Resmi (DISETUJUI):**
   - PRD Final telah disetujui di `docs/PRD_GOD_OF_WAR_REALTIME_DOTA_ALIN.md`.
   - **Tenggat Maksimal Penyelesaian Game (100% Tuntas): 4 Januari 2027** (`15 Des 2026 - 4 Jan 2027`, mencakup seluruh kode, aset sprite, shader WebGL2, pengujian restart `game.db`, dan paket rilis `.zip`).
   - **5 - 9 Januari 2027:** 100% bebas koding, dikhususkan penuh bagi tim untuk menyusun laporan akhir sebelum batas pengumpulan kampus 9 Januari.
8. **Rencana Implementasi Teknis & Visualisasi Konsep Akhir (SELESAI):**
   - Rencana implementasi 4 Sprint (tuntas maksimal **4 Januari 2027**) tersimpan di `docs/superpowers/plans/2026-12-15-god-of-war-alin-realtime.md`.
   - Gambar *concept art* hasil akhir game telah dibuat dan disimpan di dalam repo untuk acuan tim & laporan:
     - `docs/concept-art/01_valhalla_boss_arena.jpg` (Pertarungan *real-time* arena Valhalla dengan efek *bloom* WebGL2, kapak lepas-tangan `Q` menembus kubah matriks `E`, kerucut api `W`, *Eigen Aegis* Valkyrie, dan HUD DOTA).
     - `docs/concept-art/02_helheim_bifrost_vector_sight.jpg` (Lembah Es Helheim & Altar Jembatan Bifrost `c1*a + c2*b` saat mode hologram `Tab: Mimir's Vector Sight` aktif).
   - **Penegasan 4 Stage Dunia, Pertemuan Jörmungandr & Dekorasi Hidup (Terkunci di PRD Bagian 4 & Plan Task 4/6):**
     - *Stage 1 (Lembah Es Helheim):* Pinus beku, gugusan kristal es bercahaya, retakan es, obor api biru berkelip, hembusan salju mengikuti arah angin, serta pilar es/peti yang hancur berkeping saat terhantam skill.
     - *Stage 2 (Danau Sembilan - Pertemuan Jörmungandr):* Mengadaptasi momen paling ikonik *God of War (2018)*! Sebelum dipanggil, siluet raksasa Jörmungandr melintas perlahan di bawah permukaan air gelap Danau Sembilan. Saat Kratos menyelaraskan **Tanduk Gjallarhorn** (kalibrasi matriks/SPL $2\times 2$ Starter 4) dan melempar kapaknya ke dermaga, layar bergetar disertai riak gelombang WebGL2 & gemuruh *sub-bass*, **kepala raksasa Jörmungandr** bangkit megah di tepi dermaga, **air danau surut** membuka jembatan batu kuno yang tadinya tenggelam, dan kapak Kratos mendapat berkah **"Eitr Imbued"** (*upgrade* permanen `weapon_upgraded`).
     - *Stage 3 (Jurang Bifrost):* Jurang kosmik berbintang dengan batu melayang, ukiran altar Rune, dan jembatan cahaya Bifrost berdenyut ($c_1\mathbf{a} + c_2\mathbf{b}$).
     - *Stage 4 (Pelataran Valhalla):* Ukiran lantai batu melingkar Yggdrasil, patung prajurit Einherjar, pilar arena yang bisa retak terkena *Wall-Slam* / *shockwave*, serta 6 tungku api (*braziers*) keliling arena yang memancarkan *point-light* WebGL2 dan berubah warna saat fase *Eigen Aegis* Boss aktif.
9. **Pembagian Peran & Tenggat Masing-Masing Peran (Tenggat Individu H-1 Sebelum Hari Integrasi):**
   - **Peran 1 (Real-Time Arena, Physics & Hybrid WebGL Lead - Topik 1, 2, 3):**
     - **16 Des:** Setup kerangka `god-of-war-tubes/` & kontrak `lib.rs` (`chore/init-scaffold`).
     - **19 Des:** Task 1 - `linalg.rs` & `basis.rs` lulus `cargo test` (`abhidal`).
     - **23 Des:** Task 4 - Simulasi 60 FPS `arena.rs` 4 Stage (termasuk surutnya air Danau Sembilan Jörmungandr), kapak `Q`, *Wall-Slam* `W`, kubah `E` (`abhidal`).
     - **26 Des:** Task 6 - Canvas 2D `renderer.js`, sprite `.png` (Kratos, kapak, Jörmungandr, musuh, Boss), dekorasi hidup 4 Stage, hologram `Tab` (`abhidal`).
     - **31 Des:** Task 7 - Shader WebGL2 `webgl-fx.js` (*bloom, light, ripple `mat2`, shockwave* + toggle `OFF`) (`abhidal`).
     - **3 Jan:** Task 9A - Uji lintas GPU, polesan akhir dekorasi 4 Stage, & rekam demo portofolio (`release/v1.0-tubes`).
   - **Peran 2 (DOTA Effects, Boss Markov/Eigen & Rust Backend Lead - Topik 4, 5, 6):**
     - **16 Des:** Review kontrak `lib.rs` bersama Peran 1 (`chore/init-scaffold`).
     - **18 Des:** Task 2 - `markov.rs`, `matrix_small.rs`, & `linear_eigen.rs` lulus `cargo test` (`zidane`).
     - **19 Des:** Task 3 - `effects.rs` (*cooldown*, *Frost Slow, Burn DoT, Stun*, cuaca, *Eitr Imbued*, AI Boss & *Eigen Aegis*) (`zidane`).
     - **26 Des:** Task 5 - Backend Axum + Argon2id + SQLite `game.db` + *Hall of Valhalla* (`zidane`).
     - **31 Des:** Task 8 - `index.html` & `ui-sessions.js` (HUD DOTA `Q/W/E/R`, *1-Click Guest Mode*, Tanduk Gjallarhorn Jörmungandr, tuas Bifrost, *lock-on* Eigen `R`, SFX Web Audio) (`zidane`).
     - **3 Jan:** Task 9B - Uji *restart* `server/game.db`, `README.md` & `REFERENSI_HITUNGAN_LAPORAN.md`, paket `.zip` (`release/v1.0-tubes`).
10. **Jadwal Integrasi Branch Git ke `main` (Sehari Setelah Tenggat Masing-Masing Peran):**
    1. **16 Des 2026 (Integrasi 0):** Merge `chore/init-scaffold` -> `main`.
    2. **20 Des 2026 (Integrasi 1):** Merge `abhidal` + `zidane` -> `main` (`cargo test` 6 topik lulus).
    3. **27 Des 2026 (Integrasi 2):** Merge `abhidal` + `zidane` -> `main` (4 Stage playable + server SQLite nyambung).
    4. **1 Jan 2027 (Integrasi 3):** Merge `abhidal` + `zidane` -> `main` (Shader WebGL2 + HUD DOTA + Guest Mode menyatu).
    5. **4 Jan 2027 (Integrasi 4 / Rilis Final):** Merge `release/v1.0-tubes` -> `main` + tag `v1.0-final` (**5-9 Jan: Code Freeze, 100% fokus menyusun laporan**).
    - Aturan anti-konflik: masukkan `**/target/` dan `public/pkg/` ke `.gitignore` selama koding fitur supaya biner `.wasm` tidak pernah bentrok saat *merge*.
11. **Perpindahan Direktori Kerja Aktif & Progres Implementasi (`15 Des 2026`):**
    - Pengerjaan kode proyek resmi dipindahkan ke folder mandiri: **`d:\dal\TINGKAT 2\ALIN\PR\god-of-war-tubes`** (sedangkan `d:\dal\TINGKAT 2\ALIN\PR\tubes` tetap disimpan utuh sebagai arsip kelima referensi starter).
    - **Aturan Git Tim:** Seluruh operasi `git init`, `branch`, `commit`, `push`, dan `pull` dilakukan secara mandiri oleh pengguna (agen tidak menjalankan perintah Git tersebut).
    - **Pengguna memegang Peran 1** (*Real-Time Arena, Physics & Hybrid WebGL Lead*).
    - **SELESAI - Setup Awal (`Integrasi 0`):**
      - Dibuat `.gitignore` (mengabaikan `**/target/`, `public/pkg/`, `server/game.db`), `README.md`, `game_wasm/Cargo.toml`, kerangka stub Peran 2 (`server/Cargo.toml`, `server/src/main.rs`, `migrations/01_full_schema.sql`, `public/sprites/.gitkeep`), serta kontrak data bersama `game_wasm/src/contract.rs` (`RenderSnapshot`, `SaveDto`, dll.).
    - **SELESAI - Task 1 (`[PERAN 1]` - `linalg.rs` & `basis.rs`):**
      - Mengikuti siklus TDD (*RED* -> `6 failed` -> *GREEN* -> `7 passed; 0 failed` + `cargo check --target wasm32-unknown-unknown` bersih tanpa *warning*).
      - `linalg.rs`: implementasi `Vec2` (`dot`, `norm`, `normalize` aman terhadap vektor nol, `direction_or` anti-NaN saat kursor tepat di Kratos, `project_onto`, `slide_along_wall`, `wall_slam_speed` untuk DOTA *Wall-Slam Stun*), `in_cone` (kerucut api `W`), dan `trainer_can_see` (FOV patroli Draugr).
      - `basis.rs`: implementasi `BIFROST_RUNES` (4 Batu Rune Vektor termasuk pasangan jebakan kolinear), `determinant`, `spans_plane`, `coordinates_in_basis`, dan `verify_bifrost_beam`.
    - **Langkah Selanjutnya untuk Peran 1 (setelah commit/push Integrasi 0 & Task 1):** Lanjut ke **Task 4 (`arena.rs`)** untuk simulasi real-time 60 FPS ke-4 Stage (termasuk Danau Sembilan Jörmungandr).

12. **Menu Utama & Narasi Stage (Lore God of War 2018) - DISETUJUI (`17 Des 2026`):**
    - Pertanyaan pengguna: apakah rancangan sudah memuat menu utama dan narasi per stage? Hasil cek PRD: **belum**, hanya ada kartu Login/Instant Play dan lore Jörmungandr sebagai mekanik.
    - Ditambahkan **PRD Bagian 4A**: alur layar `Title -> Main Menu -> Kartu Pembuka Stage -> Gameplay <-> Pause -> Game Over / Victory`, serta menu `Mulai Baru / Lanjutkan / Instant Demo / Hall of Valhalla / Pengaturan / Kredit / Masuk`.
    - Premis: Kratos dan Atreus menyebarkan abu Faye dari puncak tertinggi sembilan dunia, dipandu kepala Mimir. Narasi per stage: (1) Helheim, kumpulkan 2 Rune, menyelinap dari Draugr; (2) Danau Sembilan, bunyikan Tanduk Gjallarhorn untuk memanggil Jörmungandr; (3) Bifrost, bentangkan jembatan dengan dua Rune bebas linear; (4) Valhalla, kalahkan Valkyrie Queen Sigrun dengan memecahkan perisai lewat vektor eigen. Penutup: abu Faye ditaburkan dari puncak.
    - Atreus hanya hadir lewat dialog (tanpa sprite tambahan). Tanpa video atau sinematik, semua teks di `public/story.js`.
    - Dampak: **Task 8 (Peran 2, tenggat 31 Des)** bertambah menu, kartu pembuka, dan dialog. Skema SQLite bertambah kolom `stage_intro_seen_mask`. Peran 1 tidak ada tugas tambahan.

13. **Penyelesaian Task 4 Peran 1 - Simulasi Arena 60 FPS & Facade WASM (`17 Des 2026`):**
    - Diimplementasikan di branch `abhidal` menggunakan siklus TDD (*RED* -> *GREEN* `26 passed; 0 failed` tanpa *warning*, serta lolos paket `wasm-pack build --target web`):
      - `game_wasm/src/arena.rs` & `game_wasm/src/arena_sim.rs`: peta kontinu 4 Stage `64x32` (Stage 1 Helheim Es/Angin/Kolam/Tebing, Stage 2 Dermaga & Jalan Batu Tenggelam Danau Sembilan Jörmungandr, Stage 3 Jurang & Jembatan Bifrost, Stage 4 Pelataran Valhalla), gerak `WASD` ternormalisasi + `Shift` *Dash* ber-*cooldown*, kapak lepas-tangan `Q` (*boomerang* + membekukan kolam menjadi es + diperkuat kubah matriks `E` + bonus *Eitr Imbued*), pergantian serangan dasar otomatis menjadi **Guardian Shield Bash** saat kapak terbang di udara, kerucut api `W` (*dot product* + *Burn DoT* + *Wall-Slam Stun* berbasis `wall_slam_speed`), kubah matriks `E` pemantul proyektil musuh (`A * v`), patroli FOV Draugr (dipengaruhi kabut), koleksi 4 Batu Rune, kalibrasi Altar Bifrost & Tanduk Gjallarhorn, serta *respawn checkpoint* per stage.
      - `game_wasm/src/arena_tests.rs`: 18 uji unit simulasi menyeluruh termasuk perlindungan input `NaN`/`Infinity` dan *zero-offset cursor aim*.
      - `game_wasm/src/contract.rs`: ditambah field kompatibel-mundur `#[serde(default)]` `cone_fx` dan `frozen_tiles` pada `RenderSnapshot`.
      - `game_wasm/src/lib.rs`: `#[wasm_bindgen] pub struct RealmEngine` (`new`, `tick`, `cast_skill`, `calibrate_bifrost`, `calibrate_forge`, `set_weather`, `export_save`).
    - **Langkah Selanjutnya untuk Peran 1 (setelah commit mandiri pengguna di branch `abhidal`):** **Task 6 (`public/renderer.js` & aset sprite `.png` 4 Stage + hologram `Tab: Mimir's Vector Sight`)**.

14. **Perluasan Skala Dunia (`240 x 44` Ubin, Durasi 3-4 Menit/Stage), Mekanik Lingkungan GoW & 4 Boss Penjaga (`18 Des 2026`):**
    - Disetujui perluasan peta menjadi **`60 x 44` ubin per Stage (`240 x 44` total = `3840 x 704` piksel)** dengan sub-area berkelok + fitur *Quick Stage Warp* (`Alt+1..4`) untuk demo kelas.
    - Ditambahkan variasi aktivitas lingkungan khas *God of War*: **Roda Gigi Tancap Kapak (`Gear Pinning` via `Q`)**, **Semak Duri *Hel-Bramble* (dibakar via `W`)**, serta **Peti *Nornir* (3 lonceng Rune berwaktu untuk `+25 Max HP`)**.
    - Ditambahkan **1 Boss Penjaga di akhir tiap Stage (total 4 Boss)** yang masing-masing menguji mekanik stage terkait:
      1. *Stage 1 (Helheim):* **Mattugr Helson (Frost Troll)** - kebal depan, dikalahkan dengan *Wall-Slam Stun* (menjatuhkan Rune 2).
      2. *Stage 2 (Danau Sembilan):* **Frost Ancient (Golem Batu)** - kebal kecuali saat inti dada menembak laser yang dipantulkan balik oleh Kubah Matriks `E` ($A\mathbf{v}$) (menjatuhkan Rune 3).
      3. *Stage 3 (Jurang Bifrost):* **Svartáljofurr (Dark Elf Lord)** - ditaklukkan dengan kombo `E + Q` (*Prism Boost + Frost Slow*) & `W` / *Shield Bash* (menjatuhkan Rune 4).
      4. *Stage 4 (Valhalla):* **Valkyrie Queen Sigrun** - Rantai Markov + *Eigen Aegis* `R`.
    - Dilanjutkan langsung ke pembaruan peta `arena.rs` dan pembangunan **Task 6 (`public/sprites/*.png`, `public/renderer.js`, `public/dev-arena.html`)**.

15. **Penyelesaian Task 6 Peran 1 - 26 Sprite `.png`, Renderer 4-Stage `240x44`, Hologram Vector Sight & Halaman Uji `dev-arena.html` (`18 Des 2026`):**
    - **Pembaruan Dunia `240 x 44` & 4 Boss di Rust (`game_wasm/src/`):**
      - `arena.rs`, `arena_sim.rs`, `arena_tests.rs`, `contract.rs`, dan `lib.rs` diperbarui ke peta `240 x 44` (`60 x 44` per stage) lengkap dengan 4 Boss (*Mattugr Helson*, *Frost Ancient*, *Svartáljofurr*, *Valkyrie Queen Sigrun*), mekanik **Gear Pinning** (`Q`), **Hel-Bramble** (`W`), **Peti Nornir** (3 lonceng berwaktu -> `+25 Max HP`), serta API `map_cols()`, `map_rows()`, `map_tiles()`, dan `warp_to_stage(1..=4)`.
      - Lolos verifikasi `cargo test` (`18 passed; 0 failed; 0 warnings`), `cargo check --target wasm32-unknown-unknown`, serta build rilis `wasm-pack build --target web` ke `public/pkg/`.
    - **26 Aset Sprite Pixel-Art Nordik Transparan (`public/sprites/*.png`):**
      - Diekstrak, dibersihkan latar belakangnya secara transparan, dan diverifikasi bebas artefak: `kratos_idle.png`, `kratos_walk.png`, `kratos_dash.png`, `leviathan_axe.png`, `guardian_shield.png`, `blades_chaos.png`, `jormungandr.png`, `draugr.png`, `wisp.png`, `valkyrie_boss.png`, `troll_boss.png`, `ancient_boss.png`, `dark_elf_boss.png`, `frost_pine.png`, `ice_crystal.png`, `blue_torch.png`, `crate.png`, `gjallarhorn.png`, `rune_stone.png`, `bifrost_altar.png`, `pillar_intact.png`, `pillar_cracked.png`, `brazier.png`, `rune_gear.png`, `hel_bramble.png`, `nornir_chest.png`.
    - **Canvas 2D Renderer (`public/renderer.js`) & Harness Uji Terisolasi (`public/dev-arena.html`):**
      - `ArenaRenderer` (`480 x 270` 16:9 pixel-art) merender 3 lapis visual per stage (bintang kosmik paralaks, tekstur bioma Helheim / Danau Sembilan dengan siluet bayangan Jörmungandr di bawah air sebelum dipanggil & kepala raksasa Jörmungandr bernapas setelah dipanggil / Jurang Bifrost / Pelataran Yggdrasil Valhalla dengan 6 tungku api), rotasi kapak lepas-tangan vs *Guardian Shield*, *matrix shear* saat *Dash* beserta bayangan *afterimage*, 4 Boss dengan *telegraph* serangan & banner HP atas, partikel atmosfer, serta lapis **`Tab: Mimir's Vector Sight`** (vektor kecepatan $\mathbf{v}$, batas kerucut *dot product*, normal dinding, sinar bidik eigen $\mathbf{v}$ vs $A\mathbf{v}$ yang menyala emas saat *LOCKED ON*, dan probabilitas Markov Boss).
      - Dibuat `public/dev-arena.html` khusus uji coba mandiri Peran 1 tanpa menyentuh `public/index.html` milik Peran 2 (`zidane`).
    - **Langkah Selanjutnya untuk Peran 1 (setelah commit mandiri pengguna di branch `abhidal`):** **Task 7 (`public/webgl-fx.js` - Hybrid WebGL2 Post-FX Shader Pass dengan fallback `Shader FX: ON/OFF`)**.

16. **Evaluasi Visual Pertama & Rancangan Perombakan Bergaya *Sephiria* (Opsi 1 + Dunia Hidup) + Handoff Antar-AI (`18 Des 2026`):**
    - **Evaluasi Uji Coba `dev-arena.html`:** Tampilan versi pertama Task 6 dinilai masih di bawah ekspektasi visual karena lantai/dinding masih berupa kotak `fillRect` polos pada resolusi rendah `480x270` (membuat sprite pecah dan dinding bergaris-garis), efek *telegraph* masih juring merah polos, serta ruang `60x44` per stage terasa kosong (hanya 12 musuh & 24 prop di seluruh peta `240x44`).
    - **Keputusan Arah Baru (Referensi Utama: *Sephiria* - Team Horay, Opsi 1 + Dunia Padat Hidup):**
      1. **Tata Ruang & Dunia Hidup (`arena.rs` & `arena_sim.rs`):** Memahat tiap stage `60x44` menjadi 3-4 ruangan/lorong/pelataran terhubung (bukan satu kotak kosong), menambah **32+ musuh aktif** (Draugr dengan *telegraph* terjangan, Wisp dengan garis bidik, Einherjar), serta **75+ objek interaktif** (peti/guci pecah menjatuhkan *Yggdrasil Healthstone* `+15 HP`, kristal es/bara peledak AoE, pohon pinus, patung, rak senjata, obor biru, tungku api) + ratusan dekorasi tepi otomatis.
      2. **Visual 2.5D Pixel-Art HD `960x540` (`renderer.js` & `public/sprites/`):** Menaikkan kanvas internal ke `960x540` (`32x32` piksel layar per ubin) menggunakan tekstur *tileset* bioma asli tanpa garis kotak-kotak, dinding/tebing *autotile* 2.5D (atap batu/salju, muka tebing vertikal, bayangan jatuh ke lantai), kamera *look-ahead* ~12% ke arah kursor, bayangan kaki, dan *hit-flash* putih `80ms`.
      3. **Rasa Bertarung *Sephiria*:** `Klik Kiri` (tahan/klik) **3-Hit Combo Crescent Slash** + *micro-lunge* maju; `Shift` **Dodge-Dash dengan I-frames** + *afterimage*; `Space` **Perfect Guard / Parry (*Guardian Shield*)** berbasis kerucut *dot product* `0.25s` (memantulkan proyektil `1.6x` & men-*stun* penyerang dekat); serta *telegraph* serangan musuh/Boss di lapisan lantai dengan indikator waktu isi.
    - **Dokumen Handoff:** Dibuat `docs/HANDOFF_NEXT_AI_PERAN1.md` agar AI berikutnya dapat langsung melanjutkan eksekusi perombakan *Sephiria* (Task 4 & 6) lalu lanjut ke Task 7 (`public/webgl-fx.js`) tanpa kehilangan konteks.


17. **Perombakan Task 4 & Task 6 Bergaya *Sephiria* (Visual 2.5D `960x540`, Dunia Padat Hidup, & Rasa Bertarung) (`18 Des 2026`):**
    - **Pilar A - Tata Ruang & Dunia Padat (`arena.rs` & `arena_sim.rs`):**
      - `build_map()` dipahat menjadi 3-4 ruangan, lorong tebing, ceruk rahasia, dermaga, jembatan, dan pelataran Boss di tiap stage (`240 x 44` ubin) dengan seluruh koordinat uji `arena_tests.rs` tetap valid.
      - Populasi musuh dinaikkan menjadi **34 musuh** (Draugr ber-*telegraph* terjangan `0.45s`, Wisp dengan garis bidik, dan pengawal Einherjar) serta **84 prop interaktif** (peti & guci pecah menjatuhkan *Yggdrasil Healthstone* `+15 HP` atau *Spartan Ember* `+15 Rage`, kristal es & kristal bara peledak AoE, patung Einherjar, rak senjata, pinus es, obor biru, tungku api, pilar batu).
    - **Pilar B - Rasa Bertarung *Sephiria* (`contract.rs`, `arena_sim.rs`, `lib.rs`):**
      - `Klik Kiri` (tahan/klik) **3-Hit Combo Crescent Slash** bergantian kiri-kanan dengan *micro-lunge* maju, *finisher* ke-3 lebih lebar & kuat, `SlashFx`, dan `hit_flash` `80ms`.
      - `Shift` **Dodge-Dash** dengan *I-frames* penuh (`dash_timer = 0.20s`), `Space` **Perfect Guard / Parry (*Guardian Shield*)** (`PARRY` slot, kerucut `0.25s`, memantulkan proyektil `1.6x` ke arah kursor & men-*stun* penyerang jarak dekat `1.6s`), serta gerak darat lebih responsif (`WALK_SPEED = 130`).
      - Seluruh field baru di `contract.rs` memakai `#[serde(default)]` agar 100% kompatibel mundur dengan kode Peran 2 (`zidane`).
    - **Pilar C - Visual 2.5D Pixel-Art HD `960x540` (`renderer.js` & `dev-arena.html`):**
      - Resolusi kanvas dinaikkan ke `960 x 540` (`SCALE = 2`), dilengkapi offscreen `32x32` *tile atlas* organik tanpa garis kotak-kotak, dinding/tebing *autotile* 2.5D (atap, muka tebing batu/bata vertikal, *ambient occlusion*), kamera *look-ahead* ~12% ke arah kursor, *telegraph* lantai di bawah karakter dengan progres waktu isi, busur tebasan sabit, siluet putih *hit-flash*, lingkaran rune berputar untuk `E`, dan dukungan tahan `Klik Kiri` + `Space` Parry di `dev-arena.html`.
    - **Polesan Lanjutan Visual Indie Modern (`renderer.js`):**
      - Mengganti pola ubin `32x32` terpisah dengan **lembaran bioma *seamless* `128x128` (`4x4` ubin)** sehingga garis batu, retakan es, salju, dan papan kayu menyambung mulus tanpa pola acak terputus, ditambah transisi tepi bioma, banner dinding Nordik, lidah api obor/tungku animasi, goyangan pinus, sistem **partikel 60 FPS** (debu langkah, jejak es kapak, percikan tebasan/parry/hit, serpihan peti/kristal pecah), ayunan kapak dinamis, *crosshair* bidik, dan *vignette* sinematik.

18. **Perbaikan Sprite Kratos/Draugr, Transisi Portal/Tangga Stage, & Implementasi Task 7 (`webgl-fx.js`) (`18 Des 2026`):**
    - **Perbaikan Sprite Transparan:** Mengganti `kratos_idle.png`, `kratos_walk.png`, `kratos_dash.png`, dan `draugr.png` dengan *pixel-art* tajam ber-outline gelap solid tanpa lubang transparan di janggut maupun kaki.
    - **Transisi Portal & Tangga Antar-Stage (`arena_sim.rs`, `contract.rs`, `renderer.js`):** Menambahkan `stage_transition: Option<u8>` (`#[serde(default)]`) ketika Kratos melangkah masuk ke `BossGate` yang sudah terbuka (`c=60, 120, 180`), merender tangga batu kedatangan + portal Bifrost bercahaya, serta menampilkan banner sinematik transisi stage.
    - **Task 7 Hybrid WebGL2 Post-FX (`public/webgl-fx.js` & `dev-arena.html`):** Mengimplementasikan `createPostFX(sourceCanvas, glCanvas)` dengan *Threshold GPU Bloom*, *point-light* dinamis di sekitar Kratos, distorsi `mat2` di kubah `E`, *shockwave* radial `R`, serta tombol `Shader FX: ON/OFF` dan fallback aman ke Canvas 2D; dilengkapi *additive blending* (`lighter`) untuk VFX pertarungan & roh cahaya keliling ruangan di `renderer.js`.

19. **Pemulihan Sprite Asli Kratos/Draugr, Fisik Tabrakan Ornamen, & Dekorasi Padat 4 Stage (`18 Des 2026`):**
    - **Pemulihan Sprite Asli (`kratos_idle.png`, `kratos_walk.png`, `kratos_dash.png`, `draugr.png`):** Mengembalikan aset asli dari commit `HEAD` dan menambal lubang transparan di dalam siluet (janggut, dada, kaki) dengan *bracketed interior inpainting* sehingga proporsi asli Kratos 100% utuh dan solid.
    - **Fisik Tabrakan Ornamen (`arena_sim.rs`):** Menambahkan hitbox padat di `blocked()` untuk seluruh prop `intact` (`frost_pine`, `stone_pillar`, `einherjar_statue`, `brazier`, `blue_torch`, `gjallarhorn`, `bifrost_altar`, `snowy_boulder`, `broken_pillar`, `weapon_rack`, `shield_rack`, `crate`, `urn`, `barrel`, `ice_crystal`, `fire_crystal`, `rune_tablet`) dengan total **109 prop interaktif** di keempat stage.
    - **Detail Lingkungan (`renderer.js`):** Menambahkan sprite *pixel-art* khusus untuk `snowy_boulder`, `barrel`, `urn`, `rune_tablet`, `broken_pillar`, `shield_rack`, `weapon_rack`, `fire_crystal`, bayangan kontak tanah di tiap prop, tiang pancang dermaga Stage 2, busa tepi air, pola berlian Jembatan Bifrost, serta monolit ber-rune di Jurang Bifrost.

20. **Eksperimen Sub-Stage & Prop Raksasa 2.5D (`18 Des 2026` - Dievaluasi Ulang di Poin #21):**
    - Sempat diuji penambahan gerbang sub-stage (`rune_seal_gate`, `valhalla_seal_gate`), portal utara/selatan (`stage_portal`), serta prop raksasa prosedural (`mountain_peak`, `giant_pine`, `yggdrasil_root`, `giant_rune_arch`).

21. **Penyempurnaan Labirin 4 Bioma Berkelok, Alur Stage Tunggal, & Visual Pembatas Bioma Organik (`18 Des 2026`):**
    - **Evaluasi Pengguna:** Gerbang sub-stage tempelan & portal ganda dinilai membingungkan alur permainan; urutan Stage 3 belum tepat karena Boss berada sebelum Jembatan Bifrost; prop segitiga `mountain_peak` terlihat tempelan (tidak menyatu dengan perspektif *top-down*); serta pembatas eksplorasi sebelumnya memakai bata seragam/blok gelap sehingga rasa labirin per bioma belum terbentuk.
    - **Perbaikan Alur & Labirin 4 Bioma (`game_wasm/src/arena.rs`, `arena_sim.rs`, `arena_tests.rs`):**
      - Dihapus seluruh `rune_seal_gate`, `valhalla_seal_gate`, `stage_portal` ganda, serta prop tempelan `mountain_peak`, `yggdrasil_root`, dan `giant_rune_arch` -> tiap stage kini punya **1 pintu gerbang akhir (`BossGate`) yang konsisten**.
      - Ke-4 stage dipahat menjadi **labirin berkelok (*winding biome labyrinth*)** yang memblokir lari lurus horizontal `y=22`:
        1. *Stage 1 (Bioma Hutan Pinus & Lembah Glasial Helheim):* Berkelok ke utara (cabang *Hel-Bramble* -> Rune 1) -> Cekungan Danau Es -> turun ke selatan membekukan Sungai Helheim dengan Kapak `Q` (cabang *Peti Nornir 1*) -> mendaki Ngarai Angin -> Arena Boss *Mattugr Helson*.
        2. *Stage 2 (Bioma Pesisir Tebing Lumut & Danau Sembilan):* Susuri tebing lumut utara menghindari teluk air -> tancapkan kapak di *Rune Gear* -> Dermaga *Gjallarhorn* memanggil *Jörmungandr* -> labirin jalan batu tenggelam bercabang dua (utara ke Boss *Frost Ancient*, selatan ke *Peti Nornir 2*).
        3. *Stage 3 (Bioma Pulau Melayang Jurang Kosmik Bifrost):* Rantai pulau melayang berkelok S-curve (cabang utara *Peti Nornir 3*, pulau selatan menyimpan **Rune ke-4**) -> **Altar & Jembatan Cahaya Bifrost** -> Pulau Benteng Astral tempat Boss **Svartáljofurr** menjaga Gerbang Valhalla.
        4. *Stage 4 (Bioma Benteng Emas & Koloseum Valhalla):* Serambi masuk terbelah oleh bastion tengah menjadi **Koridor Kembar Einherjar** (sayap utara & selatan berkarpet merah-emas) yang bermuara ke Koloseum Oktagonal Yggdrasil tempat Final Boss **Valkyrie Queen Sigrun**.
      - Seluruh **24 unit test Rust** (termasuk validasi posisi 34 musuh dan 119 prop organik agar bebas tumpang-tindih dinding/air/jurang) lulus 100%.
    - **Perbaikan Visual Pembatas Bioma & Pencahayaan (`public/renderer.js`, `public/dev-arena.html`):**
      - Masing-masing stage kini memiliki arsitektur pembatas bioma yang kontras dan berbeda: (1) Tebing batu-es alami bersalju putih tebal dengan gugusan pohon pinus di punggung tebing & es menggantung; (2) Tebing batu pesisir berlumut hijau dengan buih ombak mengelilingi seluruh garis pantai; (3) Pulau batu melayang berbingkai kristal sian dengan **tebing batu menggantung 2.5D (*hanging under-cliff*)** di atas nebula kosmik; (4) Benteng batu pahat Nordik lengkap dengan puncak menara (*crenellation*), salju tipis, dan lis emas.
      - Lapisan gelap `drawLightmapPass` dijernihkan dan diberi rona warna khas per bioma agar detail tiap dunia tampil hidup dan terbaca jelas.

22. **Penyempurnaan Visual Kelas Indie (17 Aset `.png` Baru, Tebing 2-Ubin 2.5D, Kemurnian Bioma 100%), *Tactical Pause* Kartu Pekerjaan, & *Spartan Rage* (`18 Des 2026`):**
    - **17 Aset Pixel-Art `.png` Baru (`public/sprites/`):**
      - 9 sprite transparan baru: `pine_cluster_large.png`, `glacier_outcrop_large.png`, `moss_cliff_large.png`, `moss_boulder.png`, `astral_monolith_large.png`, `valhalla_pillar_large.png`, `einherjar.png` (prajurit emas Asgard khusus Stage 3-4 pengganti duplikasi `draugr.png`), `astral_urn.png` (wadah relik kristal penghancur Stage 3 pengganti peti kayu), dan `valhalla_urn.png` (guci relik emas Stage 4 pengganti barel/peti kayu).
      - 8 tekstur *tileset* pixel-art *seamless* baru: `tile_snow.png`, `tile_moss_stone.png`, `tile_bifrost_stone.png`, `tile_valhalla_stone.png`, serta 4 fasad tebing vertikal 2-ubin (`128x64`): `cliff_helheim.png`, `cliff_lake.png`, `cliff_bifrost.png`, `cliff_valhalla.png`.
    - **Kemurnian Prop 100% per Bioma & Pengisian Sekat Labirin (`arena_sim.rs`, `arena_tests.rs`, `renderer.js`):**
      - Dihapus seluruh prop nyasar lintas-bioma dan diverifikasi lewat unit test ketat `props_are_strictly_biome_pure_per_stage_and_include_large_boundary_landmarks`.
      - Sekat tebal `Tile::Wall` otomatis dipadati prop besar sesuai biomanya di layer *Y-sorted* (tanpa terpotong urutan ubin) lengkap dengan efek transparansi kanopi saat Kratos melintas di belakangnya.
    - **6 Peningkatan Visual `renderer.js`:** (1) Lantai & dinding memakai tekstur `.png` berarsir penuh; (2) Fasad tebing 2.5D dinaikkan menjadi **2 ubin (`32px` logis / `64px` HD)**; (3) Penghalus sudut & pinggiran organik antar-bioma; (4) Sprite khusus `einherjar.png` + gerak napas/melayang & hadap kiri-kanan dinamis ke-4 Boss; (5) Busur tebasan poligon bulan sabit meruncing (*tapered crescent smear*, berubah hijau *Eitr* atau merah-emas *Spartan Rage*); (6) Pendar pantulan cahaya berwarna di lantai (*colored ground bounce-light*).
    - **Tactical Pause + 3 Kartu Pekerjaan Aljabar Linear (`public/dev-arena.html` & `grant_grace` di Rust):**
      - Menekan `F` membekukan simulasi arena 100% (*Tactical Pause*) sehingga Kratos aman saat pemain menghitung **Kartu Stage 2 Gjallarhorn (Determinan & SPL $2\times 2$)**, **Kartu Stage 3 Altar Bifrost (Basis $\mathbb{R}^2$ & Kombinasi Linear + kanvas grafik panah vektor 2D interaktif)**, maupun **Kartu Stage 4 Analisis Vektor Eigen Sigrun**, ditambah `0.6s` *invulnerability grace* saat kembali bertarung.
    - **Penyempurnaan Gameplay & Akademik Peran 1:** Diaktifkan **Spartan Rage (`Tombol X`)** saat Rage $\ge 50$ (`+40%` damage, gerak `+22%`, *life-leech* `+4 HP`/tebasan, aura merah-emas), kompas objektif halus (*Rune Wayfinder*), kilatan *respawn*, kartu kemenangan akhir Valhalla, serta kelengkapan hologram 6-topik **`Tab: Mimir's Vector Sight`** (termasuk normal dinding $\mathbf{n}$ & proyeksi $\text{proj}_{\mathbf{n}}\mathbf{v}$, $\cos\theta$ FOV Draugr, Markov Boss, matriks Prisma $A\mathbf{v}$, dan sumbu Eigen). Seluruh **`26/26` unit test Rust lulus 100%**.
