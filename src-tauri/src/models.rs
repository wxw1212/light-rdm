use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SshTunnelConfig {
    pub enabled: bool,
    pub host: String,
    pub port: u16,
    pub username: String,
    pub auth_type: String, // "password" | "privateKey"
    pub password: Option<String>,
    pub private_key: Option<String>,
    pub passphrase: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConnectionConfig {
    pub id: String,
    pub name: String,
    pub mode: String, // "standalone" | "cluster"
    pub host: String,
    pub port: u16,
    pub cluster_nodes: Option<Vec<String>>,
    pub username: Option<String>,
    pub password: Option<String>,
    pub db: u32,
    pub tls: Option<bool>,
    pub connect_timeout: Option<u64>,
    pub separator: Option<String>,
    pub mark_color: Option<String>,
    pub ssh: Option<SshTunnelConfig>,
    pub is_demo: Option<bool>,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConnectionTestResult {
    pub ok: bool,
    pub latency_ms: Option<u64>,
    pub version: Option<String>,
    pub mode: Option<String>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KeyItem {
    pub key: String,
    #[serde(rename = "type")]
    pub data_type: String,
    pub ttl: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanKeysParams {
    pub connection_id: String,
    pub db: u32,
    pub keyword: String,
    pub exact_match: bool,
    pub type_filter: String,
    pub cursor: String,
    pub count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanKeysResult {
    pub keys: Vec<KeyItem>,
    pub cursor: String,
    pub finished: bool,
    pub total_db_keys: usize,
    pub scanned_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DbInfo {
    pub db: u32,
    pub keys: usize,
    pub is_cluster: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HashEntry {
    pub field: String,
    pub value: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ListEntry {
    pub index: usize,
    pub value: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ZSetEntry {
    pub member: String,
    pub score: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KeyDetail {
    pub key: String,
    #[serde(rename = "type")]
    pub data_type: String,
    pub ttl: i64,
    pub memory_usage: Option<u64>,
    pub length: usize,
    pub string_value: Option<String>,
    pub hash_entries: Option<Vec<HashEntry>>,
    pub list_entries: Option<Vec<ListEntry>>,
    pub set_members: Option<Vec<String>>,
    pub zset_entries: Option<Vec<ZSetEntry>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateKeyPayload {
    pub connection_id: String,
    pub db: u32,
    pub key: String,
    #[serde(rename = "type")]
    pub data_type: String,
    pub ttl: i64,
    pub string_value: Option<String>,
    pub hash_entries: Option<Vec<HashEntry>>,
    pub list_values: Option<Vec<String>>,
    pub list_direction: Option<String>,
    pub set_members: Option<Vec<String>>,
    pub zset_entries: Option<Vec<ZSetEntry>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClusterNodeInfo {
    pub id: String,
    pub address: String,
    pub flags: String,
    pub master_id: String,
    pub link_state: String,
    pub slots: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ServerStatusSnapshot {
    pub timestamp: i64,
    pub host: String,
    pub version: String,
    pub mode: String,
    pub role: String,
    pub uptime_days: u64,
    pub uptime_seconds: u64,
    pub connected_clients: u64,
    pub total_keys: usize,
    pub used_memory_bytes: u64,
    pub used_memory_human: String,
    pub ops_per_sec: u64,
    pub net_input_kbps: f64,
    pub net_output_kbps: f64,
    pub info_sections: HashMap<String, HashMap<String, String>>,
    pub cluster_nodes: Option<Vec<ClusterNodeInfo>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SlowLogEntry {
    pub id: i64,
    pub timestamp: i64,
    pub duration_us: i64,
    pub command: String,
    pub client_addr: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CliResult {
    pub ok: bool,
    pub output: String,
    pub duration_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MonitorEvent {
    pub connection_id: String,
    pub timestamp: String,
    pub db: String,
    pub client: String,
    pub command: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PubSubMessage {
    pub connection_id: String,
    pub channel: String,
    pub message: String,
    pub timestamp: i64,
}
