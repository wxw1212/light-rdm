use chrono::Utc;
use redis::aio::MultiplexedConnection;
use redis::cluster::ClusterClient;
use redis::cluster_async::ClusterConnection;
use redis::{AsyncCommands, Value};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::Instant;
use tokio::sync::{Mutex, RwLock};

use crate::demo_store::DemoRedisStore;
use crate::models::{
    CliResult, ClusterNodeInfo, ConnectionConfig, ConnectionTestResult, CreateKeyPayload, DbInfo,
    HashEntry, KeyDetail, KeyItem, ListEntry, ScanKeysParams, ScanKeysResult,
    ServerStatusSnapshot, SlowLogEntry, ZSetEntry,
};
use crate::ssh_tunnel::{create_ssh_tunnel, SshTunnelHandle};
use crate::storage::DEMO_CONNECTION_ID;

pub enum RedisClientKind {
    Standalone(MultiplexedConnection),
    Cluster(ClusterConnection),
}

pub struct ManagedConnection {
    pub config: ConnectionConfig,
    pub effective_host: String,
    pub effective_port: u16,
    pub client: RedisClientKind,
    pub tunnel: Option<SshTunnelHandle>,
}

pub struct RedisManager {
    pool: RwLock<HashMap<String, Arc<Mutex<ManagedConnection>>>>,
    pub demo: Mutex<DemoRedisStore>,
}

impl RedisManager {
    pub fn new() -> Self {
        Self {
            pool: RwLock::new(HashMap::new()),
            demo: Mutex::new(DemoRedisStore::new()),
        }
    }

    pub fn is_demo(id: &str) -> bool {
        id == DEMO_CONNECTION_ID
    }

    fn build_redis_url(
        host: &str,
        port: u16,
        username: Option<&str>,
        password: Option<&str>,
        db: u32,
        tls: bool,
    ) -> String {
        let scheme = if tls { "rediss" } else { "redis" };
        let auth = match (username.filter(|s| !s.is_empty()), password.filter(|s| !s.is_empty())) {
            (Some(u), Some(p)) => format!("{u}:{p}@"),
            (None, Some(p)) => format!(":{p}@"),
            (Some(u), None) => format!("{u}@"),
            (None, None) => String::new(),
        };
        format!("{scheme}://{auth}{host}:{port}/{db}")
    }

    fn parse_cluster_nodes(config: &ConnectionConfig) -> Vec<(String, u16)> {
        if let Some(nodes) = &config.cluster_nodes {
            let parsed: Vec<(String, u16)> = nodes
                .iter()
                .map(|s| s.trim())
                .filter(|s| !s.is_empty())
                .map(|item| {
                    let mut parts = item.splitn(2, ':');
                    let h = parts.next().unwrap_or(&config.host).to_string();
                    let p = parts
                        .next()
                        .and_then(|v| v.parse::<u16>().ok())
                        .unwrap_or(if config.port == 0 { 6379 } else { config.port });
                    (h, p)
                })
                .collect();
            if !parsed.is_empty() {
                return parsed;
            }
        }
        vec![(config.host.clone(), if config.port == 0 { 6379 } else { config.port })]
    }

    async fn build_managed(config: &ConnectionConfig) -> Result<ManagedConnection, String> {
        let tls = config.tls.unwrap_or(false);
        let timeout_ms = config.connect_timeout.unwrap_or(10000);
        let is_cluster = config.mode == "cluster";
        let nodes = Self::parse_cluster_nodes(config);

        let mut effective_host = config.host.clone();
        let mut effective_port = if config.port == 0 { 6379 } else { config.port };
        let mut tunnel: Option<SshTunnelHandle> = None;

        if let Some(ssh) = &config.ssh {
            if ssh.enabled {
                let (t_host, t_port) = if is_cluster {
                    nodes[0].clone()
                } else {
                    (effective_host.clone(), effective_port)
                };
                let handle = create_ssh_tunnel(ssh, &t_host, t_port, timeout_ms).await?;
                effective_host = handle.local_host.clone();
                effective_port = handle.local_port;
                tunnel = Some(handle);
            }
        }

        if is_cluster {
            let urls: Vec<String> = if tunnel.is_some() {
                vec![Self::build_redis_url(
                    &effective_host,
                    effective_port,
                    config.username.as_deref(),
                    config.password.as_deref(),
                    0,
                    tls,
                )]
            } else {
                nodes
                    .iter()
                    .map(|(h, p)| {
                        Self::build_redis_url(
                            h,
                            *p,
                            config.username.as_deref(),
                            config.password.as_deref(),
                            0,
                            tls,
                        )
                    })
                    .collect()
            };

            let mut builder = ClusterClient::builder(urls);
            if let Some(u) = config.username.as_deref().filter(|s| !s.is_empty()) {
                builder = builder.username(u.to_string());
            }
            if let Some(p) = config.password.as_deref().filter(|s| !s.is_empty()) {
                builder = builder.password(p.to_string());
            }
            let client = builder
                .build()
                .map_err(|e| format!("创建 Cluster 客户端失败: {e}"))?;

            let mut conn = match client.get_async_connection().await {
                Ok(c) => c,
                Err(e) => {
                    if let Some(t) = tunnel {
                        t.close().await;
                    }
                    return Err(format!("连接 Redis Cluster 失败: {e}"));
                }
            };
            let _: String = redis::cmd("PING")
                .query_async(&mut conn)
                .await
                .map_err(|e| format!("Cluster PING 失败: {e}"))?;

            Ok(ManagedConnection {
                config: config.clone(),
                effective_host,
                effective_port,
                client: RedisClientKind::Cluster(conn),
                tunnel,
            })
        } else {
            let url = Self::build_redis_url(
                &effective_host,
                effective_port,
                config.username.as_deref(),
                config.password.as_deref(),
                config.db,
                tls,
            );
            let client = redis::Client::open(url).map_err(|e| format!("Redis URL 无效: {e}"))?;
            let mut conn = match client.get_multiplexed_async_connection().await {
                Ok(c) => c,
                Err(e) => {
                    if let Some(t) = tunnel {
                        t.close().await;
                    }
                    return Err(format!("连接 Redis 失败: {e}"));
                }
            };
            let _: String = redis::cmd("PING")
                .query_async(&mut conn)
                .await
                .map_err(|e| format!("Redis PING 失败: {e}"))?;

            Ok(ManagedConnection {
                config: config.clone(),
                effective_host,
                effective_port,
                client: RedisClientKind::Standalone(conn),
                tunnel,
            })
        }
    }

