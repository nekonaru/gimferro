<div align="center">
  <img src="assets/brand/gimferro-mark.png" width="120" alt="Logo GimFerro" />
  <h1>GimFerro: Manajer Koleksi Game Offline</h1>
  <p><b>Kelola koleksi game di semua drive dengan total kapasitas otomatis, batas storage, sesi main,<br/>
  dan import serta export Excel sekali klik. Sepenuhnya offline.</b></p>

  <a href="https://github.com/nekonaru/gimferro/releases"><img src="https://img.shields.io/github/v/release/nekonaru/gimferro?style=flat-square&color=blue" alt="Release" /></a>
  <a href="https://github.com/nekonaru/gimferro/actions/workflows/ci.yml"><img src="https://github.com/nekonaru/gimferro/actions/workflows/ci.yml/badge.svg" alt="CI" /></a>
  <img src="https://img.shields.io/badge/Tauri-2-24C8DB?style=flat-square&logo=tauri&logoColor=white" alt="Tauri" />
  <img src="https://img.shields.io/badge/Platform-Windows%2010%20%7C%2011-0078D6?style=flat-square&logo=windows&logoColor=white" alt="Platform" />
  <img src="https://img.shields.io/badge/License-MIT-green?style=flat-square" alt="Lisensi" />
  <img src="https://img.shields.io/badge/Status-Active-brightgreen?style=flat-square" alt="Status" />
</div>

<br />

[English](README.md) | **Bahasa Indonesia**

> [!NOTE]
> GimFerro sepenuhnya offline. Koleksimu tersimpan di file SQLite lokal, dan file yang dibaca hanyalah file yang kamu pilih sendiri: Koleksi_Game.xlsx, backup database, atau executable game.

---

## Daftar Isi

