use std::fs;
use std::sync::Arc;
use tauri::{AppHandle, State};

use crate::models::{
    CliResult, ConnectionConfig, ConnectionTestResult, CreateKeyPayload, DbInfo, KeyDetail,
    ScanKeysParams, ScanKeysResult, ServerStatusSnapshot, SlowLogEntry,
};
use crate::redis_manager::RedisManager;
use crate::storage::{ConnectionStore, DEMO_CONNECTION_ID};
use crate::stream_service::StreamService;

pub struct AppState {
    pub store: ConnectionStore,
    pub redis: Arc<RedisManager>,
    pub streams: StreamService,
}

#[tauri::command]
pub fn read_text_file(path: String) -> Result<String, String> {
    fs::read_to_string(&path).map_err(|e| format!("读取文件失败: {e}"))
}

#[tauri::command]
pub fn export_connections_to_file(state: State<'_, AppState>, path: String) -> Result<bool, String> {
    let list: Vec<ConnectionConfig> = state
        .store
        .list()
        .into_iter()
        .filter(|c| !c.is_demo.unwrap_or(false) && c.id != DEMO_CONNECTION_ID)
        .collect();
    let json = serde_json::to_string_pretty(&list).map_err(|e| e.to_string())?;
    fs::write(&path, json).map_err(|e| format!("导出连接配置失败: {e}"))?;
    Ok(true)
}

#[tauri::command]
pub fn import_connections_from_file(
    state: State<'_, AppState>,
    path: String,
) -> Result<Vec<ConnectionConfig>, String> {
    let raw = fs::read_to_string(&path).map_err(|e| format!("读取导入文件失败: {e}"))?;
    let imported: Vec<ConnectionConfig> =
        serde_json::from_str(&raw).map_err(|e| format!("JSON 解析失败: {e}"))?;
    for mut item in imported {
        if !item.host.is_empty() && item.port > 0 {
            item.is_demo = Some(false);
            state.store.upsert(item)?;
        }
    }
    Ok(state.store.list())
}

#[tauri::command]
pub fn list_connections(state: State<'_, AppState>) -> Vec<ConnectionConfig> {
    state.store.list()
}

#[tauri::command]
pub fn save_connection(
    state: State<'_, AppState>,
    config: ConnectionConfig,
) -> Result<Vec<ConnectionConfig>, String> {
    state.store.upsert(config)
}

#[tauri::command]
pub async fn delete_connection(
    state: State<'_, AppState>,
    id: String,
) -> Result<Vec<ConnectionConfig>, String> {
    state.streams.cleanup_connection(&id).await;
    state.redis.disconnect(&id).await;
    state.store.remove(&id)
}

#[tauri::command]
pub async fn test_connection(
    state: State<'_, AppState>,
    config: ConnectionConfig,
) -> Result<ConnectionTestResult, String> {
    Ok(state.redis.test_connection(&config).await)
}

#[tauri::command]
pub async fn connect_redis(state: State<'_, AppState>, config: ConnectionConfig) -> Result<(), String> {
    state.redis.connect(config).await
}

#[tauri::command]
pub async fn disconnect_redis(state: State<'_, AppState>, id: String) -> Result<(), String> {
    state.streams.cleanup_connection(&id).await;
    state.redis.disconnect(&id).await;
    Ok(())
}

#[tauri::command]
pub async fn get_databases(
    state: State<'_, AppState>,
    connection_id: String,
) -> Result<Vec<DbInfo>, String> {
    state.redis.get_databases(&connection_id).await
}

#[tauri::command]
pub async fn scan_keys(
    state: State<'_, AppState>,
    params: ScanKeysParams,
) -> Result<ScanKeysResult, String> {
    state.redis.scan_keys(&params).await
}

#[tauri::command]
pub async fn get_key_detail(
    state: State<'_, AppState>,
    connection_id: String,
    db: u32,
    key: String,
) -> Result<Option<KeyDetail>, String> {
    state.redis.get_key_detail(&connection_id, db, &key).await
}

#[tauri::command]
pub async fn create_key(state: State<'_, AppState>, payload: CreateKeyPayload) -> Result<(), String> {
    state.redis.create_key(&payload).await
}

#[tauri::command]
pub async fn update_string(
    state: State<'_, AppState>,
    connection_id: String,
    db: u32,
    key: String,
    value: String,
) -> Result<(), String> {
    state.redis.update_string(&connection_id, db, &key, &value).await
}

#[tauri::command]
pub async fn set_hash_field(
    state: State<'_, AppState>,
    connection_id: String,
    db: u32,
    key: String,
    field: String,
    value: String,
) -> Result<(), String> {
    state
        .redis
        .set_hash_field(&connection_id, db, &key, &field, &value)
        .await
}

#[tauri::command]
pub async fn del_hash_field(
    state: State<'_, AppState>,
    connection_id: String,
    db: u32,
    key: String,
    field: String,
) -> Result<(), String> {
    state.redis.del_hash_field(&connection_id, db, &key, &field).await
}