    pub async fn connect(&self, config: ConnectionConfig) -> Result<(), String> {
        if Self::is_demo(&config.id) {
            return Ok(());
        }
        self.disconnect(&config.id).await;
        let managed = Self::build_managed(&config).await?;
        let mut pool = self.pool.write().await;
        pool.insert(config.id.clone(), Arc::new(Mutex::new(managed)));
        Ok(())
    }

    pub async fn disconnect(&self, id: &str) {
        let removed = {
            let mut pool = self.pool.write().await;
            pool.remove(id)
        };
        if let Some(arc) = removed {
            let mut guard = arc.lock().await;
            if let Some(tunnel) = guard.tunnel.take() {
                tunnel.close().await;
            }
        }
    }

    pub async fn test_connection(&self, config: &ConnectionConfig) -> ConnectionTestResult {
        if Self::is_demo(&config.id) || config.is_demo.unwrap_or(false) {
            return ConnectionTestResult {
                ok: true,
                latency_ms: Some(1),
                version: Some("6.2.7".into()),
                mode: Some("standalone".into()),
                error: None,
            };
        }
        let start = Instant::now();
        match Self::build_managed(config).await {
            Ok(mut managed) => {
                let info_res: Result<String, _> = match &mut managed.client {
                    RedisClientKind::Standalone(c) => redis::cmd("INFO").arg("server").query_async(c).await,
                    RedisClientKind::Cluster(c) => redis::cmd("INFO").arg("server").query_async(c).await,
                };
                let info_raw = info_res.unwrap_or_default();
                let version = extract_info_field(&info_raw, "redis_version").unwrap_or_else(|| "unknown".into());
                let mode = if managed.config.mode == "cluster" {
                    "cluster".into()
                } else {
                    extract_info_field(&info_raw, "redis_mode").unwrap_or_else(|| "standalone".into())
                };
                if let Some(t) = managed.tunnel.take() {
                    t.close().await;
                }
                ConnectionTestResult {
                    ok: true,
                    latency_ms: Some(start.elapsed().as_millis() as u64),
                    version: Some(version),
                    mode: Some(mode),
                    error: None,
                }
            }
            Err(err) => ConnectionTestResult {
                ok: false,
                latency_ms: None,
                version: None,
                mode: None,
                error: Some(err),
            },
        }
    }

    pub async fn get_conn_arc(&self, connection_id: &str) -> Result<Arc<Mutex<ManagedConnection>>, String> {
        let pool = self.pool.read().await;
        pool.get(connection_id)
            .cloned()
            .ok_or_else(|| "当前连接未建立或已断开，请先连接服务器".to_string())
    }

    pub async fn open_dedicated_standalone(&self, connection_id: &str) -> Result<redis::Client, String> {
        let arc = self.get_conn_arc(connection_id).await?;
        let guard = arc.lock().await;
        let url = Self::build_redis_url(
            &guard.effective_host,
            guard.effective_port,
            guard.config.username.as_deref(),
            guard.config.password.as_deref(),
            guard.config.db,
            guard.config.tls.unwrap_or(false),
        );
        redis::Client::open(url).map_err(|e| format!("创建独立 Redis 客户端失败: {e}"))
    }

    async fn select_db(managed: &mut ManagedConnection, db: u32) -> Result<(), String> {
        if let RedisClientKind::Standalone(conn) = &mut managed.client {
            let _: String = redis::cmd("SELECT")
                .arg(db)
                .query_async(conn)
                .await
                .map_err(|e| format!("切换 DB 失败: {e}"))?;
        }
        Ok(())
    }

