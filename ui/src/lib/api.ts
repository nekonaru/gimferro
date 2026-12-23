import { invoke } from '@tauri-apps/api/core';
import type {
  ActivityEntry,
  AppSettings,
  BackupInfo,
  Bootstrap,
  CollectionStats,
  CsvImportPreview,
  Game,
  GameDetail,
  GameFilter,
  GameStatus,
  HddSuggestion,
  HealthFinding,
  ImportMode,
  ImportPreview,
  ImportResult,
  ScanHit,
  SessionInfo,
  Storage,
  StorageSummary,
  Tag,
} from './types';

// Command argument names are camelCase on the JS side, snake_case in Rust.
// Struct fields (Game, Storage, filter) keep their snake_case shape.
export const api = {
  bootstrap: () => invoke<Bootstrap>('bootstrap'),

  listGames: (filter: GameFilter) => invoke<Game[]>('list_games', { filter }),
  getGame: (id: number) => invoke<Game | null>('get_game', { id }),
  gameDetail: (id: number) => invoke<GameDetail>('game_detail', { id }),
  createGame: (game: Game) => invoke<Game>('create_game', { game }),
  updateGame: (game: Game) => invoke<Game>('update_game', { game }),
  deleteGames: (ids: number[]) => invoke<number>('delete_games', { ids }),
  moveGames: (ids: number[], target: number | null) =>
    invoke<number>('move_games', { ids, target }),
  setStatus: (ids: number[], status: GameStatus) =>
    invoke<number>('set_status', { ids, status }),
  setFavorite: (id: number, favorite: boolean) =>
    invoke<void>('set_favorite', { id, favorite }),
  setGamePath: (id: number, path: string) => invoke<Game>('set_game_path', { id, path }),
  splitVersion: (id: number) => invoke<Game>('split_version', { id }),
  setGameTags: (id: number, tags: string[]) => invoke<Tag[]>('set_game_tags', { id, tags }),
  duplicateGroups: () => invoke<Game[][]>('duplicate_groups'),
  mergeGames: (keeperId: number, otherIds: number[]) =>
    invoke<Game>('merge_games', { keeperId, otherIds }),
  listActivity: (limit: number) => invoke<ActivityEntry[]>('list_activity', { limit }),
  undoActivity: (id: number) => invoke<Game>('undo_activity', { id }),

  listStorages: () => invoke<Storage[]>('list_storages'),
  storageSummaries: () => invoke<StorageSummary[]>('storage_summaries'),
  saveStorage: (storage: Storage) => invoke<Storage>('save_storage', { storage }),
  deleteStorage: (id: number) => invoke<void>('delete_storage', { id }),

  listTags: () => invoke<Tag[]>('list_tags'),
  setTagColor: (id: number, color: string | null) =>
    invoke<void>('set_tag_color', { id, color }),
  renameTag: (id: number, name: string) => invoke<void>('rename_tag', { id, name }),
  deleteTag: (id: number) => invoke<void>('delete_tag', { id }),

  previewExcel: (path: string) => invoke<ImportPreview>('preview_excel', { path }),
  commitExcel: (preview: ImportPreview, mode: ImportMode) =>
    invoke<ImportResult>('commit_excel', { preview, mode }),
  exportExcel: (path: string) => invoke<string>('export_excel', { path }),
  exportCsv: (path: string) => invoke<string>('export_csv', { path }),
  previewCsv: (path: string) => invoke<CsvImportPreview>('preview_csv_file', { path }),
  commitCsv: (preview: CsvImportPreview) => invoke<ImportResult>('commit_csv', { preview }),
  createBackup: () => invoke<string>('create_backup'),
  listBackups: () => invoke<BackupInfo[]>('list_backups'),
  restoreBackup: (path: string) => invoke<string>('restore_backup', { path }),

  getSettings: () => invoke<AppSettings>('get_settings'),
  saveSettings: (settings: AppSettings) => invoke<AppSettings>('save_settings', { settings }),
  collectionStats: () => invoke<CollectionStats>('collection_stats'),
  healthReport: () => invoke<HealthFinding[]>('health_report'),
  ignoreHealth: (key: string, reason: string | null) =>
    invoke<void>('ignore_health', { key, reason }),
  scanExecutables: (root: string) => invoke<ScanHit[]>('scan_executables', { root }),
  launchGame: (id: number) => invoke<SessionInfo>('launch_game', { id }),
  stopSession: (id: number) => invoke<void>('stop_session', { id }),
  activeSessions: () => invoke<SessionInfo[]>('active_sessions'),
  openMiniPlayer: () => invoke<void>('open_mini_player'),
  focusMainWindow: () => invoke<void>('focus_main_window'),
  suggestHdd: () => invoke<HddSuggestion>('suggest_hdd_distribution'),
};
