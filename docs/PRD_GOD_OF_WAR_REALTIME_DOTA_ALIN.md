# Product Requirements Document (PRD)
## God of War: Realms of Vector (Real-Time Action & Tactical Linear Algebra Edition)

- **Tanggal Pembaruan:** 15 Desember 2026
- **Mata Kuliah:** Aljabar Linear Praktikum (`25TI2103` - D4 Teknik Informatika POLBAN)
- **Referensi Materi:** Starter 1 sampai Starter 5 (`25ti2103-alin-main`, `starter2`, `starter3`, `starter4`, `starter5`)
- **Bahasa Inti (Wajib):** **Rust** (`game_wasm` untuk simulasi *real-time* + matematika 60 FPS via WebAssembly, serta `server` Axum + SQLite + Argon2id untuk persistensi & verifikasi jawaban)
- **Ukuran Tim:** 2 Orang

---

## 1. Visi Produk & Gambaran Hasil Akhir (Standar Portofolio)

Game ini dirancang bukan sekadar untuk menggugurkan kewajiban praktikum, melainkan sebagai **proyek portofolio *Rust + WebAssembly 60 FPS Action RPG*** yang terasa hidup layaknya game indie komersial (inspirasi: *Hades*, *God of War 2018*, dan *DOTA Aghanim's Labyrinth*):
1. **Pertarungan Real-Time dengan Reaksi Kombo ala DOTA:** Kratos bergerak bebas di arena menggunakan `WASD` + `Shift` (*Dash*), membidik `360°` dengan kursor, dan menggabungkan 4 skill aktif (`Q`, `W`, `E`, `R`) lengkap dengan *status effects* (**Frost Slow**, **Chaos Burn DoT**, **Wall-Slam Stun**, **Matrix Reflect**, dan **Eigen Break**).
2. **Matematika sebagai Senjata Visual Live (Tanpa Pop-up Kuis Kaku):** Konsep Starter 1-5 diwujudkan menjadi mekanik fisik dan bidikan visual langsung di layar (misalnya mengunci sudut sinar **Vektor Eigen** secara *live* untuk menjebol perisai Boss, atau menggeser tuas energi kombinasi linear sinar Bifrost), dilengkapi *mode inspeksi opsional* untuk verifikasi angka praktikum.

Prinsip rekayasa utama: **maksimal pada *game feel* ("juice"), minimal pada *boilerplate* (tanpa overengineering)**.

---

## 2. Pemilihan Topik Aljabar Linear (6 Topik dari Starter 1-5)

Ketentuan tugas besar mewajibkan **minimal 4 topik** dari Starter 1-5. Untuk memperbagus hasil akhir tanpa *overengineering*, proyek ini menerapkan **6 topik** yang terbagi ke dalam dua peran mekanik: **4 topik penggerak aksi real-time** dan **2 topik sesi kalibrasi/puzzle**.

| No | Topik Aljabar Linear | Sumber Starter | Penerapan di Dalam Game |
| :-: | :--- | :--- | :--- |
| **1** | **Vektor Euclidean: Norma, Vektor Satuan & Proyeksi Ortogonal** | Starter 1 (`linalg.rs`) | Gerak mulus Kratos di es Helheim, dorongan angin, *wall-sliding* ($\mathbf{v} - \text{proj}_{\mathbf{n}}\mathbf{v}$), serta lintasan lempar-balik proyektil **Skill `Q` (Leviathan Axe)** menuju titik kursor. |
| **2** | **Hasil Kali Titik (*Dot Product*) & Sudut Antarvektor** | Starter 1 (`linalg.rs`) | Hitbox kerucut serangan **Skill `W` (Blades of Chaos Cone)** ($\frac{\mathbf{r}\cdot\hat{\mathbf{f}}}{\|\mathbf{r}\|} \ge \cos\theta$), serta kerucut *aggro*/FOV Draugr patroli dan serangan *slam* Boss. |
| **3** | **Basis, Kebebasan Linear & Koordinat di $\mathbb{R}^2$** | Starter 2 (`basis.rs`) | **Sesi Taktis 1 (Altar Jembatan Bifrost):** Memilih 2 Batu Rune bebas linear ($\det(\mathbf{a},\mathbf{b}) \neq 0$) dan menghitung koefisien $(c_1, c_2)$ agar $c_1\mathbf{a} + c_2\mathbf{b} = \mathbf{t}$ membuka jalan ke arena tengah. |
| **4** | **Rantai Markov ($x_{k+1} = P x_k$ & Distribusi Stasioner)** | Starter 3 (`markov.rs`) | **AI Stance Boss Real-Time & Aura Cuaca Arena:** Cuaca 3-state mengubah efek skill di seluruh map, sedangkan Boss berganti fase tempur (*Agresif / Cermin / Area*) mengikuti matriks stokastik $P$ yang peluang berikutnya tampil *live* di HUD *Foresight Mimir*. |
| **5** | **Determinan & Invers Matriks $2\times 2$ / SPL Kalibrasi** | Starter 4 (`matrix_lab.rs`) | **Resonansi Tanduk Gjallarhorn (Danau Sembilan):** Menyelesaikan kalibrasi matriks/SPL $2\times 2$ di dermaga untuk memanggil **Jörmungandr**, menyurutkan air danau, dan memberkati kapak dengan **Eitr Imbued** (*upgrade* level skill `Q/W/E`). |
| **6** | **Transformasi Linear ($A\mathbf{v}$) & Nilai/Vektor Eigen ($A\mathbf{v} = \lambda\mathbf{v}$)** | Starter 5 (`tower.rs`) | **Real-Time + Sesi Klimaks Boss:** **Skill `E` (Bifrost Prism)** membelokkan vektor proyektil dengan matriks $A\mathbf{v}$ secara *real-time*. Saat HP Boss `50%`, Boss menyalakan perisai kebal **Eigen Aegis** yang hanya bisa dipecahkan lewat **Skill `R` (Sesi Eigen-Breaker)** dengan memasukkan nilai & vektor eigen matriks perisai. |

### Topik yang Sengaja Dipangkas (Anti-Overengineering)
- **Gram-Schmidt $\mathbb{R}^3$ (12 kolom input), Uji Subruang Sampel, dan Invers Manual $3\times 3$ (9 kolom input):** Sengaja tidak dimasukkan karena mengisi belasan kotak desimal di tengah game *action* 2D merusak ritme permainan dan menambah kompleksitas UI tanpa menambah keseruan mekanik.

---

## 3. Mekanik Pertarungan Real-Time & Efek ala DOTA

Seluruh simulasi waktu nyata (*tick* 60 Hz, *cooldown*, *collision*, *damage over time*, dan mutasi vektor proyektil) dieksekusi di **Rust (`game_wasm`)**.

### A. Kontrol Pemain
- **`W A S D` + `Shift` (*Dash*):** Menggerakkan Kratos ke 8 arah (vektor kecepatan ternormalisasi) serta *Dash* singkat dengan efek miring (*shear matrix*) dan bayangan *afterimage*.
- **Kursor Mouse:** Menentukan vektor arah bidik $\hat{\mathbf{d}}$ Kratos dan sudut putar sprite *Leviathan Axe* secara *real-time*.
- **Klik Kiri / `Spasi`:** Ayunan kapak jarak dekat (*basic melee*), atau otomatis berganti menjadi **Guardian Shield Bash** saat kapak sedang terbang di udara.
- **`Q`, `W`, `E`, `R`:** Mengaktifkan 4 skill bergaya DOTA.
- **`F` (Interaksi):** Membunyikan/menyelaraskan Tanduk Gjallarhorn di Danau Sembilan (memanggil Jörmungandr), menggeser tuas sinar Altar Bifrost, atau membaca Prasasti Mimir (dilengkapi tombol kecil *Mode Input Angka Manual* untuk pembuktian perhitungan saat demo dosen).
- **`Tab` (*Mimir's Vector Sight*):** Menampilkan/menyembunyikan lapisan hologram X-Ray matematika *real-time* di atas arena.

### B. Kit Skill Kratos & Status Effects ala DOTA

| Tombol | Nama Skill | Visual & Efek ala DOTA | Konsep Matematika di Rust | Cooldown |
| :-: | :--- | :--- | :--- | :-: |
| **`Q`** | **Leviathan Throw** | Proyektil kapak es meluncur lurus ke arah kursor lalu kembali (*boomerang*), meninggalkan jejak partikel biru. Musuh yang terkena mengalami **Frost Slow** (`-40%` kecepatan gerak selama `2.5s`, indikator cincin es di kaki musuh). | Vektor satuan arah $\hat{\mathbf{d}} = \frac{\mathbf{m}-\mathbf{p}}{\|\mathbf{m}-\mathbf{p}\|}$, interpolasi kecepatan balik menuju posisi Kratos terkini. | `3.0 dtk` |
| **`W`** | **Chaos Flame Cone** | Sapuan rantai api berbentuk kerucut `70°` di depan kursor. Memberi efek **Chaos Burn** (`3 damage/detik` selama `3s`, indikator partikel bara merah & teks angka DoT). | Uji jarak norma $\|\mathbf{r}\| \le R$ dan sudut kerucut via *dot product* $\frac{\mathbf{r}\cdot\hat{\mathbf{d}}}{\|\mathbf{r}\|} \ge \cos(35^\circ)$. | `5.0 dtk` |
| **`E`** | **Bifrost Matrix Field** | Memasang kubah matriks persegi/lingkaran selama `3.5s` di depan Kratos. Proyektil musuh yang masuk dipantulkan balik oleh matriks refleksi/rotasi $A$, sedangkan kapak `Q` Kratos yang melewatinya dipercepat (`1.5x` kecepatan & *damage*). | Transformasi linear vektor kecepatan proyektil $\mathbf{v}_{\text{baru}} = A\mathbf{v}_{\text{lama}}$ (`apply_linear_transform`). | `7.0 dtk` |
| **`R`** | **Mimir's Eigen-Breaker** *(Ultimate)* | Saat biasa: gelombang kejut area di sekitar Kratos. Saat Boss menyalakan **Eigen Aegis**: lantai menampilkan garis sinar $\mathbf{v}$ dan bayangan $A\mathbf{v}$ secara *live*; pemain mengunci sudut di mana kedua garis berhimpit sejajar (*eigenvector lock-on*) lalu menekan `R` untuk menghancurkan perisai dengan *shockwave* WebGL2 + **Break & Stun `4.0s`** (tersedia juga opsi input angka $\lambda, \mathbf{v}$ untuk mode verifikasi praktikum). | Persamaan karakteristik $\det(A - \lambda I) = 0$ dan verifikasi $\|A\mathbf{v} - \lambda\mathbf{v}\| \le \varepsilon\|\mathbf{v}\|$. | `12.0 dtk` |

### C. AI Musuh, Cuaca Arena & Boss Real-Time
1. **Draugr Pengintai & Prajurit (Zona 1 & 2):**
   - Berpatroli di sepanjang vektor rute $\mathbf{p}_1 \leftrightarrow \mathbf{p}_2$ dengan kerucut FOV terlihat di tanah. Saat Kratos masuk ke kerucut FOV, status musuh berubah menjadi **Aggro (`!`)** dan mengejar serta menyerang Kratos secara *real-time*.
2. **Frost Troll / Wisp Caster (Zona 2 & 3):**
   - Menembakkan bola energi vektor ke posisi Kratos (bisa dibelokkan balik dengan **Skill `E`**!) dan menjatuhkan **Batu Rune Vektor** saat dikalahkan.
3. **Boss Utama: Valkyrie Queen Sigrun (Zona 3 - Pelataran Valhalla):**
   - **Siklus Stance Markov Real-Time:** Setiap `5 detik`, Rust memajukan distribusi Markov $x_{k+1} = P x_k$ dan mengambil sampel `sample()` untuk menentukan pola serangan Boss berikutnya:
     - *State 0 (Aerial Dive - Merah):* Menerjang cepat ke arah Kratos dengan indikator garis merah (*telegraph* `0.8s`).
     - *State 1 (Wing Aegis - Emas):* Mengurangi *damage* depan dan menembakkan 3 proyektil menyebar.
   - Panel kecil **Foresight Mimir** di sudut HUD terus memperlihatkan `% peluang State berikutnya` secara langsung sehingga pemain bisa menyiapkan `E` sebelum Boss menerjang.
   - **Fase Klimaks 50% HP (Eigen Aegis):** Boss berhenti di tengah arena, dikelilingi perisai kristal matriks $A = \begin{bmatrix} 4 & 1 \\ 2 & 3 \end{bmatrix}$ yang memantulkan semua proyektil biasa (mengadopsi visual pantulan Starter 5). Pemain menekan **`R`** untuk menyelesaikan **Sesi Eigen-Breaker**, memecahkan perisai dalam 3 sambaran petir Bifrost, memberikan *Stun*, dan membuka fase penghabisan!
4. **Aura Cuaca Fimbulwinter (Markov 3-State):**
   - Berubah secara berkala (*Cerah Midgard* = bonus *damage* Burn `W`, *Kabut Niflheim* = memperpendek FOV Draugr `70%`, *Badai Fimbulwinter* = memperkuat dorongan angin di Zona 1 & durasi *Frost Slow* `Q`).

### D. Lapisan "Living Game & Portfolio Showcase" (Dampak Tinggi, Kode Ringkas)
Agar game ini layak dipamerkan di portofolio *Software Engineering* tanpa membengkakkan beban pembuatan aset:
1. **Kapak Terpisah dari Tubuh (*Detached Weapon State* khas God of War):** Sprite *Leviathan Axe* dipegang terpisah dari sprite badan Kratos dan berputar `360°` mengikuti arah kursor. Saat `Q` dilempar, kapak benar-benar hilang dari tangan Kratos (serangan jarak dekat otomatis berganti menjadi **Shield Bash / Tinju**) hingga kapak terbang kembali dan tertangkap dengan efek kilatan es + *screen bump*.
2. **Animasi Prosedural Matriks di Atas Sprite Sederhana:** Walau sprite karakter hanya 2-4 *frame*, gerakan terasa hidup lewat transformasi matriks 2D langsung (efek miring/*shear* + bayangan *afterimage* ala *Hades* saat Kratos melakukan `Shift` *Dash*, serta efek *squash-and-stretch* saat musuh terkena hantaman).
3. **Tombol `Tab` "Mimir's Vector Sight" (Mode X-Ray Matematika untuk Recruiter & Dosen):**
   - *Mode Normal:* Layar permainan bersih, gelap-atmosferik ala Nordik, tanpa rumus yang mengganggu imersi.
   - *Mode Vector Sight (`Tab`):* Menampilkan lapisan hologram vektor kecepatan $\mathbf{v}$, kerucut *dot product*, garis proyeksi normal dinding (*Wall-Slam*), kisi distorsi matriks $A\mathbf{v}$, sumbu *lock-on* Vektor Eigen, dan probabilitas *live* Rantai Markov di atas arena. Ini membuktikan secara visual bahwa seluruh engine ditulis murni di **Rust + WASM**.
4. **Interaksi Lingkungan & Kombo *Wall-Slam*:** Dorongan skill `W` yang menghempaskan musuh ke dinding memberikan **Wall-Slam Stun** proporsional terhadap besar proyeksi ortogonal $\|\text{proj}_{\mathbf{n}}\mathbf{v}\|$ dan meretakkan pilar batu; jalur kapak es `Q` membekukan tanah basah menjadi lintasan seluncur sementara.
5. **Sinematik Ringan (*Game Juice*) & Akses Portofolio 1-Klik:**
   - *Hit-stop* (`50ms`), *screen-shake*, *bullet-time slow-motion* (`0.3s` saat perisai Eigen Boss hancur), dan efek suara sintetis (Web Audio API).
   - Tombol **"Instant Demo (Guest Mode)"** di halaman awal agar pengunjung portofolio bisa langsung bermain dalam 1 klik tanpa registrasi, berdampingan dengan **Login Akun SQLite (Argon2id)** + **Papan Rekor Hall of Valhalla** untuk penilaian praktikum.

---

## 4. Desain Dunia, Dekorasi & Elemen Hidup di 4 Stage (`64 x 32` Tile Kontinu)

Satu dunia kontinu `1024 x 512` piksel (`64 x 32` ubin) dengan kamera *scrolling* (`320x180` piksel logis, `image-rendering: pixelated`). Setiap stage memiliki lebar `16` kolom dengan biome, dekorasi berlapis, pencahayaan WebGL2, dan momen sinematik tersendiri:

1. **Stage 1 (Kolom `0..=15`) - Lembah Es Helheim:**
   - *Mekanik & Objektif:* Lantai es licin, hembusan angin badai, tebing batu (*wall-sliding*), patroli Draugr, dan **2 Batu Rune Vektor** pertama.
   - *Dekorasi & Elemen Hidup:* Pohon pinus beku (*frost pines*), gugusan kristal es bercahaya biru, retakan permukaan danau beku, obor api biru Helheim yang berkelip, partikel salju miring mengikuti vektor angin, serta **pilar es & peti kayu yang hancur berkeping** saat terhantam kapak `Q` atau *Wall-Slam*.
2. **Stage 2 (Kolom `16..=31`) - Danau Sembilan: Pertemuan Jörmungandr (*Lake of Nine*):**
   - *Mekanik & Momen Ikonik Lore God of War:* Kratos tiba di dermaga batu Danau Sembilan yang jalannya masih terendam air dalam. Saat Kratos menyelaraskan **Tanduk Gjallarhorn** (kalibrasi resonansi matriks/SPL $2\times 2$ Starter 4) dan melempar kapaknya ke danau, terdengar gemuruh *sub-bass*, layar bergetar, riak air WebGL2 membesar, dan **kepala raksasa Jörmungandr (Sang Ular Dunia)** muncul megah dari balik kabut danau!
   - *Dampak ke Dunia & Gameplay:* Pergerakan tubuh raksasa Jörmungandr **menyurutkan permukaan air Danau Sembilan**, menyingkap jembatan batu kuno yang tadinya tenggelam beserta **Batu Rune Vektor ke-3** yang dijaga *Sea Draugr*, lalu Jörmungandr mengembalikan *Leviathan Axe* dengan berkah **"Eitr Imbued"** (*upgrade* permanen `weapon_upgraded = true`: memperbesar *damage* & menambahkan efek korosi hijau-sian pada kapak `Q`).
   - *Dekorasi & Elemen Hidup:* Air danau gelap dengan bayangan siluet tubuh ular raksasa bergerak perlahan di bawah air sebelum dipanggil, sprite kepala & sisik raksasa Jörmungandr bermata emas bercahaya yang bernapas pelan di tepi dermaga setelah bangkit, menara emas Kuil Tyr, dermaga kayu tua, dan riak gelombang air di shader WebGL2.
3. **Stage 3 (Kolom `32..=47`) - Jurang Bifrost:**
   - *Mekanik & Objektif:* **Batu Rune Vektor ke-4**, pertempuran melawan *Wisp/Frost Troll* penembak proyektil (latihan pantulan kubah matriks `E`), dan **Altar Bifrost** (penyelarasan tuas sinar kombinasi linear $c_1\mathbf{a} + c_2\mathbf{b} = \mathbf{t}$ untuk membentangkan jembatan menuju Valhalla).
   - *Dekorasi & Elemen Hidup:* Jurang kosmik berbintang (*starfield*) dengan batu melayang di kedalaman, lingkaran pahatan Rune emas di lantai altar, kristal reseptor berdenyut, dan jembatan cahaya pelangi-sian Bifrost yang menyala hidup saat terbuka.
4. **Stage 4 (Kolom `48..=63`) - Arena Pelataran Valhalla:**
   - *Mekanik & Objektif:* Prasasti Mimir dan pertarungan puncak *real-time* melawan **Valkyrie Queen** (siklus Markov + penghancuran perisai *Eigen Aegis* lewat *live Eigenvector Lock-on* `R`).
   - *Dekorasi & Elemen Hidup:* Dinding benteng berukir Yggdrasil, lantai batu melingkar dengan segel Rune raksasa, patung prajurit Einherjar di gerbang, **6 tungku api (*braziers*)** keliling arena yang memancarkan cahaya hangat di WebGL2 (berubah warna saat fase *Eigen Aegis*), serta pilar batu yang retak terkena *Wall-Slam* atau *shockwave* `R`.

---

## 4A. Menu Utama, Alur Layar & Narasi Stage (Lore God of War 2018)

Tujuan bagian ini: pemain punya alasan cerita untuk lanjut dari stage ke stage, dan setiap konsep matematika muncul karena kebutuhan cerita, bukan sekadar soal. Seluruh teks disimpan sebagai data di `public/story.js` (milik Peran 2) agar mudah diedit tanpa menyentuh logika game. Urutan peristiwa lore dipadatkan dan disesuaikan untuk kebutuhan gameplay.

### A. Alur Layar
```text
Title Screen -> Main Menu -> [Kartu Pembuka Stage] -> Gameplay <-> Pause
                                                         |-> Game Over -> ulang dari checkpoint stage
                                                         '-> Victory -> rekap statistik -> Hall of Valhalla
```
- **Title Screen:** logo game, latar arena dengan salju dan api, teks "Tekan Enter".
- **Main Menu:** `Mulai Baru`, `Lanjutkan` (aktif bila ada save di SQLite, atau save lokal untuk Guest), `Instant Demo`, `Hall of Valhalla`, `Pengaturan`, `Kredit`, dan `Masuk / Daftar` untuk akun SQLite.
- **Pengaturan:** `Shader FX ON/OFF`, volume SFX, `Vector Sight default ON/OFF`, tampilan daftar kontrol.
- **Pause (`Esc`):** `Lanjutkan`, `Pengaturan`, `Simpan ke SQLite`, `Kembali ke Menu Utama`.
- **Game Over:** teks singkat Mimir, lalu `Coba Lagi` dari awal stage berjalan (progres Rune, jembatan, dan upgrade tidak hilang).
- **Victory:** kartu penutup cerita, rekap waktu, jumlah Rune, jumlah terdeteksi patroli, lalu waktu masuk ke `best_clear_ms` dan papan rekor.
- **Kartu Pembuka Stage:** layar penuh gelap berisi judul stage, 2-3 baris narasi, satu tujuan, dan tombol `Enter` untuk mulai. Dilewati dengan `Space`/`Enter`, dan hanya tampil otomatis sekali per save (`stage_intro_seen_mask`). Pemain bisa membukanya lagi dari menu Pause.
- **Dialog di dalam game:** kotak teks kecil di bawah layar (nama pembicara + 1-2 kalimat) yang tidak menghentikan gerak, dipicu oleh posisi atau kejadian tertentu.

### B. Premis Cerita
Kratos dan putranya Atreus menjalankan permintaan terakhir Faye: menyebarkan abunya dari puncak tertinggi sembilan dunia. Kepala Mimir, yang dibawa Kratos di sabuknya, jadi pemandu dan tahu jalur antardunia. Dalam game ini Atreus tampil lewat suara/dialog singkat saja (tanpa sprite tambahan) supaya beban aset tetap kecil. Penghalang tiap stage selalu berupa rintangan fisik yang hanya bisa dilewati dengan konsep Aljabar Linear, dan Mimir menjelaskan kenapa dengan bahasa cerita.

### C. Narasi per Stage
| Stage | Kartu pembuka (ringkas) | Tujuan di layar | Dialog kunci | Alasan konsep matematika muncul |
| :--- | :--- | :--- | :--- | :--- |
| **1. Lembah Es Helheim** | Kabut dingin menutup jalur menuju puncak. Draugr berpatroli di danau beku, dan Mimir mengingatkan bahwa Batu Rune di sini adalah kunci pintu-pintu selanjutnya. | Kumpulkan 2 Batu Rune Vektor | Mimir: "Jangan terlihat, Anak Muda. Draugr hanya melihat apa yang ada di depannya." | Es licin dan angin (vektor, proyeksi dinding) untuk bergerak; kerucut pandang Draugr (dot product) untuk menyelinap. |
| **2. Danau Sembilan** | Jalan menuju puncak tenggelam di bawah danau. Menurut Mimir, hanya Jörmungandr, Sang Ular Dunia, yang bisa menyurutkan airnya, dan Tanduk Gjallarhorn bisa memanggilnya. | Selaraskan dan bunyikan Tanduk Gjallarhorn | Atreus: "Ayah, ada sesuatu yang sangat besar di bawah air." Jörmungandr: "Kau membangunkanku, Hantu Sparta..." | Resonansi tanduk disetel dengan sistem persamaan/matriks 2x2 (determinan dan invers), kunci untuk memanggil Jörmungandr. |
| **3. Jurang Bifrost** | Di seberang jurang ada gerbang menuju Valhalla, dan jembatan kosmik Bifrost sudah padam. Mimir: dua Batu Rune dari stage sebelumnya adalah "arah" yang harus dipadukan. | Bentangkan jembatan Bifrost | Mimir: "Dua arah saja tidak cukup kalau keduanya sejajar. Pilih dua yang berbeda." | Basis dan kombinasi linear: dua Rune yang bebas linear dengan koefisien tepat menyentuh kristal sasaran. |
| **4. Pelataran Valhalla** | Valkyrie Queen Sigrun menjaga gerbang puncak. Perisai kristalnya menolak semua serangan biasa. Mimir: perisai itu mengubah arah segalanya, kecuali satu sumbu. | Kalahkan Valkyrie Queen | Sigrun: "Tak ada yang melewati gerbang ini tanpa izinku." Mimir: "Cari arah yang tidak berubah saat perisainya bekerja!" | Rantai Markov (pola serangan Sigrun yang bisa ditebak) dan vektor eigen (sumbu yang tidak berubah arah) untuk memecahkan perisai. |

### D. Kartu Penutup
Setelah Sigrun jatuh, gerbang puncak terbuka. Kratos menaburkan abu Faye dari puncak sambil Atreus berdiri di sampingnya, lalu muncul rekap statistik dan tombol `Hall of Valhalla`.

### E. Batasan Biaya (Anti-Overengineering)
- Tidak ada video atau animasi sinematik. Semua adegan memakai kartu teks, potret statis opsional, dan dialog kecil.
- Atreus dan Jörmungandr (selain kepala raksasa yang sudah ada di Stage 2) tidak memerlukan sprite baru.
- Teks dapat diubah di `story.js` tanpa kompilasi ulang WASM.

---

## 5. Arsitektur Teknis Wajib Rust di `d:\dal\TINGKAT 2\ALIN\PR\god-of-war-tubes`

```text
god-of-war-tubes/
├── game_wasm/                 # [RUST - WASM] Otak Utama Game & Matematika
│   └── src/
│       ├── linalg.rs          # Vektor, dot product, norma, proyeksi, FOV (Starter 1)
│       ├── basis.rs           # Determinan 2x2, rentang bidang, koordinat basis (Starter 2)
│       ├── markov.rs          # Transisi stokastik, stasioner, RNG deterministik (Starter 3)
│       ├── matrix_small.rs    # Invers & SPL 2x2 ringkas untuk Brankas Upgrade (Starter 4)
│       ├── linear_eigen.rs    # Transformasi A*v, nilai eigen & vektor eigen 2x2 (Starter 5)
│       ├── arena.rs           # Loop real-time 60 FPS: gerak, proyektil, hitbox, map 3 zona
│       ├── effects.rs         # Cooldown Q/W/E/R, Slow/Burn/Stun, AI Boss & Sesi Taktis
│       └── lib.rs             # Binding #[wasm_bindgen] (tick, cast_skill, verify_session)
├── server/                    # [RUST - NATIVE] Backend Axum + SQLite + Verifikator Server
│   └── src/
│       └── main.rs            # Auth Argon2id, sesi cookie, validasi & simpan progres game.db
├── migrations/                # Skema SQLite terpadu
│   └── 01_full_schema.sql
├── public/                    # [HYBRID FRONTEND] Canvas 2D + WebGL2 Post-FX + HUD DOTA
│   ├── index.html             # Login/Instant Demo, Viewport, Skill Bar Q/W/E/R, Toggle Shader FX
│   ├── renderer.js            # Canvas 2D: tileset, sprite .png, AoE cone/ring, & Vector Sight (Tab)
│   ├── webgl-fx.js            # WebGL2 Post-FX (~80 baris GLSL): Bloom, Dynamic Light, mat2 Ripple, Shockwave
│   ├── ui-sessions.js         # Mengatur input HUD, tuas Bifrost, HUD Mimir, SFX, & API save
│   └── sprites/               # Aset .png (Kratos, kapak terpisah, Draugr, Valkyrie, tile)
```

### Mengapa Arsitektur Hybrid (Canvas 2D + WebGL2 Post-FX) Bebas Overengineering?
1. **Satu Sumber Kebenaran di Rust:** Baik `game_wasm` maupun `server` sama-sama mengimpor modul matematika Rust (`#[path = "../../game_wasm/src/..."]` persis pola Starter 2, 4, dan 5) sehingga tidak ada duplikasi rumus antara klien dan server.
2. **Visual Sekelas WebGL Tanpa Boilerplate Raw WebGL:** Seluruh sprite `.png`, teks *floating damage*, dan hologram `Tab` *Mimir's Vector Sight* tetap digambar mudah di Canvas 2D (`renderer.js`), lalu diumpankan sebagai tekstur ke 1 *pass* shader WebGL2 (`webgl-fx.js`) untuk *dynamic point-lighting* api/es, *bloom* Bifrost, pembiasan ruang `mat2` di kubah **`E`**, serta gelombang kejut *shockwave* saat perisai Eigen Boss pecah. Dilengkapi tombol `Shader FX: ON/OFF` untuk *fallback* instan ke Canvas 2D murni.
3. **Nol Build-Tool JS:** Tidak ada Webpack/Vite/NPM yang rawan rusak; `axum` langsung menyajikan `public/` dan hasil `wasm-pack`.
4. **Snapshot Ringan:** Setiap *frame*, `game_wasm` mengembalikan posisi entitas, proyektil, *cooldown* `Q/W/E/R`, serta titik sumber cahaya/distorsi aktif untuk digambar `renderer.js` dan `webgl-fx.js`.

---

## 6. Skema SQLite Terpadu (`server/game.db`)

Menyimpan seluruh bukti praktikum dan fitur portofolio dalam satu basis data relasional (disertai *Guest Mode* di sisi klien yang tidak memerlukan login untuk pengunjung portofolio):
- `users`: `id`, `username`, `password_hash` (Argon2id).
- `player_saves`: `user_id`, `pos_x`, `pos_y`, `player_hp`, `spotted_count`, `collected_runes_mask`, `serpent_summoned` (status bangkitnya Jörmungandr & surutnya Danau Sembilan), `bridge_open`, `weapon_upgraded` (*Eitr Imbued*), `current_weather`, `eigen_shield_broken`, `boss_defeated`, `stage_intro_seen_mask` (kartu pembuka stage yang sudah dilihat), `best_clear_ms` (papan rekor *Hall of Valhalla*), `updated_at`.
- `session_logs`: mencatat riwayat penyelesaian maupun percobaan pada ketiga mekanik kalibrasi (`gjallarhorn_matrix`, `bifrost_basis`, `boss_eigen`) beserta nilai parameter matematikanya sebagai bukti persistensi SQLite saat server di-*restart*.

---

## 7. Pembagian Peran, Tenggat Masing-Masing Peran & Jadwal Integrasi Branch

### A. Tugas & Tenggat Peran 1 (Real-Time Arena, Physics & Hybrid WebGL Lead)
- **Topik Alin & File:** Topik 1, 2, 3 (`linalg.rs`, `basis.rs`, `arena.rs`, `renderer.js`, `webgl-fx.js`, `public/sprites/*`).
  1. **Maks 16 Des:** Setup kerangka `god-of-war-tubes/` & kontrak `RenderSnapshot` di `lib.rs` (`chore/init-scaffold`).
  2. **Maks 19 Des:** Modul `linalg.rs` & `basis.rs` lulus `cargo test` (`abhidal`).
  3. **Maks 23 Des:** Simulasi 60 FPS `arena.rs` untuk 4 Stage (`64x32`, termasuk surutnya air Danau Sembilan Jörmungandr), kapak lepas-tangan `Q`, kerucut `W` (*Wall-Slam*), kubah `E` (`abhidal`).
  4. **Maks 26 Des:** Canvas 2D `renderer.js`, aset sprite `.png`, dekorasi hidup 4 Stage, & hologram `Tab` *Vector Sight* (`abhidal`).
  5. **Maks 31 Des:** Shader WebGL2 `webgl-fx.js` (*bloom, lighting, ripple `mat2`, shockwave* + toggle `OFF`) (`abhidal`).
  6. **Maks 3 Jan:** Uji lintas GPU, polesan akhir dekorasi 4 Stage, & rekam demo portofolio (`release/v1.0-tubes`).

### B. Tugas & Tenggat Peran 2 (DOTA Effects, Boss Markov/Eigen & Rust Backend Lead)
- **Topik Alin & File:** Topik 4, 5, 6 (`markov.rs`, `matrix_small.rs`, `linear_eigen.rs`, `effects.rs`, `server/src/main.rs`, `migrations/`, `index.html`, `ui-sessions.js`).
  1. **Maks 16 Des:** Review kontrak `lib.rs` & skema data bersama Peran 1 (`chore/init-scaffold`).
  2. **Maks 18 Des:** Modul `markov.rs`, `matrix_small.rs`, & `linear_eigen.rs` lulus `cargo test` (`zidane`).
  3. **Maks 19 Des:** Mesin `effects.rs` (*cooldown* `Q/W/E/R`, *Slow/Burn/Stun*, cuaca, *Eitr Imbued*, AI Boss & *Eigen Aegis*) (`zidane`).
  4. **Maks 26 Des:** Server Axum + Argon2id + SQLite `game.db` + *Hall of Valhalla* leaderboard (`zidane`).
  5. **Maks 31 Des:** HUD DOTA `Q/W/E/R`, *1-Click Guest Mode*, pemicu Tanduk Gjallarhorn Jörmungandr, tuas Bifrost, *lock-on* Eigen `R`, SFX Web Audio, serta **Title Screen, Main Menu, Pause, Game Over, Victory, kartu pembuka stage, dan dialog dari `story.js` (Bagian 4A)** (`zidane`).
  6. **Maks 3 Jan:** Uji *restart* `server/game.db`, penulisan `README.md` & referensi hitungan laporan, serta paket `.zip` (`release/v1.0-tubes`).

### C. Jadwal Integrasi Branch ke `main`
- **Integrasi 0 (16 Des 2026):** Merge `chore/init-scaffold` -> `main`.
- **Integrasi 1 (20 Des 2026):** Merge `abhidal` + `zidane` -> `main` (Gate: `cargo test` 6 topik lulus).
- **Integrasi 2 (27 Des 2026):** Merge `abhidal` + `zidane` -> `main` (Gate: WASM + server SQLite & 4 Stage jalan).
- **Integrasi 3 (1 Jan 2027):** Merge `abhidal` + `zidane` -> `main` (Gate: WebGL2 + HUD DOTA + Guest Mode menyatu).
- **Integrasi 4 / Rilis Final (4 Jan 2027):** Merge `release/v1.0-tubes` -> `main` (`v1.0-final`). **Tanggal 5 - 9 Januari 2027: *Code Freeze* (fokus menyusun laporan akhir).**

---

## 8. Kriteria Keberhasilan (*Acceptance Criteria*)

1. `cargo test` di dalam `game_wasm/` meluluskan seluruh uji unit untuk keenam topik Aljabar Linear (Vektor, Dot Product, Basis $\mathbb{R}^2$, Rantai Markov, Matriks/SPL $2\times 2$, Transformasi Linear & Eigen $2\times 2$).
2. Pertarungan berjalan *real-time* mulus di browser: keempat skill `Q / W / E / R` memiliki efek visual bergaya DOTA, *cooldown* berfungsi, proyektil `Q` bisa dibelokkan medan matriks `E`, dan `W` membakar musuh di dalam sudut kerucut *dot product*.
3. Ketiga mekanik kalibrasi (Tanduk Gjallarhorn pemanggil Jörmungandr, Altar Jembatan Bifrost, dan *Eigen-Breaker* perisai Boss) menolak jawaban matematika yang salah dengan umpan balik jelas dan membuka progres permainan saat jawaban benar.
4. Seluruh progres (posisi, Batu Rune, status jembatan, status *upgrade* senjata, cuaca, log sesi matematika, kartu pembuka yang sudah dilihat, dan status kalahnya Valkyrie Queen) tersimpan di `server/game.db` dan pulih utuh setelah server Axum dimatikan lalu dinyalakan ulang.
5. Alur layar lengkap berfungsi (Title, Main Menu, Pause, Game Over, Victory), `Lanjutkan` memuat save yang benar, dan tiap stage menampilkan kartu pembuka dengan tujuan yang jelas sebelum dimainkan.