    pub async fn get_databases(&self, connection_id: &str) -> Result<Vec<DbInfo>, String> {
        if Self::is_demo(connection_id) {
            return Ok(self.demo.lock().await.get_databases());
        }
        let arc = self.get_conn_arc(connection_id).await?;
        let mut guard = arc.lock().await;
        match &mut guard.client {
            RedisClientKind::Cluster(c) => {
                let total: usize = redis::cmd("DBSIZE").query_async(c).await.unwrap_or(0);
                Ok(vec![DbInfo {
                    db: 0,
                    keys: total,
                    is_cluster: Some(true),
                }])
            }
            RedisClientKind::Standalone(c) => {
                let keyspace: String = redis::cmd("INFO")
                    .arg("keyspace")
                    .query_async(c)
                    .await
                    .unwrap_or_default();
                let mut counts = HashMap::new();
                for line in keyspace.lines() {
                    if let Some(rest) = line.strip_prefix("db") {
                        if let Some((db_str, metrics)) = rest.split_once(':') {
                            if let Ok(db_num) = db_str.parse::<u32>() {
                                for part in metrics.split(',') {
                                    if let Some(k_str) = part.strip_prefix("keys=") {
                                        if let Ok(k_num) = k_str.parse::<usize>() {
                                            counts.insert(db_num, k_num);
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                Ok((0..16)
                    .map(|i| DbInfo {
                        db: i,
                        keys: *counts.get(&i).unwrap_or(&0),
                        is_cluster: None,
                    })
                    .collect())
            }
        }
    }

    pub async fn scan_keys(&self, params: &ScanKeysParams) -> Result<ScanKeysResult, String> {
        if Self::is_demo(&params.connection_id) {
            return Ok(self.demo.lock().await.scan_keys(params));
        }

        let pattern = build_scan_pattern(&params.keyword, params.exact_match);
        let target_count = params.count.clamp(100, 2000);
        let arc = self.get_conn_arc(&params.connection_id).await?;
        let mut guard = arc.lock().await;
        Self::select_db(&mut guard, params.db).await?;

        match &mut guard.client {
            RedisClientKind::Standalone(conn) => {
                let total_db_keys: usize = redis::cmd("DBSIZE").query_async(conn).await.unwrap_or(0);
                let mut cursor = if params.cursor.is_empty() {
                    "0".to_string()
                } else {
                    params.cursor.clone()
                };
                let mut raw_keys: Vec<String> = Vec::new();
                let mut rounds = 0;

                loop {
                    let (next_cur, batch): (String, Vec<String>) = redis::cmd("SCAN")
                        .arg(&cursor)
                        .arg("MATCH")
                        .arg(&pattern)
                        .arg("COUNT")
                        .arg(500)
                        .query_async(conn)
                        .await
                        .map_err(|e| format!("SCAN 失败: {e}"))?;
                    cursor = next_cur;
                    raw_keys.extend(batch);
                    rounds += 1;
                    if cursor == "0" || raw_keys.len() >= target_count || rounds >= 12 {
                        break;
                    }
                }

                let unique = dedup_vec(raw_keys);
                let mut pipe = redis::pipe();
                for k in &unique {
                    pipe.cmd("TYPE").arg(k);
                }
                let types: Vec<String> = if unique.is_empty() {
                    vec![]
                } else {
                    pipe.query_async(conn).await.unwrap_or_else(|_| vec!["other".into(); unique.len()])
                };

                let keys: Vec<KeyItem> = unique
                    .into_iter()
                    .zip(types.into_iter())
                    .map(|(k, t)| KeyItem {
                        key: k,
                        data_type: normalize_type(&t),
                        ttl: None,
                    })
                    .filter(|item| params.type_filter == "all" || item.data_type == params.type_filter)
                    .collect();

                let scanned_count = keys.len();
                Ok(ScanKeysResult {
                    keys,
                    finished: cursor == "0",
                    cursor,
                    total_db_keys,
                    scanned_count,
                })
            }
            RedisClientKind::Cluster(conn) => {
                let total_db_keys: usize = redis::cmd("DBSIZE").query_async(conn).await.unwrap_or(0);
                let mut cursor = if params.cursor.is_empty() {
                    "0".to_string()
                } else {
                    params.cursor.clone()
                };
                let (next_cur, batch): (String, Vec<String>) = redis::cmd("SCAN")
                    .arg(&cursor)
                    .arg("MATCH")
                    .arg(&pattern)
                    .arg("COUNT")
                    .arg(target_count)
                    .query_async(conn)
                    .await
                    .map_err(|e| format!("Cluster SCAN 失败: {e}"))?;
                cursor = next_cur;

                let unique = dedup_vec(batch);
                let mut keys = Vec::with_capacity(unique.len());
                for k in unique {
                    let t: String = redis::cmd("TYPE")
                        .arg(&k)
                        .query_async(conn)
                        .await
                        .unwrap_or_else(|_| "other".into());
                    let norm = normalize_type(&t);
                    if params.type_filter == "all" || norm == params.type_filter {
                        keys.push(KeyItem {
                            key: k,
                            data_type: norm,
                            ttl: None,
                        });
                    }
                }
                let scanned_count = keys.len();
                Ok(ScanKeysResult {
                    keys,
                    finished: cursor == "0",
                    cursor,
                    total_db_keys,
                    scanned_count,
                })
            }
        }
    }

    pub async fn get_key_detail(
        &self,
        connection_id: &str,
        db: u32,
        key: &str,
    ) -> Result<Option<KeyDetail>, String> {
        if Self::is_demo(connection_id) {
            return Ok(self.demo.lock().await.get_key_detail(db, key));
        }
        let arc = self.get_conn_arc(connection_id).await?;
        let mut guard = arc.lock().await;
        Self::select_db(&mut guard, db).await?;

        let raw_type: String = match &mut guard.client {
            RedisClientKind::Standalone(c) => redis::cmd("TYPE").arg(key).query_async(c).await,
            RedisClientKind::Cluster(c) => redis::cmd("TYPE").arg(key).query_async(c).await,
        }
        .map_err(|e| format!("获取键类型失败: {e}"))?;

        if raw_type == "none" {
            return Ok(None);
        }
        let data_type = normalize_type(&raw_type);
        let ttl: i64 = match &mut guard.client {
            RedisClientKind::Standalone(c) => redis::cmd("TTL").arg(key).query_async(c).await,
            RedisClientKind::Cluster(c) => redis::cmd("TTL").arg(key).query_async(c).await,
        }
        .unwrap_or(-1);

        let memory_usage: Option<u64> = match &mut guard.client {
            RedisClientKind::Standalone(c) => redis::cmd("MEMORY").arg("USAGE").arg(key).query_async(c).await.ok(),
            RedisClientKind::Cluster(c) => redis::cmd("MEMORY").arg("USAGE").arg(key).query_async(c).await.ok(),
        };

        match data_type.as_str() {
            "string" => {
                let val: String = match &mut guard.client {
                    RedisClientKind::Standalone(c) => c.get(key).await,
                    RedisClientKind::Cluster(c) => c.get(key).await,
                }
                .unwrap_or_default();
                let length = val.len();
                Ok(Some(KeyDetail {
                    key: key.to_string(),
                    data_type,
                    ttl,
                    memory_usage,
                    length,
                    string_value: Some(val),
                    hash_entries: None,
                    list_entries: None,
                    set_members: None,
                    zset_entries: None,
                }))
            }
            "hash" => {
                let map: Vec<(String, String)> = match &mut guard.client {
                    RedisClientKind::Standalone(c) => c.hgetall(key).await,
                    RedisClientKind::Cluster(c) => c.hgetall(key).await,
                }
                .unwrap_or_default();
                let entries: Vec<HashEntry> = map
                    .into_iter()
                    .map(|(field, value)| HashEntry { field, value })
                    .collect();
                let length = entries.len();
                Ok(Some(KeyDetail {
                    key: key.to_string(),
                    data_type,
                    ttl,
                    memory_usage,
                    length,
                    string_value: None,
                    hash_entries: Some(entries),
                    list_entries: None,
                    set_members: None,
                    zset_entries: None,
                }))
            }
            "list" => {
                let len: usize = match &mut guard.client {
                    RedisClientKind::Standalone(c) => c.llen(key).await,
                    RedisClientKind::Cluster(c) => c.llen(key).await,
                }
                .unwrap_or(0);
                let vals: Vec<String> = match &mut guard.client {
                    RedisClientKind::Standalone(c) => c.lrange(key, 0, 999).await,
                    RedisClientKind::Cluster(c) => c.lrange(key, 0, 999).await,
                }
                .unwrap_or_default();
                let entries: Vec<ListEntry> = vals
                    .into_iter()
                    .enumerate()
                    .map(|(index, value)| ListEntry { index, value })
                    .collect();
                Ok(Some(KeyDetail {
                    key: key.to_string(),
                    data_type,
                    ttl,
                    memory_usage,
                    length: len,
                    string_value: None,
                    hash_entries: None,
                    list_entries: Some(entries),
                    set_members: None,
                    zset_entries: None,
                }))
            }
            "set" => {
                let len: usize = match &mut guard.client {
                    RedisClientKind::Standalone(c) => c.scard(key).await,
                    RedisClientKind::Cluster(c) => c.scard(key).await,
                }
                .unwrap_or(0);
                let members: Vec<String> = match &mut guard.client {
                    RedisClientKind::Standalone(c) => c.smembers(key).await,
                    RedisClientKind::Cluster(c) => c.smembers(key).await,
                }
                .unwrap_or_default();
                Ok(Some(KeyDetail {
                    key: key.to_string(),
                    data_type,
                    ttl,
                    memory_usage,
                    length: len,
                    string_value: None,
                    hash_entries: None,
                    list_entries: None,
                    set_members: Some(members),
                    zset_entries: None,
                }))
            }
            "zset" => {
                let len: usize = match &mut guard.client {
                    RedisClientKind::Standalone(c) => c.zcard(key).await,
                    RedisClientKind::Cluster(c) => c.zcard(key).await,
                }
                .unwrap_or(0);
                let raw: Vec<(String, f64)> = match &mut guard.client {
                    RedisClientKind::Standalone(c) => c.zrange_withscores(key, 0, 999).await,
                    RedisClientKind::Cluster(c) => c.zrange_withscores(key, 0, 999).await,
                }
                .unwrap_or_default();
                let entries: Vec<ZSetEntry> = raw
                    .into_iter()
                    .map(|(member, score)| ZSetEntry { member, score })
                    .collect();
                Ok(Some(KeyDetail {
                    key: key.to_string(),
                    data_type,
                    ttl,
                    memory_usage,
                    length: len,
                    string_value: None,
                    hash_entries: None,
                    list_entries: None,
                    set_members: None,
                    zset_entries: Some(entries),
                }))
            }
            _ => Ok(Some(KeyDetail {
                key: key.to_string(),
                data_type: "other".into(),
                ttl,
                memory_usage,
                length: 0,
                string_value: None,
                hash_entries: None,
                list_entries: None,
                set_members: None,
                zset_entries: None,
            })),
        }
    }

    pub async fn create_key(&self, payload: &CreateKeyPayload) -> Result<(), String> {
        if Self::is_demo(&payload.connection_id) {
            self.demo.lock().await.create_key(payload);
            return Ok(());
        }
        let arc = self.get_conn_arc(&payload.connection_id).await?;
        let mut guard = arc.lock().await;
        Self::select_db(&mut guard, payload.db).await?;

        let exists: i64 = match &mut guard.client {
            RedisClientKind::Standalone(c) => c.exists(&payload.key).await,
            RedisClientKind::Cluster(c) => c.exists(&payload.key).await,
        }
        .unwrap_or(0);
        if exists > 0 {
            return Err(format!("键 \"{}\" 已存在，请更换键名或直接编辑原键", payload.key));
        }

        match payload.data_type.as_str() {
            "string" => {
                let val = payload.string_value.as_deref().unwrap_or("");
                let mut cmd = redis::cmd("SET");
                cmd.arg(&payload.key).arg(val);
                if payload.ttl > 0 {
                    cmd.arg("EX").arg(payload.ttl);
                }
                Self::exec_unit(&mut guard.client, cmd).await?;
                return Ok(());
            }
            "hash" => {
                let entries: Vec<&HashEntry> = payload
                    .hash_entries
                    .as_deref()
                    .unwrap_or(&[])
                    .iter()
                    .filter(|e| !e.field.trim().is_empty())
                    .collect();
                if entries.is_empty() {
                    return Err("Hash 至少需要一个非空 Field".into());
                }
                let mut cmd = redis::cmd("HSET");
                cmd.arg(&payload.key);
                for e in entries {
                    cmd.arg(&e.field).arg(&e.value);
                }
                Self::exec_unit(&mut guard.client, cmd).await?;
            }
            "list" => {
                let vals: Vec<&String> = payload
                    .list_values
                    .as_deref()
                    .unwrap_or(&[])
                    .iter()
                    .filter(|v| !v.is_empty())
                    .collect();
                if vals.is_empty() {
                    return Err("List 至少需要一个元素".into());
                }
                let op = if payload.list_direction.as_deref() == Some("lpush") {
                    "LPUSH"
                } else {
                    "RPUSH"
                };
                let mut cmd = redis::cmd(op);
                cmd.arg(&payload.key);
                for v in vals {
                    cmd.arg(v);
                }
                Self::exec_unit(&mut guard.client, cmd).await?;
            }
            "set" => {
                let members: Vec<&String> = payload
                    .set_members
                    .as_deref()
                    .unwrap_or(&[])
                    .iter()
                    .filter(|m| !m.is_empty())
                    .collect();
                if members.is_empty() {
                    return Err("Set 至少需要一个成员".into());
                }
                let mut cmd = redis::cmd("SADD");
                cmd.arg(&payload.key);
                for m in members {
                    cmd.arg(m);
                }
                Self::exec_unit(&mut guard.client, cmd).await?;
            }
            "zset" => {
                let entries: Vec<&ZSetEntry> = payload
                    .zset_entries
                    .as_deref()
                    .unwrap_or(&[])
                    .iter()
                    .filter(|e| !e.member.is_empty())
                    .collect();
                if entries.is_empty() {
                    return Err("ZSet 至少需要一个成员".into());
                }
                let mut cmd = redis::cmd("ZADD");
                cmd.arg(&payload.key);
                for e in entries {
                    cmd.arg(e.score).arg(&e.member);
                }
                Self::exec_unit(&mut guard.client, cmd).await?;
            }
            other => return Err(format!("不支持的类型: {other}")),
        }

        if payload.ttl > 0 {
            let mut exp = redis::cmd("EXPIRE");
            exp.arg(&payload.key).arg(payload.ttl);
            Self::exec_unit(&mut guard.client, exp).await?;
        }
        Ok(())
    }

    pub async fn update_string(
        &self,
        connection_id: &str,
        db: u32,
        key: &str,
        value: &str,
    ) -> Result<(), String> {
        if Self::is_demo(connection_id) {
            self.demo.lock().await.update_string(db, key, value.to_string());
            return Ok(());
        }
        let arc = self.get_conn_arc(connection_id).await?;
        let mut guard = arc.lock().await;
        Self::select_db(&mut guard, db).await?;
        let ttl: i64 = match &mut guard.client {
            RedisClientKind::Standalone(c) => redis::cmd("TTL").arg(key).query_async(c).await,
            RedisClientKind::Cluster(c) => redis::cmd("TTL").arg(key).query_async(c).await,
        }
        .unwrap_or(-1);
        let mut cmd = redis::cmd("SET");
        cmd.arg(key).arg(value);
        if ttl > 0 {
            cmd.arg("EX").arg(ttl);
        }
        Self::exec_unit(&mut guard.client, cmd).await
    }

    pub async fn set_hash_field(
        &self,
        connection_id: &str,
        db: u32,
        key: &str,
        field: &str,
        value: &str,
    ) -> Result<(), String> {
        if Self::is_demo(connection_id) {
            self.demo
                .lock()
                .await
                .set_hash_field(db, key, field.to_string(), value.to_string());
            return Ok(());
        }
        let arc = self.get_conn_arc(connection_id).await?;
        let mut guard = arc.lock().await;
        Self::select_db(&mut guard, db).await?;
        let mut cmd = redis::cmd("HSET");
        cmd.arg(key).arg(field).arg(value);
        Self::exec_unit(&mut guard.client, cmd).await
    }

    pub async fn del_hash_field(
        &self,
        connection_id: &str,
        db: u32,
        key: &str,
        field: &str,
    ) -> Result<(), String> {
        if Self::is_demo(connection_id) {
            self.demo.lock().await.del_hash_field(db, key, field);
            return Ok(());
        }
        let arc = self.get_conn_arc(connection_id).await?;
        let mut guard = arc.lock().await;
        Self::select_db(&mut guard, db).await?;
        let mut cmd = redis::cmd("HDEL");
        cmd.arg(key).arg(field);
        Self::exec_unit(&mut guard.client, cmd).await
    }

    pub async fn add_list_item(
        &self,
        connection_id: &str,
        db: u32,
        key: &str,
        value: &str,
        direction: &str,
    ) -> Result<(), String> {
        if Self::is_demo(connection_id) {
            self.demo
                .lock()
                .await
                .add_list_item(db, key, value.to_string(), direction);
            return Ok(());
        }
        let arc = self.get_conn_arc(connection_id).await?;
        let mut guard = arc.lock().await;
        Self::select_db(&mut guard, db).await?;
        let op = if direction == "lpush" { "LPUSH" } else { "RPUSH" };
        let mut cmd = redis::cmd(op);
        cmd.arg(key).arg(value);
        Self::exec_unit(&mut guard.client, cmd).await
    }

    pub async fn set_list_item(
        &self,
        connection_id: &str,
        db: u32,
        key: &str,
        index: usize,
        value: &str,
    ) -> Result<(), String> {
        if Self::is_demo(connection_id) {
            self.demo
                .lock()
                .await
                .set_list_item(db, key, index, value.to_string());
            return Ok(());
        }
        let arc = self.get_conn_arc(connection_id).await?;
        let mut guard = arc.lock().await;
        Self::select_db(&mut guard, db).await?;
        let mut cmd = redis::cmd("LSET");
        cmd.arg(key).arg(index).arg(value);
        Self::exec_unit(&mut guard.client, cmd).await
    }

    pub async fn del_list_item(
        &self,
        connection_id: &str,
        db: u32,
        key: &str,
        index: usize,
    ) -> Result<(), String> {
        if Self::is_demo(connection_id) {
            self.demo.lock().await.del_list_item(db, key, index);
            return Ok(());
        }
        let arc = self.get_conn_arc(connection_id).await?;
        let mut guard = arc.lock().await;
        Self::select_db(&mut guard, db).await?;
        let sentinel = format!("__LIGHTRDM_DEL_{}__", Utc::now().timestamp_nanos_opt().unwrap_or(0));
        let mut lset = redis::cmd("LSET");
        lset.arg(key).arg(index).arg(&sentinel);
        Self::exec_unit(&mut guard.client, lset).await?;
        let mut lrem = redis::cmd("LREM");
        lrem.arg(key).arg(1).arg(&sentinel);
        Self::exec_unit(&mut guard.client, lrem).await
    }

    pub async fn add_set_member(
        &self,
        connection_id: &str,
        db: u32,
        key: &str,
        member: &str,
    ) -> Result<(), String> {
        if Self::is_demo(connection_id) {
            self.demo.lock().await.add_set_member(db, key, member.to_string());
            return Ok(());
        }
        let arc = self.get_conn_arc(connection_id).await?;
        let mut guard = arc.lock().await;
        Self::select_db(&mut guard, db).await?;
        let mut cmd = redis::cmd("SADD");
        cmd.arg(key).arg(member);
        Self::exec_unit(&mut guard.client, cmd).await
    }

    pub async fn del_set_member(
        &self,
        connection_id: &str,
        db: u32,
        key: &str,
        member: &str,
    ) -> Result<(), String> {
        if Self::is_demo(connection_id) {
            self.demo.lock().await.del_set_member(db, key, member);
            return Ok(());
        }
        let arc = self.get_conn_arc(connection_id).await?;
        let mut guard = arc.lock().await;
        Self::select_db(&mut guard, db).await?;
        let mut cmd = redis::cmd("SREM");
        cmd.arg(key).arg(member);
        Self::exec_unit(&mut guard.client, cmd).await
    }

    pub async fn set_zset_member(
        &self,
        connection_id: &str,
        db: u32,
        key: &str,
        member: &str,
        score: f64,
    ) -> Result<(), String> {
        if Self::is_demo(connection_id) {
            self.demo
                .lock()
                .await
                .set_zset_member(db, key, member.to_string(), score);
            return Ok(());
        }
        let arc = self.get_conn_arc(connection_id).await?;
        let mut guard = arc.lock().await;
        Self::select_db(&mut guard, db).await?;
        let mut cmd = redis::cmd("ZADD");
        cmd.arg(key).arg(score).arg(member);
        Self::exec_unit(&mut guard.client, cmd).await
    }

    pub async fn del_zset_member(
        &self,
        connection_id: &str,
        db: u32,
        key: &str,
        member: &str,
    ) -> Result<(), String> {
        if Self::is_demo(connection_id) {
            self.demo.lock().await.del_zset_member(db, key, member);
            return Ok(());
        }
        let arc = self.get_conn_arc(connection_id).await?;
        let mut guard = arc.lock().await;
        Self::select_db(&mut guard, db).await?;
        let mut cmd = redis::cmd("ZREM");
        cmd.arg(key).arg(member);
        Self::exec_unit(&mut guard.client, cmd).await
    }

    pub async fn set_ttl(
        &self,
        connection_id: &str,
        db: u32,
        key: &str,
        ttl: i64,
    ) -> Result<(), String> {
        if Self::is_demo(connection_id) {
            self.demo.lock().await.set_ttl(db, key, ttl);
            return Ok(());
        }
        let arc = self.get_conn_arc(connection_id).await?;
        let mut guard = arc.lock().await;
        Self::select_db(&mut guard, db).await?;
        let cmd = if ttl < 0 {
            let mut c = redis::cmd("PERSIST");
            c.arg(key);
            c
        } else {
            let mut c = redis::cmd("EXPIRE");
            c.arg(key).arg(ttl);
            c
        };
        Self::exec_unit(&mut guard.client, cmd).await
    }

    pub async fn rename_key(
        &self,
        connection_id: &str,
        db: u32,
        old_key: &str,
        new_key: &str,
    ) -> Result<(), String> {
        if Self::is_demo(connection_id) {
            self.demo.lock().await.rename_key(db, old_key, new_key);
            return Ok(());
        }
        let arc = self.get_conn_arc(connection_id).await?;
        let mut guard = arc.lock().await;
        Self::select_db(&mut guard, db).await?;
        let mut cmd = redis::cmd("RENAME");
        cmd.arg(old_key).arg(new_key);
        Self::exec_unit(&mut guard.client, cmd).await
    }

    pub async fn delete_keys(
        &self,
        connection_id: &str,
        db: u32,
        keys: &[String],
    ) -> Result<usize, String> {
        if keys.is_empty() {
            return Ok(0);
        }
        if Self::is_demo(connection_id) {
            return Ok(self.demo.lock().await.delete_keys(db, keys));
        }
        let arc = self.get_conn_arc(connection_id).await?;
        let mut guard = arc.lock().await;
        Self::select_db(&mut guard, db).await?;
        match &mut guard.client {
            RedisClientKind::Standalone(c) => {
                let mut cmd = redis::cmd("DEL");
                for k in keys {
                    cmd.arg(k);
                }
                cmd.query_async(c).await.map_err(|e| format!("删除失败: {e}"))
            }
            RedisClientKind::Cluster(c) => {
                let mut deleted = 0usize;
                for k in keys {
                    let n: usize = redis::cmd("DEL").arg(k).query_async(c).await.unwrap_or(0);
                    deleted += n;
                }
                Ok(deleted)
            }
        }
    }

    pub async fn get_status(&self, connection_id: &str) -> Result<ServerStatusSnapshot, String> {
        if Self::is_demo(connection_id) {
            return Ok(self.demo.lock().await.get_status());
        }
        let arc = self.get_conn_arc(connection_id).await?;
        let mut guard = arc.lock().await;
        let host = format!("{}:{}", guard.config.host, guard.config.port);
        let is_cluster = guard.config.mode == "cluster";

        let raw_info: String = match &mut guard.client {
            RedisClientKind::Standalone(c) => redis::cmd("INFO").query_async(c).await,
            RedisClientKind::Cluster(c) => redis::cmd("INFO").query_async(c).await,
        }
        .map_err(|e| format!("获取 INFO 失败: {e}"))?;

        let cluster_nodes: Option<Vec<ClusterNodeInfo>> = if is_cluster {
            if let RedisClientKind::Cluster(c) = &mut guard.client {
                let raw_nodes: String = redis::cmd("CLUSTER")
                    .arg("NODES")
                    .query_async(c)
                    .await
                    .unwrap_or_default();
                if raw_nodes.is_empty() {
                    None
                } else {
                    Some(parse_cluster_nodes(&raw_nodes))
                }
            } else {
                None
            }
        } else {
            None
        };

        let sections = parse_info_sections(&raw_info);
        let server = sections.get("Server");
        let clients = sections.get("Clients");
        let memory = sections.get("Memory");
        let stats = sections.get("Stats");
        let replication = sections.get("Replication");

        let used_mem: u64 = memory
            .and_then(|m| m.get("used_memory"))
            .and_then(|v| v.parse().ok())
            .unwrap_or(0);
        let uptime_sec: u64 = server
            .and_then(|m| m.get("uptime_in_seconds"))
            .and_then(|v| v.parse().ok())
            .unwrap_or(0);
        let total_keys = if is_cluster {
            if let RedisClientKind::Cluster(c) = &mut guard.client {
                redis::cmd("DBSIZE").query_async(c).await.unwrap_or(0)
            } else {
                0
            }
        } else {
            count_keyspace_keys(sections.get("Keyspace"))
        };

        Ok(ServerStatusSnapshot {
            timestamp: Utc::now().timestamp_millis(),
            host,
            version: server
                .and_then(|m| m.get("redis_version"))
                .map(|v| format!("v{v}"))
                .unwrap_or_else(|| "unknown".into()),
            mode: if is_cluster {
                "cluster".into()
            } else {
                server
                    .and_then(|m| m.get("redis_mode"))
                    .cloned()
                    .unwrap_or_else(|| "standalone".into())
            },
            role: replication
                .and_then(|m| m.get("role"))
                .cloned()
                .unwrap_or_else(|| "master".into()),
            uptime_days: server
                .and_then(|m| m.get("uptime_in_days"))
                .and_then(|v| v.parse().ok())
                .unwrap_or(uptime_sec / 86400),
            uptime_seconds: uptime_sec,
            connected_clients: clients
                .and_then(|m| m.get("connected_clients"))
                .and_then(|v| v.parse().ok())
                .unwrap_or(0),
            total_keys,
            used_memory_bytes: used_mem,
            used_memory_human: memory
                .and_then(|m| m.get("used_memory_human"))
                .cloned()
                .unwrap_or_else(|| format!("{:.2} MB", used_mem as f64 / 1024.0 / 1024.0)),
            ops_per_sec: stats
                .and_then(|m| m.get("instantaneous_ops_per_sec"))
                .and_then(|v| v.parse().ok())
                .unwrap_or(0),
            net_input_kbps: stats
                .and_then(|m| m.get("instantaneous_input_kbps"))
                .and_then(|v| v.parse().ok())
                .unwrap_or(0.0),
            net_output_kbps: stats
                .and_then(|m| m.get("instantaneous_output_kbps"))
                .and_then(|v| v.parse().ok())
                .unwrap_or(0.0),
            info_sections: sections,
            cluster_nodes,
        })
    }

    pub async fn get_slow_log(&self, connection_id: &str, count: usize) -> Result<Vec<SlowLogEntry>, String> {
        if Self::is_demo(connection_id) {
            return Ok(self.demo.lock().await.get_slow_log());
        }
        let arc = self.get_conn_arc(connection_id).await?;
        let mut guard = arc.lock().await;
        let val: Value = match &mut guard.client {
            RedisClientKind::Standalone(c) => redis::cmd("SLOWLOG").arg("GET").arg(count).query_async(c).await,
            RedisClientKind::Cluster(c) => redis::cmd("SLOWLOG").arg("GET").arg(count).query_async(c).await,
        }
        .map_err(|e| format!("获取慢日志失败: {e}"))?;

        let mut list = Vec::new();
        if let Value::Array(items) = val {
            for item in items {
                if let Value::Array(cols) = item {
                    let id = value_to_i64(cols.first());
                    let timestamp = value_to_i64(cols.get(1));
                    let duration_us = value_to_i64(cols.get(2));
                    let command = match cols.get(3) {
                        Some(Value::Array(args)) => args
                            .iter()
                            .map(|a| format_resp_value(a, 0))
                            .collect::<Vec<_>>()
                            .join(" "),
                        _ => String::new(),
                    };
                    let client_addr = cols
                        .get(4)
                        .map(|v| format_resp_value(v, 0))
                        .unwrap_or_else(|| "-".into());
                    list.push(SlowLogEntry {
                        id,
                        timestamp,
                        duration_us,
                        command,
                        client_addr,
                    });
                }
            }
        }
        Ok(list)
    }

    pub async fn run_cli(&self, connection_id: &str, db: u32, raw_command: &str) -> CliResult {
        if Self::is_demo(connection_id) {
            return self.demo.lock().await.run_cli(db, raw_command);
        }
        let args = split_cli_args(raw_command.trim());
        if args.is_empty() {
            return CliResult { ok: true, output: String::new(), duration_ms: 0 };
        }
        let start = Instant::now();
        let arc = match self.get_conn_arc(connection_id).await {
            Ok(a) => a,
            Err(e) => {
                return CliResult {
                    ok: false,
                    output: format!("(error) {e}"),
                    duration_ms: 0,
                }
            }
        };
        let mut guard = arc.lock().await;
        if let Err(e) = Self::select_db(&mut guard, db).await {
            return CliResult {
                ok: false,
                output: format!("(error) {e}"),
                duration_ms: start.elapsed().as_millis() as u64,
            };
        }

        let mut cmd = redis::cmd(&args[0]);
        for a in args.iter().skip(1) {
            cmd.arg(a);
        }
        let res: Result<Value, _> = match &mut guard.client {
            RedisClientKind::Standalone(c) => cmd.query_async(c).await,
            RedisClientKind::Cluster(c) => cmd.query_async(c).await,
        };
        match res {
            Ok(v) => CliResult {
                ok: true,
                output: format_resp_value(&v, 0),
                duration_ms: start.elapsed().as_millis() as u64,
            },
            Err(e) => CliResult {
                ok: false,
                output: format!("(error) {e}"),
                duration_ms: start.elapsed().as_millis() as u64,
            },
        }
    }

    async fn exec_unit(client: &mut RedisClientKind, cmd: redis::Cmd) -> Result<(), String> {
        let res: Result<Value, _> = match client {
            RedisClientKind::Standalone(c) => cmd.query_async(c).await,
            RedisClientKind::Cluster(c) => cmd.query_async(c).await,
        };
        res.map(|_| ()).map_err(|e| format!("Redis 执行失败: {e}"))
    }
}

fn normalize_type(raw: &str) -> String {
    match raw {
        "string" | "hash" | "list" | "set" | "zset" => raw.to_string(),
        _ => "other".to_string(),
    }
}

fn build_scan_pattern(keyword: &str, exact_match: bool) -> String {
    let kw = keyword.trim();
    if kw.is_empty() {
        return "*".into();
    }
    if exact_match || kw.contains('*') || kw.contains('?') || kw.contains('[') {
        return kw.into();
    }
    format!("*{kw}*")
}

fn dedup_vec(items: Vec<String>) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut out = Vec::with_capacity(items.len());
    for item in items {
        if seen.insert(item.clone()) {
            out.push(item);
        }
    }
    out
}

fn extract_info_field(raw: &str, field: &str) -> Option<String> {
    let prefix = format!("{field}:");
    for line in raw.lines() {
        if let Some(val) = line.trim().strip_prefix(&prefix) {
            return Some(val.trim().to_string());
        }
    }
    None
}

fn parse_info_sections(raw: &str) -> HashMap<String, HashMap<String, String>> {
    let mut sections: HashMap<String, HashMap<String, String>> = HashMap::new();
    let mut current = "General".to_string();
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Some(sec) = trimmed.strip_prefix('#') {
            current = sec.trim().to_string();
            sections.entry(current.clone()).or_default();
            continue;
        }
        if let Some((k, v)) = trimmed.split_once(':') {
            sections
                .entry(current.clone())
                .or_default()
                .insert(k.to_string(), v.to_string());
        }
    }
    sections
}

fn count_keyspace_keys(sec: Option<&HashMap<String, String>>) -> usize {
    let Some(map) = sec else { return 0 };
    let mut total = 0usize;
    for val in map.values() {
        for part in val.split(',') {
            if let Some(num_str) = part.strip_prefix("keys=") {
                if let Ok(n) = num_str.parse::<usize>() {
                    total += n;
                }
            }
        }
    }
    total
}

fn parse_cluster_nodes(raw: &str) -> Vec<ClusterNodeInfo> {
    let mut list = Vec::new();
    for line in raw.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() < 8 {
            continue;
        }
        list.push(ClusterNodeInfo {
            id: parts[0].chars().take(12).collect(),
            address: parts[1].split('@').next().unwrap_or(parts[1]).to_string(),
            flags: parts[2].to_string(),
            master_id: if parts[3] == "-" {
                "-".into()
            } else {
                parts[3].chars().take(12).collect()
            },
            link_state: parts[7].to_string(),
            slots: if parts.len() > 8 {
                parts[8..].join(", ")
            } else {
                "-".into()
            },
        });
    }
    list
}

fn value_to_i64(val: Option<&Value>) -> i64 {
    match val {
        Some(Value::Int(i)) => *i,
        _ => 0,
    }
}

fn format_resp_value(val: &Value, indent: usize) -> String {
    match val {
        Value::Nil => "(nil)".into(),
        Value::Int(i) => format!("(integer) {i}"),
        Value::BulkString(bytes) => String::from_utf8_lossy(bytes).to_string(),
        Value::SimpleString(s) => s.clone(),
        Value::Okay => "OK".into(),
        Value::Double(d) => d.to_string(),
        Value::Boolean(b) => b.to_string(),
        Value::Array(arr) | Value::Set(arr) => {
            if arr.is_empty() {
                return "(empty array)".into();
            }
            let pad = "  ".repeat(indent);
            arr.iter()
                .enumerate()
                .map(|(i, v)| format!("{pad}{}) {}", i + 1, format_resp_value(v, indent + 1)))
                .collect::<Vec<_>>()
                .join("\n")
        }
        Value::Map(pairs) => pairs
            .iter()
            .map(|(k, v)| format!("{}: {}", format_resp_value(k, 0), format_resp_value(v, 0)))
            .collect::<Vec<_>>()
            .join("\n"),
        other => format!("{other:?}"),
    }
}

fn split_cli_args(input: &str) -> Vec<String> {
    let mut args = Vec::new();
    let mut current = String::new();
    let mut in_quote: Option<char> = None;
    let mut chars = input.chars().peekable();

    while let Some(c) = chars.next() {
        match in_quote {
            Some(q) => {
                if c == '\\' {
                    if let Some(next) = chars.next() {
                        current.push(next);
                    }
                } else if c == q {
                    in_quote = None;
                } else {
                    current.push(c);
                }
            }
            None => {
                if c == '"' || c == '\'' {
                    in_quote = Some(c);
                } else if c.is_whitespace() {
                    if !current.is_empty() {
                        args.push(std::mem::take(&mut current));
                    }
                } else {
                    current.push(c);
                }
            }
        }
    }
    if !current.is_empty() {
        args.push(current);
    }
    args
}
