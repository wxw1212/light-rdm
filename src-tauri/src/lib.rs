mod commands;
mod demo_store;
mod models;
mod redis_manager;
mod ssh_tunnel;
mod storage;
mod stream_service;

use commands::AppState;
use redis_manager::RedisManager;
use std::sync::Arc;
use storage::ConnectionStore;
use stream_service::StreamService;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let data_dir = app
                .path()
                .app_data_dir()
                .unwrap_or_else(|_| std::env::temp_dir().join("light-rdm"));
            app.manage(AppState {
                store: ConnectionStore::new(data_dir),
                redis: Arc::new(RedisManager::new()),
                streams: StreamService::new(),
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::read_text_file,
            commands::export_connections_to_file,
            commands::import_connections_from_file,
            commands::list_connections,
            commands::save_connection,
            commands::delete_connection,
            commands::test_connection,
            commands::connect_redis,
            commands::disconnect_redis,
            commands::get_databases,
            commands::scan_keys,
            commands::get_key_detail,
            commands::create_key,
            commands::update_string,
            commands::set_hash_field,
            commands::del_hash_field,
            commands::add_list_item,
            commands::set_list_item,
            commands::del_list_item,
            commands::add_set_member,
            commands::del_set_member,
            commands::set_zset_member,
            commands::del_zset_member,
            commands::set_ttl,
            commands::rename_key,
            commands::delete_keys,
            commands::get_status,
            commands::get_slow_log,
            commands::run_cli,
            commands::start_monitor,
            commands::stop_monitor,
            commands::subscribe_channel,
            commands::unsubscribe_channel,
            commands::publish_message,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