#[tauri::command]
pub async fn add_list_item(
    state: State<'_, AppState>,
    connection_id: String,
    db: u32,
    key: String,
    value: String,
    direction: String,
) -> Result<(), String> {
    state
        .redis
        .add_list_item(&connection_id, db, &key, &value, &direction)
        .await
}

#[tauri::command]
pub async fn set_list_item(
    state: State<'_, AppState>,
    connection_id: String,
    db: u32,
    key: String,
    index: usize,
    value: String,
) -> Result<(), String> {
    state
        .redis
        .set_list_item(&connection_id, db, &key, index, &value)
        .await
}

#[tauri::command]
pub async fn del_list_item(
    state: State<'_, AppState>,
    connection_id: String,
    db: u32,
    key: String,
    index: usize,
) -> Result<(), String> {
    state.redis.del_list_item(&connection_id, db, &key, index).await
}

#[tauri::command]
pub async fn add_set_member(
    state: State<'_, AppState>,
    connection_id: String,
    db: u32,
    key: String,
    member: String,
) -> Result<(), String> {
    state.redis.add_set_member(&connection_id, db, &key, &member).await
}

#[tauri::command]
pub async fn del_set_member(
    state: State<'_, AppState>,
    connection_id: String,
    db: u32,
    key: String,
    member: String,
) -> Result<(), String> {
    state.redis.del_set_member(&connection_id, db, &key, &member).await
}

#[tauri::command]
pub async fn set_zset_member(
    state: State<'_, AppState>,
    connection_id: String,
    db: u32,
    key: String,
    member: String,
    score: f64,
) -> Result<(), String> {
    state
        .redis
        .set_zset_member(&connection_id, db, &key, &member, score)
        .await
}

#[tauri::command]
pub async fn del_zset_member(
    state: State<'_, AppState>,
    connection_id: String,
    db: u32,
    key: String,
    member: String,
) -> Result<(), String> {
    state.redis.del_zset_member(&connection_id, db, &key, &member).await
}

#[tauri::command]
pub async fn set_ttl(
    state: State<'_, AppState>,
    connection_id: String,
    db: u32,
    key: String,
    ttl: i64,
) -> Result<(), String> {
    state.redis.set_ttl(&connection_id, db, &key, ttl).await
}

#[tauri::command]
pub async fn rename_key(
    state: State<'_, AppState>,
    connection_id: String,
    db: u32,
    old_key: String,
    new_key: String,
) -> Result<(), String> {
    state.redis.rename_key(&connection_id, db, &old_key, &new_key).await
}

#[tauri::command]
pub async fn delete_keys(
    state: State<'_, AppState>,
    connection_id: String,
    db: u32,
    keys: Vec<String>,
) -> Result<usize, String> {
    state.redis.delete_keys(&connection_id, db, &keys).await
}

#[tauri::command]
pub async fn get_status(
    state: State<'_, AppState>,
    connection_id: String,
) -> Result<ServerStatusSnapshot, String> {
    state.redis.get_status(&connection_id).await
}

#[tauri::command]
pub async fn get_slow_log(
    state: State<'_, AppState>,
    connection_id: String,
    count: Option<usize>,
) -> Result<Vec<SlowLogEntry>, String> {
    state.redis.get_slow_log(&connection_id, count.unwrap_or(50)).await
}

#[tauri::command]
pub async fn run_cli(
    state: State<'_, AppState>,
    connection_id: String,
    db: u32,
    raw_command: String,
) -> Result<CliResult, String> {
    Ok(state.redis.run_cli(&connection_id, db, &raw_command).await)
}

#[tauri::command]
pub async fn start_monitor(
    app: AppHandle,
    state: State<'_, AppState>,
    connection_id: String,
) -> Result<(), String> {
    state
        .streams
        .start_monitor(app, Arc::clone(&state.redis), connection_id)
        .await
}

#[tauri::command]
pub async fn stop_monitor(state: State<'_, AppState>, connection_id: String) -> Result<(), String> {
    state.streams.stop_monitor(&connection_id).await;
    Ok(())
}

#[tauri::command]
pub async fn subscribe_channel(
    app: AppHandle,
    state: State<'_, AppState>,
    connection_id: String,
    channel: String,
) -> Result<Vec<String>, String> {
    state
        .streams
        .subscribe(app, Arc::clone(&state.redis), connection_id, channel)
        .await
}

#[tauri::command]
pub async fn unsubscribe_channel(
    state: State<'_, AppState>,
    connection_id: String,
    channel: String,
) -> Result<Vec<String>, String> {
    state.streams.unsubscribe(&connection_id, &channel).await
}

#[tauri::command]
pub async fn publish_message(
    app: AppHandle,
    state: State<'_, AppState>,
    connection_id: String,
    channel: String,
    message: String,
) -> Result<i64, String> {
    state
        .streams
        .publish(app, Arc::clone(&state.redis), &connection_id, &channel, &message)
        .await
}
