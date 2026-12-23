export type StorageType = 'hdd_eksternal' | 'laptop_hdd' | 'laptop_ssd' | 'virtual';
export type GameStatus = 'belum_download' | 'sudah_ada' | 'dikecualikan' | 'dieliminasi';
export type Theme = 'dark' | 'light';
export type Language = 'id' | 'en';

export interface Storage {
  id: number;
  nama: string;
  tipe: StorageType;
  kapasitas_gb: number | null;
  batas_gb: number | null;
  urutan: number;
  grup: string | null;
  folder_path: string | null;
}

export interface Game {
  id: number;
  nama: string;
  versi: string | null;
  ukuran_gb: number;
  status: GameStatus;
  selesai_main: boolean;
  storage_id: number | null;
  asal_storage: string | null;
  alasan: string | null;
  catatan: string | null;
  urutan: number;
  dibuat_pada: string;
  path_exe: string | null;
  dimainkan_pada: string | null;
  jumlah_main: number;
  favorit: boolean;
  rating: number;
  prioritas: number;
  folder_path: string | null;
  total_detik: number;
  target_minutes: number;
}

export interface Tag {
  id: number;
  nama: string;
  color: string | null;
}

export interface StorageSummary {
  storage: Storage;
  game_count: number;
  total_gb: number;
  remaining_gb: number | null;
  progress: number | null;
  over_limit: boolean;
}

export interface AppSettings {
  theme: Theme;
  ui_language: Language;
  last_imported_path: string | null;
  backup_retention: number;
  minimize_to_tray: boolean;
  weekly_goal_minutes: number;
  font_scale_percent: number;
  high_contrast: boolean;
  session_reminder_minutes: number;
  dashboard_widget_order: string;
  recent_searches: string[];
  show_onboarding: boolean;
  window_width: number;
  window_height: number;
  is_maximized: boolean;
  last_page: number;
  low_space_threshold_gb: number;
  show_journey_card: boolean;
  show_chart_card: boolean;
}

export type GameSort =
  | 'urutan'
  | 'nama'
  | 'ukuran'
  | 'rating'
  | 'prioritas'
  | 'dimainkan'
  | 'ditambahkan'
  | 'total_detik';

export interface GameFilter {
  search?: string | null;
  status?: GameStatus | null;
  storage_id?: number | null;
  min_gb?: number | null;
  max_gb?: number | null;
  favorites_only?: boolean;
  sort?: GameSort;
  direction?: 'asc' | 'desc';
  limit?: number | null;
}

export interface RingkasanRow {
  label: string;
  storage_sheet: string | null;
  expected_count: number | null;
  expected_gb: number | null;
  actual_count: number;
  actual_gb: number;
}

export interface RingkasanComparison {
  rows: RingkasanRow[];
}

export interface StoragePreview {
  sheet_name: string;
  storage: Storage;
  game_count: number;
  total_gb: number;
}

export interface GamePreview {
  sheet_name: string;
  game: Game;
}

export interface ImportPreview {
  storages: StoragePreview[];
  games: GamePreview[];
  skipped_sheets: string[];
  warnings: string[];
  ringkasan: RingkasanComparison | null;
}

export type ImportMode = 'ganti_semua' | 'gabung';

export interface ImportResult {
  storages_added: number;
  games_added: number;
  games_skipped_as_duplicate: number;
  ringkasan: RingkasanComparison | null;
  backup_path: string | null;
}

export interface CsvGameRow {
  nama: string;
  versi: string | null;
  ukuran_gb: number;
  status: GameStatus;
  storage_name: string | null;
  tags: string[];
  selesai: boolean;
}

export interface CsvImportPreview {
  rows: CsvGameRow[];
  warnings: string[];
}

export interface SessionInfo {
  session_id: number;
  game_id: number;
  game_name: string;
  started_at: string;
  source: string;
}

export interface SessionRow {
  started_at: string;
  duration_seconds: number;
}

export interface RiwayatEntry {
  id: number;
  game_id: number;
  dari_storage_id: number | null;
  ke_storage_id: number | null;
  waktu: string;
}

export interface GameDetail {
  game: Game;
  tags: Tag[];
  sessions: SessionRow[];
  history: RiwayatEntry[];
}

export interface ActivityEntry {
  id: number;
  waktu: string;
  aksi: string;
  game_id: number | null;
  detail: string;
  before_json: string | null;
  after_json: string | null;
}

export interface CountRow {
  label: string;
  count: number;
}

export interface CollectionStats {
  total_games: number;
  total_size_gb: number;
  average_size_gb: number;
  completed: number;
  favorites: number;
  excluded: number;
  eliminated: number;
  total_play_seconds: number;
  week_play_seconds: number;
  by_status: CountRow[];
  by_storage: StorageSummary[];
  top_games: Game[];
}

export interface HealthFinding {
  key: string;
  severity: 'high' | 'warning' | 'info';
  title: string;
  detail: string;
  game_id: number | null;
  storage_id: number | null;
}

export interface ScanHit {
  path: string;
  file_name: string;
  size_bytes: number;
  matched_game_id: number | null;
  matched_game_name: string | null;
  score: number;
}

export interface BackupInfo {
  path: string;
  file_name: string;
  size_bytes: number;
  modified: string | null;
}

export interface Bootstrap {
  settings: AppSettings;
  storages: Storage[];
  summaries: StorageSummary[];
  sessions: SessionInfo[];
  version: string;
  data_root: string;
}

export interface HddSuggestionGame {
  game_id: number;
  game_name: string;
  size_gb: number;
}

export interface HddSuggestionBin {
  storage_id: number;
  storage_name: string;
  limit_gb: number;
  base_gb: number;
  planned_gb: number;
  total_gb: number;
  games: HddSuggestionGame[];
}

export interface HddSuggestion {
  bins: HddSuggestionBin[];
  unplaced: HddSuggestionGame[];
}
