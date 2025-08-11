// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod setup;

mod commands;
mod modules;

use commands::{
    file_commands::*,
    config_commands::*,
    progress_commands::*,
};

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            setup::setup_app(app)?;
            Ok(())
        })
        .manage(AppState::default())
        .manage(ConfigState::new().expect("Failed to initialize config state"))
        .invoke_handler(tauri::generate_handler![
            // 文件操作命令
            select_folder,
            scan_files,
            organize_files,
            get_scanned_files,
            clear_scanned_files,
            validate_path,
            get_path_info,
            cancel_organize_task,
            pause_organize_task,
            resume_organize_task,
            // 配置管理命令
            get_config,
            update_scan_config,
            update_organize_config,
            save_config,
            reset_config,
            add_recent_source_path,
            add_recent_target_path,
            get_recent_source_paths,
            get_recent_target_paths,
            get_config_summary,
            validate_config,
            export_config,
            import_config,
            get_default_config,
            config_file_exists,
            // 进度管理命令
            get_task_progress,
            get_all_tasks,
            get_task_statistics,
            cleanup_completed_tasks,
            remove_task,
            is_task_running,
            get_running_tasks,
            get_completed_tasks,
            get_failed_tasks,
            pause_task,
            resume_task,
            cancel_task,
            add_task_error,
            update_task_progress,
            commands::file_commands::resume_organize_task,
            commands::file_commands::open_folder,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