- [Tentang](#tentang)
- [Fitur](#fitur)
- [Kebutuhan](#kebutuhan)
- [Instalasi](#instalasi)
- [Penggunaan](#penggunaan)
- [Bahasa Tampilan](#bahasa-tampilan)
- [Sumber Data](#sumber-data)
- [Struktur Proyek](#struktur-proyek)
- [Pengembangan](#pengembangan)
- [Pengujian](#pengujian)
- [Keamanan](#keamanan)
- [Integrasi Berkelanjutan](#integrasi-berkelanjutan)
- [FAQ](#faq)
- [Penulis](#penulis)
- [Lisensi](#lisensi)

---

## Tentang

**GimFerro** mengelola koleksi game yang tersebar di HDD eksternal, drive laptop dan SSD, lalu menghitung ulang semua totalnya secara otomatis. File Koleksi_Game.xlsx bisa diimport sekali klik dengan pratinjau lengkap, dan diexport kembali dengan layout yang sama beserta formula hidup. Ini adalah penulisan ulang GimDeks (C#) dengan Rust yang memakai skema SQLite yang sama, jadi database GimDeks lama bisa dipulihkan tanpa kehilangan data.

> _"Rak game-mu, tanpa spreadsheet."_

---

## Fitur

### Import dan export

| Fitur | Deskripsi |
|-------|-----------|
| **Import Excel sekali klik** | Membaca layout Koleksi_Game.xlsx (semua sheet, desimal titik atau koma) dengan pratinjau sebelum data disimpan. |
| **Pratinjau import** | Menampilkan storage, game, sheet yang dilewati dan peringatan terlebih dahulu. |
| **Dua mode import** | `Gabung` menambah yang baru dan melewati duplikat; `Ganti Semua` mengganti semuanya setelah backup otomatis. |
| **Verifikasi Ringkasan** | Jumlah game dan total GB per storage dibandingkan dengan sheet Ringkasan bila nilai cache-nya tersedia. |
| **Export Excel** | Menulis layout yang sama: satu sheet per storage dengan formula ringkasan hidup, plus Ringkasan, Dikecualikan dan Game Dieliminasi. |
| **Import dan export CSV** | CSV UTF-8 dipisah titik koma dengan BOM, termasuk nama storage dan tag. |
| **Diuji roundtrip** | Export lalu import lagi menghasilkan koleksi yang sama; ditutup oleh test otomatis. |
| **Penjaga dekompresi** | Menolak workbook yang terlalu besar (file 50 MB, hasil ekstrak 256 MB) sebelum di-unzip. |

### Mengelola koleksi

| Fitur | Deskripsi |
|-------|-----------|
| **Dashboard** | Satu kartu per storage: jumlah game yang dihitung, GB terpakai, sisa ruang, progress bar dan badge melebihi batas. |
| **Saran HDD** | Mengisi sisa ruang HDD dengan game Belum Download, ukuran terbesar dulu, tanpa melewati batas drive. |
| **Daftar game** | Tabel dengan pencarian, filter (status, storage, ukuran), pengurutan dan pilihan massal. |
| **Aksi massal** | Pindahkan antar storage, ubah status, atau hapus banyak game sekaligus. |
| **Editor game** | Nama, versi, ukuran, status, storage, catatan, alasan, asal, rating, prioritas, target mingguan, favorit dan tanda selesai. |
| **Tag** | Tag dipisah koma per game, dengan warna yang diatur dari tab Tag. |
| **Deteksi dan gabung duplikat** | Menemukan game yang hampir sama (mengabaikan huruf besar-kecil, tanda baca dan token versi) lalu menggabungkan satu grup ke keeper pilihan, menyatukan tag, sesi, catatan dan waktu main. |
| **Pisah versi** | Satu aksi memindahkan versi di akhir nama seperti `v1.7` ke kolom Versi. |
| **Dikecualikan dan dieliminasi** | Status khusus untuk game online, mobile atau gratis dan untuk game yang dihapus; keduanya tidak dihitung ke kapasitas. |
| **Favorit dan rating** | Tandai favorit, beri rating 0 sampai 5, atur prioritas, lalu urutkan atau filter berdasarkan itu. |

### Bermain dan pelacakan

| Fitur | Deskripsi |
|-------|-----------|
| **Peluncur lokal** | Menyimpan `.exe` game dan menjalankannya dari daftar atau editor. |
| **Sesi main** | Peluncuran memulai sesi yang dilacak; sesi ditutup otomatis saat proses berhenti dan total per game diperbarui. |
| **Sesi aktif** | Game yang sedang berjalan tampil di beranda dengan tombol stop. |
| **Mini player** | Jendela ringkas selalu di atas dengan sesi berjalan, pilihan acak dan peluncuran cepat. |
| **Target mingguan** | Beranda melacak menit bermain minggu ini terhadap target yang kamu atur. |
| **Riwayat sesi** | Durasi tiap sesi dan total waktu main tampil di editor game. |
| **Scan game terpasang** | Memindai folder untuk file `.exe` dan menyarankan kecocokan untuk game yang belum punya path launch. Hanya membaca file dan tidak pernah menjalankannya. |

### Keamanan data dan perawatan

| Fitur | Deskripsi |
|-------|-----------|
| **Manajer backup** | Membuat, menampilkan, memangkas dan memulihkan snapshot database; restore selalu membackup kondisi sekarang dulu. |
| **Backup otomatis** | Setiap import Excel atau CSV dan setiap restore membuat backup sebelum menyentuh data. |
| **Log aktivitas** | Setiap edit dicatat, dan entri yang punya snapshot bisa dibatalkan. |
| **Laporan kesehatan** | Menemukan storage melebihi batas, executable atau folder yang hilang, game berukuran nol, duplikat dan backup lama, serta bisa mengabaikan temuan yang diketahui. |
| **Statistik** | Total koleksi, ukuran rata-rata, jumlah per status, game terbesar, serta total dan waktu main mingguan. |
| **Dukungan database lama** | Skemanya adalah 12 migrasi yang sama dengan GimDeks, jadi `gimdeks.db` lama bisa dipulihkan ke GimFerro. |
| **Mode portable** | Letakkan folder `data` di samping executable dan database, backup serta pengaturan ikut berpindah. |

### Tampilan dan bahasa

| Fitur | Deskripsi |
|-------|-----------|
| **Navigasi lima bagian** | Beranda, Koleksi, Storage, Data dan Pengaturan, dengan duplikat, tag, kesehatan dan aktivitas sebagai tab di dalamnya. |
| **Command palette** | `Ctrl+K` mencari perintah dan game; `Ctrl+1` sampai `Ctrl+5` berpindah bagian. |
| **Tema gelap dan terang** | Gelap sebagai bawaan, permukaan rata dan satu aksen hijau lime, bisa diganti di Pengaturan. |
| **UI dua bahasa** | Bahasa Indonesia (bawaan) dan English, diingat antar sesi. |
| **Panduan pertama** | Sambutan singkat berisi langkah berikutnya, bisa ditutup dan diingat. |
| **System tray** | Opsi minimize ke tray, dengan menu tray untuk membuka aplikasi, backup database atau keluar. |

---

## Kebutuhan

### Untuk menjalankan (hasil build)

| Dependensi | Versi Minimum | Catatan |
|------------|---------------|---------|
| **Windows** | 10 versi 1809 atau lebih baru, atau Windows 11 | x64 |
| **WebView2 Runtime** | Evergreen | Biasanya sudah terpasang di Windows 10 dan 11 |
| **Koleksi_Game.xlsx** | File apa pun dengan layout asli | Hanya perlu saat import |

> [!TIP]
> Kalau hanya ingin memakai aplikasinya, kamu tidak perlu Rust atau Node.js. Download installer dari halaman [Releases](https://github.com/nekonaru/gimferro/releases) setelah rilis pertama tersedia.

### Belum pernah memakai terminal? Mulai di sini

<details>
<summary><b>Cara membuka terminal di Windows</b></summary>

1. Tekan tombol **Windows**, ketik `PowerShell`, lalu tekan **Enter**
2. Jendela biru terbuka. Di situ kamu mengetik perintah
3. Setiap perintah `cargo ...`, `npm ...` atau `git ...` di panduan ini diketik di sana, lalu tekan **Enter**

</details>

### Untuk build dari source

| Dependensi | Versi Minimum | Catatan |
|------------|---------------|---------|
| **Windows** | 10/11 | Dibutuhkan untuk build dan menjalankan |
| **Rust** | 1.85 | Workspace memakai edition 2024 |
| **Node.js** | 22 | Membangun antarmuka Svelte |
| **Git** | 2.x | Untuk clone repo |

---

## Instalasi

### Opsi A: Download installer (paling mudah)

1. Buka halaman [Releases](https://github.com/nekonaru/gimferro/releases)
2. Download installer Windows dari rilis terbaru
3. Jalankan dan ikuti petunjuknya
4. Datamu tersimpan di `%LOCALAPPDATA%\GimFerro`

> [!IMPORTANT]
> Belum ada rilis yang dipublikasikan. Sampai rilis pertama ada, gunakan Opsi B. Installer nanti tidak ditandatangani, jadi Windows SmartScreen bisa memberi peringatan; source-nya publik dan kamu bisa build sendiri.

### Opsi B: Build dari source (untuk pengembangan / membaca atau mengubah kode)

#### 1. Ambil kode proyek

<details>
<summary><b>Saya sudah punya Git</b></summary>

```bash
git clone https://github.com/nekonaru/gimferro.git
cd gimferro
```

</details>

<details>
<summary><b>Saya belum punya Git</b></summary>

1. Buka https://github.com/nekonaru/gimferro di browser
2. Klik tombol hijau **`Code`**, pilih **`Download ZIP`**
3. Ekstrak ZIP dan buka foldernya di terminal

</details>

#### 2. Pasang dependensi dan verifikasi

```bash
npm --prefix ui install
cargo test
```

> [!IMPORTANT]
> `cargo test` harus lulus tanpa kegagalan sebelum kamu build.

#### 3. Build dan jalankan

```bash
npm --prefix ui run build
cargo run -p gimferro
```

Untuk pengembangan dengan live reload, jalankan Tauri CLI dari paket UI:

```bash
npm --prefix ui exec tauri -- dev
```

Untuk membangun installer Windows:

```bash
npm --prefix ui exec tauri -- build
```

Hasil build optimal ada di `target/release/gimferro.exe`, dan installer di `target/release/bundle/nsis/`.

---

## Penggunaan

### Pertama kali dibuka

1. Jalankan GimFerro. Beranda masih kosong.
2. Buka **Data**, lalu tab **Import**.
3. Klik **Pilih file...** dan pilih `Koleksi_Game.xlsx`.
4. Periksa pratinjau: storage, game, sheet yang dilewati dan baris perbandingan Ringkasan.
5. Pilih **Gabung** (pertahankan game lama, lewati duplikat) atau **Ganti semua** (ganti koleksi).
6. Klik **Import sekarang**. Backup dibuat otomatis terlebih dahulu.
7. Kembali ke **Beranda** untuk melihat semua storage dan kapasitasnya.

> [!NOTE]
> Import tidak pernah mengubah file Excel-mu. Export menulis file baru di lokasi yang kamu pilih.

### Pemakaian sehari-hari

- **Beranda**: kapasitas tiap drive, total koleksi, sesi aktif dan pilihan acak.
- **Koleksi**: cari, filter, urutkan, tambah, edit, pindahkan massal atau hapus. Klik dua kali baris untuk mengedit.
- **Storage**: tambah drive, atur kapasitas dan batas, lihat ruang terpakai dan sisa.
- **Data**: import, export, backup, log aktivitas dan laporan kesehatan.
- **Pengaturan**: bahasa, tema, perilaku tray, retensi backup dan skala font.
- Tekan `Ctrl+K` di mana saja untuk mencari game atau perintah.

---

## Bahasa Tampilan

UI tersedia dalam **Bahasa Indonesia** (bawaan) dan **English**.

1. Buka **Pengaturan**
2. Di bagian **Bahasa**, pilih **Bahasa Indonesia** atau **English**
3. Pilihan diingat antar sesi

---

## Sumber Data

| Keperluan | Sumber |
|-----------|--------|
| Data koleksi game | `Koleksi_Game.xlsx` milikmu (file lokal, diimport sendiri) |
| State aplikasi | Database SQLite di `%LOCALAPPDATA%\GimFerro\gimferro.db` |
| Backup | `%LOCALAPPDATA%\GimFerro\backups\` |
| Pengaturan | `%LOCALAPPDATA%\GimFerro\settings.json` |

> [!NOTE]
> GimFerro tidak melakukan permintaan jaringan: tanpa akun, tanpa telemetry, tanpa download cover. Dalam mode portable, file yang sama ada di folder `data` di samping executable.

---

## Struktur Proyek

```
gimferro/
├── crates/
│   ├── core/                     # model dan aturan bersama (kapasitas, nama, angka)
│   ├── data/                     # skema SQLite, repository, backup, pengaturan
│   └── excel/                    # import dan export Excel serta CSV
├── src-tauri/
│   ├── icons/                    # ikon aplikasi dari brand mark
│   ├── capabilities/             # izin Tauri
│   ├── src/
│   │   ├── commands/             # game, storage, import/export, launcher
│   │   ├── state.rs              # state aplikasi bersama
│   │   └── lib.rs                # setup, tray, perilaku jendela
│   └── tauri.conf.json
├── ui/
│   ├── src/
│   │   ├── lib/
│   │   │   ├── components/       # modal, editor, palette, ikon
│   │   │   ├── pages/            # Beranda, Koleksi, Storage, Data, Pengaturan
│   │   │   ├── api.ts            # pembungkus perintah bertipe
│   │   │   ├── i18n.ts           # string Indonesia dan English
│   │   │   └── types.ts          # bentuk data bersama
│   │   ├── app.css               # token desain
│   │   └── App.svelte
│   └── package.json
├── assets/brand/                 # master logo dan mark untuk README
├── .github/workflows/            # CI dan rilis
├── Cargo.toml
├── CHANGELOG.md
├── README.md                     # dokumentasi utama (English)
└── README.id.md                  # dokumentasi (Bahasa Indonesia)
```

---

## Pengembangan

### Menambah string yang tampil ke pengguna

1. Tambahkan key ke kedua kamus di `ui/src/lib/i18n.ts`
2. Pakai sebagai `{$t('key.kamu')}` di komponen Svelte
3. Jalankan `npm --prefix ui run check`

### Mengubah skema database

1. Tambahkan migrasi baru di `crates/data/src/migrations.rs`; jangan pernah mengubah yang lama
2. `PRAGMA user_version` naik otomatis saat migrasi dijalankan
3. Tambahkan test di repository yang terdampak

### Mengubah layout Excel

1. Pertahankan aturan baca berdasarkan pola: importer mendeteksi kolom dari teks header, bukan posisi
2. Jalankan test roundtrip di `crates/excel/tests/roundtrip.rs`
3. Bandingkan dengan workbook asli memakai `cargo run -p gimferro-excel --example inspect -- "Koleksi Game.xlsx"`

> [!WARNING]
> `target/`, `ui/dist/` dan `ui/node_modules/` adalah hasil generate. Jangan diedit atau di-commit.

---

## Pengujian

Verifikasi sebelum setiap push, semua harus bersih:

```bash
cargo test
npm --prefix ui run check
npm --prefix ui run build
```

| Pemeriksaan | Syarat |
|-------------|--------|
| `cargo test` | Seluruh suite workspace lulus |
| `cargo clippy` | Nol peringatan |
| `npm --prefix ui run check` | Nol error TypeScript atau Svelte |
| `npm --prefix ui run build` | Build tanpa error |

Format Rust dijaga dengan `cargo fmt --check`. UI tidak punya linter sendiri; `svelte-check` adalah gerbangnya.

---

## Keamanan

GimFerro offline secara bawaan: tidak ada permintaan jaringan, akun atau telemetry. Koleksi tersimpan di satu file SQLite di `%LOCALAPPDATA%\GimFerro`, setiap import dan restore didahului backup otomatis, dan launcher hanya menjalankan path executable yang kamu atur sendiri setelah file-nya dicek ada. Import Excel dibatasi file 50 MB dan anggaran dekompresi 256 MB, jadi workbook berbahaya tidak bisa mengembang tanpa batas. Dependensi hanya dari crates.io dan npm serta dikunci oleh `Cargo.lock` dan `package-lock.json`. Installer tidak ditandatangani; pastikan sumber download atau build sendiri dengan Opsi B.

> [!NOTE]
> Untuk melaporkan celah keamanan secara privat, gunakan jalur di [`SECURITY.md`](SECURITY.md).

---

## Integrasi Berkelanjutan

| Workflow | Tujuan |
|----------|--------|
| `.github/workflows/ci.yml` | Cek format, Clippy, test workspace, type check UI dan build UI di setiap push dan pull request |
| `.github/workflows/release.yml` | Pada tag `v*`: build installer Windows dan lampirkan ke GitHub release |

---

## FAQ

<details><summary><b>Di mana dataku tersimpan?</b></summary>

```
%LOCALAPPDATA%\GimFerro\gimferro.db
%LOCALAPPDATA%\GimFerro\settings.json
%LOCALAPPDATA%\GimFerro\backups\
```

Salin seluruh foldernya untuk memindahkan semuanya ke PC lain.

</details>

<details><summary><b>Apakah file Excel-ku akan rusak?</b></summary>

Tidak. Import hanya membaca, dan export menulis file baru di lokasi yang kamu pilih. File aslimu tidak pernah diubah.

</details>

<details><summary><b>Bisakah import Koleksi_Game.xlsx yang sudah ada?</b></summary>

Bisa. Pakai layout aslinya. Importer mendeteksi sheet dari isinya dan menampilkan apa pun yang dilewati di pratinjau.

</details>

<details><summary><b>Bisakah memindahkan data GimDeks lama?</b></summary>

Bisa. GimFerro memakai skema database yang sama. Buka **Data**, lalu **Backup**, dan pulihkan `gimdeks.db` lama; database sekarang dibackup terlebih dahulu.

</details>

<details><summary><b>Angka tampil 32,2 di layar tapi 32.2 di file. Itu bug?</b></summary>

Bukan. Layar mengikuti bahasa UI aktif, sedangkan database dan file hasil export tetap invariant. Importer membaca kedua gaya desimal.

</details>

<details><summary><b>Apakah butuh internet?</b></summary>

Tidak. GimFerro bekerja sepenuhnya offline dan tidak melakukan permintaan jaringan.

</details>

<details><summary><b>Apakah ini pengganti lengkap GimDeks?</b></summary>

Belum. Fitur koleksi, kapasitas, Excel dan CSV, launcher, sesi, backup, kesehatan dan aktivitas sudah ada. Fitur tambahan seperti cover art, aturan otomasi dan mod manager masih diporting, dan aplikasi C# tetap tersedia sementara itu.

</details>

<details><summary><b>Apakah GimFerro ada di Windows Store?</b></summary>

Belum. Download installer dari GitHub Releases.

</details>

---

## Penulis

<div align="center">

| [![Nicolas Dwi Dharma](https://github.com/nekonaru.png?size=100)](https://github.com/nekonaru) |
|:---:|
| **Nicolas Dwi Dharma** |
| [github.com/nekonaru](https://github.com/nekonaru) |

</div>

---

## Lisensi

Didistribusikan dengan **MIT License**. Lihat [`LICENSE`](LICENSE) untuk informasi lebih lanjut.
