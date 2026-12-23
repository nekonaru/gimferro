# Changelog

Semua perubahan penting pada proyek ini didokumentasikan di sini. Formatnya mengikuti
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), dan proyek ini memakai
[Semantic Versioning](https://semver.org/).

## v0.1.0

Rilis Rust pertama GimFerro: penulisan ulang GimDeks dengan Tauri 2 yang mempertahankan skema SQLite dan layout import serta export Koleksi_Game.xlsx yang sama.

## Fitur baru

- **Workspace Rust.** Aturan inti, lapisan data SQLite dan pengolahan Excel/CSV berada di crate terpisah yang bisa diuji sendiri.
- **Skema setara.** Database memakai 12 migrasi yang sama dengan GimDeks, jadi `gimdeks.db` lama bisa dipulihkan tanpa kehilangan data, dengan backup sebelum upgrade.
- **Import Excel.** Membaca layout Koleksi_Game.xlsx dari pola isi, dengan pratinjau storage, game, sheet yang dilewati, peringatan dan verifikasi Ringkasan.
- **Export Excel.** Menulis sheet yang sama kembali: sheet per storage dengan formula hidup, Ringkasan, Dikecualikan dan Game Dieliminasi, beserta nilai cache supaya file terbaca sebelum Excel menghitung ulang.
- **Import dan export CSV.** CSV UTF-8 dipisah titik koma dengan BOM, termasuk nama storage dan tag.
- **Aturan kapasitas.** Hanya game yang sudah ada atau direncanakan yang dihitung ke drive, sisa ruang mengikuti batas (atau kapasitas), dan drive dianggap melebihi batas hanya bila benar-benar di atasnya.
- **Manajer koleksi.** Pencarian, filter, urutan, pindah massal, ubah status massal, hapus massal, tag, favorit, rating, prioritas, target mingguan, deteksi duplikat dan pisah versi.
- **Launcher dan sesi.** Game dijalankan dari `.exe` tersimpan, sesi ditutup saat proses berhenti, dan total serta riwayat per game diperbarui.
- **Scan executable.** Menemukan file `.exe` di bawah sebuah folder dan menyarankan kecocokan untuk game tanpa path launch, hanya baca dan tidak pernah menjalankan program.
- **Manajer backup.** Membuat, menampilkan, memangkas dan memulihkan snapshot database; restore selalu membackup kondisi sekarang dulu.
- **Log aktivitas.** Edit dicatat dengan snapshot sebelum dan sesudah, dan entri mana pun bisa dibatalkan.
- **Laporan kesehatan dan statistik.** Menemukan storage melebihi batas, path hilang, game berukuran nol, duplikat dan backup lama, serta menampilkan total koleksi dan waktu main.
- **Antarmuka lima bagian.** Beranda, Koleksi, Storage, Data dan Pengaturan, dengan command palette Ctrl+K, tema gelap sebagai bawaan dan satu aksen hijau lime.
- **UI dua bahasa.** Bahasa Indonesia dan English, diingat antar sesi.
- **Tray dan single instance.** Opsi minimize ke tray dengan aksi buka, backup dan keluar, serta peluncuran kedua memfokuskan jendela yang sudah ada.
- **Mini player.** Jendela ringkas selalu di atas menampilkan sesi berjalan dengan durasi, pilihan acak dan peluncuran cepat.
- **Gabung duplikat.** Satu grup duplikat digabung ke keeper pilihan, menyatukan tag, sesi, catatan dan waktu main.
- **Saran HDD.** Game Belum Download diisi ke sisa ruang HDD, ukuran terbesar dulu, tanpa melewati batas drive.
- **Target mingguan.** Beranda melacak waktu main minggu ini terhadap target yang diatur.
- **Panduan pertama.** Sambutan singkat menampilkan langkah berikutnya dan tidak muncul lagi setelah ditutup.
- **Mode portable.** Folder `data` di samping executable menyimpan database, backup dan pengaturan bersama.
