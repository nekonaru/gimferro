mod commands;
mod error;
mod state;
mod windows;

use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::atomic::AtomicBool;

use gimferro_data::{AppSettings, DataPaths, Database};
use state::AppState;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{Manager, WindowEvent};

use commands::data;
use commands::games;
use commands::library;
use commands::system;

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            show_main(app);
        }))
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let paths = DataPaths::resolve();
            paths.ensure_dirs()?;
            let db = Database::open(paths.database())?;
            // A session left open by a crash would otherwise never close.
            let _ = db.conn().execute(
                "UPDATE sesi_main SET selesai = datetime('now') WHERE selesai IS NULL",
                [],
            );
            let settings = AppSettings::load(&paths);
            app.manage(AppState {
                db: Mutex::new(db),
                paths,
                settings: Mutex::new(settings),
                sessions: Mutex::new(HashMap::new()),
                quitting: AtomicBool::new(false),
            });
            setup_tray(app)?;
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                let state = window.state::<AppState>();
                if !state.is_quitting() && state.settings_snapshot().minimize_to_tray {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::bootstrap,
            games::list_games,
            games::get_game,
            games::game_detail,
            games::create_game,
            games::update_game,
            games::delete_games,
            games::move_games,
            games::set_status,
            games::set_favorite,
            games::set_game_path,
            games::split_version,
            games::set_game_tags,
            games::duplicate_groups,
            games::list_activity,
            games::undo_activity,
            library::list_storages,
            library::storage_summaries,
            library::save_storage,
            library::delete_storage,
            library::list_tags,
            library::set_tag_color,
            library::rename_tag,
            library::delete_tag,
            data::preview_excel,
            data::commit_excel,
            data::commit_csv,
            data::export_excel,
            data::export_csv,
            data::preview_csv_file,
            data::create_backup,
            data::list_backups,
            data::restore_backup,
            system::get_settings,
            system::save_settings,
            system::collection_stats,
            system::health_report,
            system::ignore_health,
            system::scan_executables,
            system::launch_game,
            system::stop_session,
            system::active_sessions,
            system::open_mini_player,
            system::focus_main_window,
            system::suggest_hdd_distribution,
            games::merge_games,
        ])
        .run(tauri::generate_context!())
        .expect("error while running GimFerro");
}

fn show_main(app: &tauri::AppHandle) {
    windows::focus_main(app);
}

fn setup_tray(app: &tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    let show = MenuItem::with_id(app, "show", "Buka GimFerro", true, None::<&str>)?;
    let mini = MenuItem::with_id(app, "mini", "Mini Player", true, None::<&str>)?;
    let backup = MenuItem::with_id(app, "backup", "Backup Database", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Keluar", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&show, &mini, &backup, &quit])?;

    let icon = tauri::image::Image::from_bytes(include_bytes!("../icons/32x32.png"))?;

    TrayIconBuilder::with_id("main")
        .icon(icon)
        .tooltip("GimFerro")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "show" => show_main(app),
            "mini" => {
                let _ = windows::open_mini(app);
            }
            "backup" => {
                let state = app.state::<AppState>();
                if let Ok(db) = state.db.lock() {
                    let _ = state.backup_service().create(&db);
                }
            }
            "quit" => {
                app.state::<AppState>().begin_quit();
                app.exit(0);
            }
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_main(tray.app_handle());
            }
        })
        .build(app)?;
    Ok(())
}
