use chrono::Utc;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::time::Instant;

use crate::models::{
    CliResult, CreateKeyPayload, DbInfo, HashEntry, KeyDetail, KeyItem, ListEntry, ScanKeysParams,
    ScanKeysResult, ServerStatusSnapshot, SlowLogEntry, ZSetEntry,
};

#[derive(Clone)]
struct DemoRecord {
    data_type: String,
    ttl: i64,
    string_value: Option<String>,
    hash_entries: Option<Vec<HashEntry>>,
    list_entries: Option<Vec<String>>,
    set_members: Option<Vec<String>>,
    zset_entries: Option<Vec<ZSetEntry>>,
}

pub struct DemoRedisStore {
    dbs: BTreeMap<u32, HashMap<String, DemoRecord>>,
}

impl DemoRedisStore {
    pub fn new() -> Self {
        let mut dbs: BTreeMap<u32, HashMap<String, DemoRecord>> = BTreeMap::new();
        let mut db1: HashMap<String, DemoRecord> = HashMap::new();

        let tenant_0006 = serde_json::json!({
            "assistRole": true,
            "callRole": true,
            "callSocketioUrl": "http://10.1.7.10",
            "clientInfo": "mis2.0",
            "clientInfoEnable": true,
            "createby": 2,
            "createtime": 1656656723000i64,
            "id": 30,
            "mediaRole": false,
            "mediaSocketioUrl": "http://10.1.7.211",
            "socketioUrl": "http://10.1.7.10",
            "tenantId": "0006",
            "tenantName": "开发",
            "updateby": 1001402,
            "updatetime": 1710371550000i64,
            "webimSocketioUrl": "http://10.1.7.211",
            "workorder": "flowable3.0",
            "workorderClient": "XING_YI",
            "workorderEnable": true
        });

        db1.insert(
            "cloudcall:tenantconfig:0006".to_string(),
            DemoRecord {
                data_type: "string".to_string(),
                ttl: 310360000,
                string_value: Some(serde_json::to_string_pretty(&tenant_0006).unwrap_or_default()),
                hash_entries: None,
                list_entries: None,
                set_members: None,
                zset_entries: None,
            },
        );

        for id in ["1129", "654012", "654051", "654101", "hanlan"] {
            let val = serde_json::json!({
                "tenantId": id,
                "tenantName": if id == "hanlan" { "瀚蓝环境".to_string() } else { format!("租户_{id}") },
                "callRole": true,
                "workorderEnable": true,
                "socketioUrl": "http://10.1.7.10"
            });
            db1.insert(
                format!("cloudcall:tenantconfig:{id}"),
                DemoRecord {
                    data_type: "string".to_string(),
                    ttl: 86400 * 30,
                    string_value: Some(serde_json::to_string_pretty(&val).unwrap_or_default()),
                    hash_entries: None,
                    list_entries: None,
                    set_members: None,
                    zset_entries: None,
                },
            );
        }

        db1.insert(
            "cloudcall:funnel_limiter:api_gateway".to_string(),
            DemoRecord {
                data_type: "string".to_string(),
                ttl: 3600,
                string_value: Some(
                    serde_json::to_string_pretty(&serde_json::json!({
                        "capacity": 1000,
                        "leakingRate": 50,
                        "leftQuota": 842
                    }))
                    .unwrap_or_default(),
                ),
                hash_entries: None,
                list_entries: None,
                set_members: None,
                zset_entries: None,
            },
        );

        for idx in ["faq_01", "faq_02", "policy_01", "guide_01"] {
            db1.insert(
                format!("cloudcall:kbase:{idx}"),
                DemoRecord {
                    data_type: "string".to_string(),
                    ttl: -1,
                    string_value: Some(
                        serde_json::to_string_pretty(&serde_json::json!({
                            "docId": idx,
                            "status": "published",
                            "version": 3
                        }))
                        .unwrap_or_default(),
                    ),
                    hash_entries: None,
                    list_entries: None,
                    set_members: None,
                    zset_entries: None,
                },
            );
        }

        for i in 1..=10 {
            db1.insert(
                format!("cloudcall:pbxhost:node_{i:02}"),
                DemoRecord {
                    data_type: "string".to_string(),
                    ttl: -1,
                    string_value: Some(
                        serde_json::to_string_pretty(&serde_json::json!({
                            "host": format!("10.1.8.{}", 100 + i),
                            "port": 5060,
                            "activeCalls": i * 3
                        }))
                        .unwrap_or_default(),
                    ),
                    hash_entries: None,
                    list_entries: None,
                    set_members: None,
                    zset_entries: None,
                },
            );
        }

        for i in 1..=24 {
            db1.insert(
                format!("cloudcall:tts-baidu:voice_cache_{i:03}"),
                DemoRecord {
                    data_type: "string".to_string(),
                    ttl: 7200,
                    string_value: Some(format!("tts_audio_token_baidu_{i}_pcm_16k")),
                    hash_entries: None,
                    list_entries: None,
                    set_members: None,
                    zset_entries: None,
                },
            );
        }

        db1.insert(
            "cloudcall:wrap_up_time:default".to_string(),
            DemoRecord {
                data_type: "string".to_string(),
                ttl: -1,
                string_value: Some("30".to_string()),
                hash_entries: None,
                list_entries: None,
                set_members: None,
                zset_entries: None,
            },
        );

        db1.insert(
            "cloudcall:conversationonfig".to_string(),
            DemoRecord {
                data_type: "hash".to_string(),
                ttl: -1,
                string_value: None,
                hash_entries: Some(vec![
                    HashEntry { field: "maxIdleSeconds".into(), value: "300".into() },
                    HashEntry { field: "welcomeMessage".into(), value: "您好，智能客服很高兴为您服务！".into() },
                    HashEntry { field: "enableAiSummary".into(), value: "true".into() },
                    HashEntry { field: "transferQueue".into(), value: "vip_support".into() },
                ]),
                list_entries: None,
                set_members: None,
                zset_entries: None,
            },
        );

        db1.insert(
            "cloudcall:phoneattribution".to_string(),
            DemoRecord {
                data_type: "hash".to_string(),
                ttl: -1,
                string_value: None,
                hash_entries: Some(vec![
                    HashEntry { field: "1380013".into(), value: r#"{"province":"北京","city":"北京","isp":"中国移动"}"#.into() },
                    HashEntry { field: "1391000".into(), value: r#"{"province":"上海","city":"上海","isp":"中国移动"}"#.into() },
                    HashEntry { field: "1860018".into(), value: r#"{"province":"广东","city":"深圳","isp":"中国联通"}"#.into() },
                ]),
                list_entries: None,
                set_members: None,
                zset_entries: None,
            },
        );

        db1.insert(
            "cloudcall:queue:outbound_tasks".to_string(),
            DemoRecord {
                data_type: "list".to_string(),
                ttl: 1800,
                string_value: None,
                hash_entries: None,
                list_entries: Some(vec![
                    "task_9001_hangzhou".into(),
                    "task_9002_shanghai".into(),
                    "task_9003_shenzhen".into(),
                    "task_9004_beijing".into(),
                ]),
                set_members: None,
                zset_entries: None,
            },
        );

        db1.insert(
            "cloudcall:agents:online".to_string(),
            DemoRecord {
                data_type: "set".to_string(),
                ttl: -1,
                string_value: None,
                hash_entries: None,
                list_entries: None,
                set_members: Some(vec![
                    "agent_1001".into(),
                    "agent_1002".into(),
                    "agent_1008".into(),
                    "agent_1024".into(),
                ]),
                zset_entries: None,
            },
        );

        db1.insert(
            "cloudcall:metrics:agent_scores".to_string(),
            DemoRecord {
                data_type: "zset".to_string(),
                ttl: -1,
                string_value: None,
                hash_entries: None,
                list_entries: None,
                set_members: None,
                zset_entries: Some(vec![
                    ZSetEntry { member: "agent_1001".into(), score: 98.5 },
                    ZSetEntry { member: "agent_1008".into(), score: 95.0 },
                    ZSetEntry { member: "agent_1002".into(), score: 91.2 },
                    ZSetEntry { member: "agent_1024".into(), score: 88.0 },
                ]),
            },
        );

        let mut db0: HashMap<String, DemoRecord> = HashMap::new();
        db0.insert(
            "sys:config:version".to_string(),
            DemoRecord {
                data_type: "string".to_string(),
                ttl: -1,
                string_value: Some("2.4.0".to_string()),
                hash_entries: None,
                list_entries: None,
                set_members: None,
                zset_entries: None,
            },
        );
        db0.insert(
            "sys:cache:menu_tree".to_string(),
            DemoRecord {
                data_type: "string".to_string(),
                ttl: 43200,
                string_value: Some(
                    serde_json::to_string_pretty(&serde_json::json!({
                        "items": ["dashboard", "keys", "cli", "monitor"]
                    }))
                    .unwrap_or_default(),
                ),
                hash_entries: None,
                list_entries: None,
                set_members: None,
                zset_entries: None,
            },
        );

        dbs.insert(0, db0);
        dbs.insert(1, db1);
        Self { dbs }
    }

    fn db_map(&self, db: u32) -> Option<&HashMap<String, DemoRecord>> {
        self.dbs.get(&db)
    }

    fn db_map_mut(&mut self, db: u32) -> &mut HashMap<String, DemoRecord> {
        self.dbs.entry(db).or_default()
    }

    pub fn get_databases(&self) -> Vec<DbInfo> {
        (0..16)
            .map(|i| DbInfo {
                db: i,
                keys: self.dbs.get(&i).map(|m| m.len()).unwrap_or(0),
                is_cluster: None,
            })
            .collect()
    }

    pub fn scan_keys(&self, params: &ScanKeysParams) -> ScanKeysResult {
        let Some(map) = self.db_map(params.db) else {
            return ScanKeysResult {
                keys: vec![],
                cursor: "0".into(),
                finished: true,
                total_db_keys: 0,
                scanned_count: 0,
            };
        };

        let kw = params.keyword.trim();
        let pattern = if kw.is_empty() {
            None
        } else if params.exact_match || kw.contains('*') || kw.contains('?') {
            Some(kw.to_string())
        } else {
            Some(format!("*{kw}*"))
        };

        let mut keys: Vec<KeyItem> = map
            .iter()
            .filter(|(k, rec)| {
                if let Some(pat) = &pattern {
                    if !wildcard_match(pat, k) {
                        return false;
                    }
                }
                if params.type_filter != "all" && rec.data_type != params.type_filter {
                    return false;
                }
                true
            })
            .map(|(k, rec)| KeyItem {
                key: k.clone(),
                data_type: rec.data_type.clone(),
                ttl: Some(rec.ttl),
            })
            .collect();

        keys.sort_by(|a, b| a.key.cmp(&b.key));
        ScanKeysResult {
            keys,
            cursor: "0".into(),
            finished: true,
            total_db_keys: map.len(),
            scanned_count: map.len(),
        }
    }

    pub fn get_key_detail(&self, db: u32, key: &str) -> Option<KeyDetail> {
        let rec = self.db_map(db)?.get(key)?;
        match rec.data_type.as_str() {
            "string" => {
                let val = rec.string_value.clone().unwrap_or_default();
                let len = val.len();
                Some(KeyDetail {
                    key: key.to_string(),
                    data_type: "string".into(),
                    ttl: rec.ttl,
                    memory_usage: Some((len + 126) as u64),
                    length: len,
                    string_value: Some(val),
                    hash_entries: None,
                    list_entries: None,
                    set_members: None,
                    zset_entries: None,
                })
            }
            "hash" => {
                let entries = rec.hash_entries.clone().unwrap_or_default();
                Some(KeyDetail {
                    key: key.to_string(),
                    data_type: "hash".into(),
                    ttl: rec.ttl,
                    memory_usage: None,
                    length: entries.len(),
                    string_value: None,
                    hash_entries: Some(entries),
                    list_entries: None,
                    set_members: None,
                    zset_entries: None,
                })
            }
            "list" => {
                let entries: Vec<ListEntry> = rec
                    .list_entries
                    .clone()
                    .unwrap_or_default()
                    .into_iter()
                    .enumerate()
                    .map(|(index, value)| ListEntry { index, value })
                    .collect();
                Some(KeyDetail {
                    key: key.to_string(),
                    data_type: "list".into(),
                    ttl: rec.ttl,
                    memory_usage: None,
                    length: entries.len(),
                    string_value: None,
                    hash_entries: None,
                    list_entries: Some(entries),
                    set_members: None,
                    zset_entries: None,
                })
            }
            "set" => {
                let members = rec.set_members.clone().unwrap_or_default();
                Some(KeyDetail {
                    key: key.to_string(),
                    data_type: "set".into(),
                    ttl: rec.ttl,
                    memory_usage: None,
                    length: members.len(),
                    string_value: None,
                    hash_entries: None,
                    list_entries: None,
                    set_members: Some(members),
                    zset_entries: None,
                })
            }
            "zset" => {
                let mut entries = rec.zset_entries.clone().unwrap_or_default();
                entries.sort_by(|a, b| a.score.partial_cmp(&b.score).unwrap_or(std::cmp::Ordering::Equal));
                Some(KeyDetail {
                    key: key.to_string(),
                    data_type: "zset".into(),
                    ttl: rec.ttl,
                    memory_usage: None,
                    length: entries.len(),
                    string_value: None,
                    hash_entries: None,
                    list_entries: None,
                    set_members: None,
                    zset_entries: Some(entries),
                })
            }
            _ => None,
        }
    }

    pub fn create_key(&mut self, payload: &CreateKeyPayload) {
        let map = self.db_map_mut(payload.db);
        let rec = match payload.data_type.as_str() {
            "string" => DemoRecord {
                data_type: "string".into(),
                ttl: payload.ttl,
                string_value: Some(payload.string_value.clone().unwrap_or_default()),
                hash_entries: None,
                list_entries: None,
                set_members: None,
                zset_entries: None,
            },
            "hash" => DemoRecord {
                data_type: "hash".into(),
                ttl: payload.ttl,
                string_value: None,
                hash_entries: Some(payload.hash_entries.clone().unwrap_or_default()),
                list_entries: None,
                set_members: None,
                zset_entries: None,
            },
            "list" => {
                let mut vals = payload.list_values.clone().unwrap_or_default();
                if payload.list_direction.as_deref() == Some("lpush") {
                    vals.reverse();
                }
                DemoRecord {
                    data_type: "list".into(),
                    ttl: payload.ttl,
                    string_value: None,
                    hash_entries: None,
                    list_entries: Some(vals),
                    set_members: None,
                    zset_entries: None,
                }
            }
            "set" => {
                let set: HashSet<String> = payload.set_members.clone().unwrap_or_default().into_iter().collect();
                DemoRecord {
                    data_type: "set".into(),
                    ttl: payload.ttl,
                    string_value: None,
                    hash_entries: None,
                    list_entries: None,
                    set_members: Some(set.into_iter().collect()),
                    zset_entries: None,
                }
            }
            "zset" => DemoRecord {
                data_type: "zset".into(),
                ttl: payload.ttl,
                string_value: None,
                hash_entries: None,
                list_entries: None,
                set_members: None,
                zset_entries: Some(payload.zset_entries.clone().unwrap_or_default()),
            },
            _ => return,
        };
        map.insert(payload.key.clone(), rec);
    }

    pub fn update_string(&mut self, db: u32, key: &str, value: String) {
        if let Some(rec) = self.db_map_mut(db).get_mut(key) {
            if rec.data_type == "string" {
                rec.string_value = Some(value);
            }
        }
    }

    pub fn set_hash_field(&mut self, db: u32, key: &str, field: String, value: String) {
        if let Some(rec) = self.db_map_mut(db).get_mut(key) {
            if rec.data_type == "hash" {
                let entries = rec.hash_entries.get_or_insert_with(Vec::new);
                if let Some(existing) = entries.iter_mut().find(|e| e.field == field) {
                    existing.value = value;
                } else {
                    entries.push(HashEntry { field, value });
                }
            }
        }
    }

    pub fn del_hash_field(&mut self, db: u32, key: &str, field: &str) {
        if let Some(rec) = self.db_map_mut(db).get_mut(key) {
            if let Some(entries) = rec.hash_entries.as_mut() {
                entries.retain(|e| e.field != field);
            }
        }
    }

    pub fn add_list_item(&mut self, db: u32, key: &str, value: String, direction: &str) {
        if let Some(rec) = self.db_map_mut(db).get_mut(key) {
            if rec.data_type == "list" {
                let list = rec.list_entries.get_or_insert_with(Vec::new);
                if direction == "lpush" {
                    list.insert(0, value);
                } else {
                    list.push(value);
                }
            }
        }
    }

    pub fn set_list_item(&mut self, db: u32, key: &str, index: usize, value: String) {
        if let Some(rec) = self.db_map_mut(db).get_mut(key) {
            if let Some(list) = rec.list_entries.as_mut() {
                if index < list.len() {
                    list[index] = value;
                }
            }
        }
    }

    pub fn del_list_item(&mut self, db: u32, key: &str, index: usize) {
        if let Some(rec) = self.db_map_mut(db).get_mut(key) {
            if let Some(list) = rec.list_entries.as_mut() {
                if index < list.len() {
                    list.remove(index);
                }
            }
        }
    }

    pub fn add_set_member(&mut self, db: u32, key: &str, member: String) {
        if let Some(rec) = self.db_map_mut(db).get_mut(key) {
            if rec.data_type == "set" {
                let members = rec.set_members.get_or_insert_with(Vec::new);
                if !members.contains(&member) {
                    members.push(member);
                }
            }
        }
    }

    pub fn del_set_member(&mut self, db: u32, key: &str, member: &str) {
        if let Some(rec) = self.db_map_mut(db).get_mut(key) {
            if let Some(members) = rec.set_members.as_mut() {
                members.retain(|m| m != member);
            }
        }
    }

    pub fn set_zset_member(&mut self, db: u32, key: &str, member: String, score: f64) {
        if let Some(rec) = self.db_map_mut(db).get_mut(key) {
            if rec.data_type == "zset" {
                let entries = rec.zset_entries.get_or_insert_with(Vec::new);
                if let Some(existing) = entries.iter_mut().find(|e| e.member == member) {
                    existing.score = score;
                } else {
                    entries.push(ZSetEntry { member, score });
                }
            }
        }
    }

    pub fn del_zset_member(&mut self, db: u32, key: &str, member: &str) {
        if let Some(rec) = self.db_map_mut(db).get_mut(key) {
            if let Some(entries) = rec.zset_entries.as_mut() {
                entries.retain(|e| e.member != member);
            }
        }
    }

    pub fn set_ttl(&mut self, db: u32, key: &str, ttl: i64) {
        if let Some(rec) = self.db_map_mut(db).get_mut(key) {
            rec.ttl = ttl;
        }
    }

    pub fn rename_key(&mut self, db: u32, old_key: &str, new_key: &str) {
        let map = self.db_map_mut(db);
        if let Some(rec) = map.remove(old_key) {
            map.insert(new_key.to_string(), rec);
        }
    }

    pub fn delete_keys(&mut self, db: u32, keys: &[String]) -> usize {
        let map = self.db_map_mut(db);
        let mut count = 0;
        for k in keys {
            if map.remove(k).is_some() {
                count += 1;
            }
        }
        count
    }

    pub fn get_status(&self) -> ServerStatusSnapshot {
        let total_keys: usize = self.dbs.values().map(|m| m.len()).sum();
        let tick = Utc::now().timestamp() as u64;
        let ops = 4 + (tick % 5);
        let clients = 218 + (tick % 6);
        let mem_bytes = 15_393_000 + (tick % 5) * 4096;
        let mem_mb = format!("{:.2} MB", mem_bytes as f64 / 1024.0 / 1024.0);

        let mut sections = HashMap::new();
        sections.insert(
            "Server".into(),
            HashMap::from([
                ("redis_version".into(), "6.2.7".into()),
                ("redis_mode".into(), "standalone".into()),
                ("os".into(), "Linux 5.15.0-x86_64".into()),
                ("tcp_port".into(), "6379".into()),
                ("uptime_in_days".into(), "28".into()),
            ]),
        );
        sections.insert(
            "Clients".into(),
            HashMap::from([
                ("connected_clients".into(), clients.to_string()),
                ("blocked_clients".into(), "0".into()),
            ]),
        );
        sections.insert(
            "Memory".into(),
            HashMap::from([
                ("used_memory_human".into(), mem_mb.clone()),
                ("used_memory_peak_human".into(), "18.42 MB".into()),
                ("mem_fragmentation_ratio".into(), "1.12".into()),
            ]),
        );

        ServerStatusSnapshot {
            timestamp: Utc::now().timestamp_millis(),
            host: "10.1.8.175:6379".into(),
            version: "v6.2.7".into(),
            mode: "standalone".into(),
            role: "master".into(),
            uptime_days: 28,
            uptime_seconds: 28 * 86400 + 3600,
            connected_clients: clients,
            total_keys,
            used_memory_bytes: mem_bytes,
            used_memory_human: mem_mb,
            ops_per_sec: ops,
            net_input_kbps: ((0.12 + (tick % 4) as f64 * 0.05) * 100.0).round() / 100.0,
            net_output_kbps: ((0.28 + (tick % 5) as f64 * 0.08) * 100.0).round() / 100.0,
            info_sections: sections,
            cluster_nodes: None,
        }
    }

    pub fn get_slow_log(&self) -> Vec<SlowLogEntry> {
        let now = Utc::now().timestamp();
        vec![
            SlowLogEntry {
                id: 104,
                timestamp: now - 120,
                duration_us: 15420,
                command: "SCAN 0 MATCH *cloudcall* COUNT 1000".into(),
                client_addr: "10.1.7.10:52314".into(),
            },
            SlowLogEntry {
                id: 103,
                timestamp: now - 480,
                duration_us: 11205,
                command: "HGETALL cloudcall:phoneattribution".into(),
                client_addr: "10.1.7.211:44102".into(),
            },
            SlowLogEntry {
                id: 102,
                timestamp: now - 1850,
                duration_us: 24800,
                command: "SMEMBERS cloudcall:agents:online".into(),
                client_addr: "10.1.7.10:51980".into(),
            },
        ]
    }

    pub fn run_cli(&self, db: u32, raw_command: &str) -> CliResult {
        let start = Instant::now();
        let parts: Vec<String> = raw_command
            .split_whitespace()
            .map(|s| s.trim_matches('"').trim_matches('\'').to_string())
            .collect();
        if parts.is_empty() {
            return CliResult { ok: true, output: String::new(), duration_ms: 0 };
        }
        let cmd = parts[0].to_uppercase();
        let arg1 = parts.get(1).map(|s| s.as_str()).unwrap_or("");
        let map = self.db_map(db);

        let output = match cmd.as_str() {
            "PING" => "PONG".to_string(),
            "DBSIZE" => format!("(integer) {}", map.map(|m| m.len()).unwrap_or(0)),
            "GET" if !arg1.is_empty() => map
                .and_then(|m| m.get(arg1))
                .and_then(|r| r.string_value.as_ref())
                .map(|v| format!("\"{v}\""))
                .unwrap_or_else(|| "(nil)".into()),
            "KEYS" => {
                let pat = if arg1.is_empty() { "*" } else { arg1 };
                let mut matched: Vec<String> = map
                    .map(|m| {
                        m.keys()
                            .filter(|k| wildcard_match(pat, k))
                            .cloned()
                            .collect()
                    })
                    .unwrap_or_default();
                matched.sort();
                if matched.is_empty() {
                    "(empty array)".into()
                } else {
                    matched
                        .iter()
                        .enumerate()
                        .map(|(i, k)| format!("{}) \"{k}\"", i + 1))
                        .collect::<Vec<_>>()
                        .join("\n")
                }
            }
            "INFO" => "# Server\nredis_version:6.2.7\nredis_mode:standalone\nuptime_in_days:28".into(),
            _ => format!("OK (Demo 模式已执行: {raw_command})"),
        };

        CliResult {
            ok: true,
            output,
            duration_ms: start.elapsed().as_millis() as u64,
        }
    }
}

pub fn wildcard_match(pattern: &str, text: &str) -> bool {
    let p: Vec<char> = pattern.to_lowercase().chars().collect();
    let t: Vec<char> = text.to_lowercase().chars().collect();
    let (mut pi, mut ti) = (0usize, 0usize);
    let (mut star_p, mut star_t) = (None, 0usize);

    while ti < t.len() {
        if pi < p.len() && (p[pi] == '?' || p[pi] == t[ti]) {
            pi += 1;
            ti += 1;
        } else if pi < p.len() && p[pi] == '*' {
            star_p = Some(pi);
            star_t = ti;
            pi += 1;
        } else if let Some(sp) = star_p {
            pi = sp + 1;
            star_t += 1;
            ti = star_t;
        } else {
            return false;
        }
    }
    while pi < p.len() && p[pi] == '*' {
        pi += 1;
    }
    pi == p.len()
}
