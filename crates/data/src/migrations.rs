/// Schema migrations, in order, tracked by `PRAGMA user_version`.
///
/// These are the exact 12 migrations of the original GimDeks database.
/// Never edit an existing entry: append a new one instead.
pub const MIGRATIONS: &[&str] = &[
    // 1: initial schema (storage, game, riwayat)
    r#"
    CREATE TABLE storage (
      id INTEGER PRIMARY KEY AUTOINCREMENT,
      nama TEXT NOT NULL UNIQUE,
      tipe TEXT NOT NULL,
      kapasitas_gb REAL,
      batas_gb REAL,
      urutan INTEGER NOT NULL DEFAULT 0
    );

    CREATE TABLE game (
      id INTEGER PRIMARY KEY AUTOINCREMENT,
      nama TEXT NOT NULL,
      versi TEXT,
      ukuran_gb REAL NOT NULL DEFAULT 0,
      status TEXT NOT NULL,
      storage_id INTEGER REFERENCES storage(id),
      asal_storage TEXT,
      alasan TEXT,
      catatan TEXT,
      urutan INTEGER NOT NULL DEFAULT 0,
      dibuat_pada TEXT NOT NULL DEFAULT (datetime('now'))
    );

    CREATE INDEX ix_game_storage ON game(storage_id);
    CREATE INDEX ix_game_status ON game(status);
    CREATE INDEX ix_game_nama_norm ON game(lower(nama));

    CREATE TABLE riwayat (
      id INTEGER PRIMARY KEY AUTOINCREMENT,
      game_id INTEGER NOT NULL REFERENCES game(id) ON DELETE CASCADE,
      dari_storage_id INTEGER REFERENCES storage(id),
      ke_storage_id INTEGER REFERENCES storage(id),
      waktu TEXT NOT NULL DEFAULT (datetime('now'))
    );

    CREATE INDEX ix_riwayat_game ON riwayat(game_id);
    "#,
    // 2: per-game completion flag and tags
    r#"
    ALTER TABLE game ADD COLUMN selesai INTEGER NOT NULL DEFAULT 0;

    CREATE TABLE tag (
      id INTEGER PRIMARY KEY AUTOINCREMENT,
      nama TEXT NOT NULL UNIQUE
    );

    CREATE TABLE game_tag (
      game_id INTEGER NOT NULL REFERENCES game(id) ON DELETE CASCADE,
      tag_id INTEGER NOT NULL REFERENCES tag(id) ON DELETE CASCADE,
      PRIMARY KEY (game_id, tag_id)
    );

    CREATE INDEX ix_game_tag_tag ON game_tag(tag_id);

    CREATE TABLE drive_link (
      storage_id INTEGER PRIMARY KEY REFERENCES storage(id) ON DELETE CASCADE,
      drive_letter TEXT
    );
    "#,
    // 3: local launch path and play log
    r#"
    ALTER TABLE game ADD COLUMN path_exe TEXT;
    ALTER TABLE game ADD COLUMN dimainkan_pada TEXT;
    ALTER TABLE game ADD COLUMN jumlah_main INTEGER NOT NULL DEFAULT 0;
    "#,
    // 4: favorites, rating, sessions, notes, gallery, presets, history, snapshots
    r#"
    ALTER TABLE game ADD COLUMN favorit INTEGER NOT NULL DEFAULT 0;
    ALTER TABLE game ADD COLUMN rating INTEGER NOT NULL DEFAULT 0;
    ALTER TABLE game ADD COLUMN prioritas INTEGER NOT NULL DEFAULT 0;
    ALTER TABLE game ADD COLUMN folder_path TEXT;
    ALTER TABLE game ADD COLUMN total_detik INTEGER NOT NULL DEFAULT 0;

    CREATE TABLE sesi_main (
      id INTEGER PRIMARY KEY AUTOINCREMENT,
      game_id INTEGER NOT NULL REFERENCES game(id) ON DELETE CASCADE,
      mulai TEXT NOT NULL,
      selesai TEXT,
      durasi_detik INTEGER NOT NULL DEFAULT 0,
      sumber TEXT NOT NULL DEFAULT 'launcher'
    );
    CREATE INDEX ix_sesi_main_game ON sesi_main(game_id);
    CREATE INDEX ix_sesi_main_mulai ON sesi_main(mulai);

    CREATE TABLE catatan_game (
      id INTEGER PRIMARY KEY AUTOINCREMENT,
      game_id INTEGER NOT NULL REFERENCES game(id) ON DELETE CASCADE,
      isi TEXT NOT NULL,
      dibuat_pada TEXT NOT NULL DEFAULT (datetime('now'))
    );
    CREATE INDEX ix_catatan_game_game ON catatan_game(game_id);

    CREATE TABLE gambar_game (
      id INTEGER PRIMARY KEY AUTOINCREMENT,
      game_id INTEGER NOT NULL REFERENCES game(id) ON DELETE CASCADE,
      nama_file TEXT NOT NULL,
      urutan INTEGER NOT NULL DEFAULT 0
    );
    CREATE INDEX ix_gambar_game_game ON gambar_game(game_id);

    CREATE TABLE preset_filter (
      id INTEGER PRIMARY KEY AUTOINCREMENT,
      nama TEXT NOT NULL UNIQUE,
      definisi_json TEXT NOT NULL
    );

    CREATE TABLE histori_import (
      id INTEGER PRIMARY KEY AUTOINCREMENT,
      path TEXT NOT NULL,
      mode TEXT NOT NULL,
      hasil_json TEXT NOT NULL,
      waktu TEXT NOT NULL DEFAULT (datetime('now'))
    );

    CREATE TABLE snapshot_kapasitas (
      id INTEGER PRIMARY KEY AUTOINCREMENT,
      storage_id INTEGER NOT NULL REFERENCES storage(id) ON DELETE CASCADE,
      tanggal TEXT NOT NULL,
      jumlah_game INTEGER NOT NULL,
      total_gb REAL NOT NULL
    );
    CREATE INDEX ix_snapshot_storage_tanggal ON snapshot_kapasitas(storage_id, tanggal);
    "#,
    // 5: storage group label
    r#"
    ALTER TABLE storage ADD COLUMN grup TEXT;
    "#,
    // 6: history lookup indexes
    r#"
    CREATE INDEX ix_riwayat_dari ON riwayat(dari_storage_id);
    CREATE INDEX ix_riwayat_ke ON riwayat(ke_storage_id);
    "#,
    // 7: activity log, launch profiles and custom fields
    r#"
    CREATE TABLE aktivitas (
      id INTEGER PRIMARY KEY AUTOINCREMENT,
      waktu TEXT NOT NULL DEFAULT (datetime('now')),
      aksi TEXT NOT NULL,
      game_id INTEGER REFERENCES game(id) ON DELETE SET NULL,
      detail TEXT NOT NULL DEFAULT ''
    );
    CREATE INDEX ix_aktivitas_waktu ON aktivitas(waktu);
    CREATE INDEX ix_aktivitas_game ON aktivitas(game_id);

    CREATE TABLE profil_luncur (
      id INTEGER PRIMARY KEY AUTOINCREMENT,
      game_id INTEGER NOT NULL REFERENCES game(id) ON DELETE CASCADE,
      nama TEXT NOT NULL,
      path_exe TEXT NOT NULL,
      argumen TEXT,
      urutan INTEGER NOT NULL DEFAULT 0
    );
    CREATE INDEX ix_profil_luncur_game ON profil_luncur(game_id);

    CREATE TABLE field_kustom (
      id INTEGER PRIMARY KEY AUTOINCREMENT,
      nama TEXT NOT NULL UNIQUE,
      tipe TEXT NOT NULL,
      urutan INTEGER NOT NULL DEFAULT 0
    );

    CREATE TABLE nilai_field (
      game_id INTEGER NOT NULL REFERENCES game(id) ON DELETE CASCADE,
      field_id INTEGER NOT NULL REFERENCES field_kustom(id) ON DELETE CASCADE,
      nilai TEXT,
      PRIMARY KEY (game_id, field_id)
    );
    "#,
    // 8: automation rules, save folders and mods
    r#"
    CREATE TABLE aturan_otomatis (
      id INTEGER PRIMARY KEY AUTOINCREMENT,
      nama TEXT NOT NULL,
      field TEXT NOT NULL,
      operator TEXT NOT NULL,
      nilai TEXT NOT NULL,
      aksi TEXT NOT NULL,
      argumen TEXT,
      aktif INTEGER NOT NULL DEFAULT 1,
      urutan INTEGER NOT NULL DEFAULT 0
    );

    CREATE TABLE save_game (
      id INTEGER PRIMARY KEY AUTOINCREMENT,
      game_id INTEGER NOT NULL REFERENCES game(id) ON DELETE CASCADE,
      path TEXT NOT NULL,
      dibuat_pada TEXT NOT NULL DEFAULT (datetime('now'))
    );
    CREATE INDEX ix_save_game_game ON save_game(game_id);

    CREATE TABLE mod_game (
      id INTEGER PRIMARY KEY AUTOINCREMENT,
      game_id INTEGER NOT NULL REFERENCES game(id) ON DELETE CASCADE,
      nama TEXT NOT NULL,
      path TEXT NOT NULL,
      aktif INTEGER NOT NULL DEFAULT 0,
      catatan TEXT
    );
    CREATE INDEX ix_mod_game_game ON mod_game(game_id);
    "#,
    // 9: ignored health findings, duplicate exceptions and backup notes
    r#"
    CREATE TABLE health_ignore (
      item_key TEXT PRIMARY KEY,
      alasan TEXT,
      dibuat_pada TEXT NOT NULL DEFAULT (datetime('now'))
    );

    CREATE TABLE duplicate_exception (
      game_a INTEGER NOT NULL REFERENCES game(id) ON DELETE CASCADE,
      game_b INTEGER NOT NULL REFERENCES game(id) ON DELETE CASCADE,
      PRIMARY KEY (game_a, game_b)
    );

    CREATE TABLE backup_meta (
      path TEXT PRIMARY KEY,
      jenis TEXT NOT NULL DEFAULT 'manual',
      catatan TEXT
    );
    "#,
    // 10: storage folder and tag color
    r#"
    ALTER TABLE storage ADD COLUMN folder_path TEXT;
    ALTER TABLE tag ADD COLUMN color TEXT;
    "#,
    // 11: per-game weekly play target in minutes
    r#"
    ALTER TABLE game ADD COLUMN target_minutes INTEGER NOT NULL DEFAULT 0;
    "#,
    // 12: activity before/after snapshots for edit undo
    r#"
    ALTER TABLE aktivitas ADD COLUMN before_json TEXT;
    ALTER TABLE aktivitas ADD COLUMN after_json TEXT;
    "#,
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn twelve_migrations_like_the_original_database() {
        assert_eq!(MIGRATIONS.len(), 12);
    }
}
