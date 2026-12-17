use base64::{engine::general_purpose::STANDARD as B64, Engine as _};
use chrono::Utc;
use std::fs;
use std::path::PathBuf;

use crate::models::{ConnectionConfig, SshTunnelConfig};

pub const DEMO_CONNECTION_ID: &str = "__demo__";

pub fn create_demo_connection() -> ConnectionConfig {
    let now = Utc::now().timestamp_millis();
    ConnectionConfig {
        id: DEMO_CONNECTION_ID.to_string(),
        name: "10.1.8.175 (演示)".to_string(),
        mode: "standalone".to_string(),
        host: "10.1.8.175".to_string(),
        port: 6379,
        cluster_nodes: None,
        username: None,
        password: None,
        db: 1,
        tls: Some(false),
        connect_timeout: Some(10000),
        separator: Some(":".to_string()),
        mark_color: Some("#e5484d".to_string()),
        ssh: None,
        is_demo: Some(true),
        created_at: now,
        updated_at: now,
    }
}

fn encode_secret(val: Option<&String>) -> Option<String> {
    val.filter(|s| !s.is_empty())
        .map(|s| format!("b64:{}", B64.encode(s.as_bytes())))
}

fn decode_secret(val: Option<&String>) -> Option<String> {
    val.map(|s| {
        if let Some(rest) = s.strip_prefix("b64:") {
            B64.decode(rest)
                .ok()
                .and_then(|bytes| String::from_utf8(bytes).ok())
                .unwrap_or_else(|| s.clone())
        } else {
            s.clone()
        }
    })
}

fn encode_config(c: &ConnectionConfig) -> ConnectionConfig {
    let mut copy = c.clone();
    copy.password = encode_secret(c.password.as_ref());
    if let Some(ssh) = &c.ssh {
        copy.ssh = Some(SshTunnelConfig {
            enabled: ssh.enabled,
            host: ssh.host.clone(),
            port: ssh.port,
            username: ssh.username.clone(),
            auth_type: ssh.auth_type.clone(),
            password: encode_secret(ssh.password.as_ref()),
            private_key: encode_secret(ssh.private_key.as_ref()),
            passphrase: encode_secret(ssh.passphrase.as_ref()),
        });
    }
    copy
}

fn decode_config(c: &ConnectionConfig) -> ConnectionConfig {
    let mut copy = c.clone();
    copy.password = decode_secret(c.password.as_ref());
    if let Some(ssh) = &c.ssh {
        copy.ssh = Some(SshTunnelConfig {
            enabled: ssh.enabled,
            host: ssh.host.clone(),
            port: ssh.port,
            username: ssh.username.clone(),
            auth_type: ssh.auth_type.clone(),
            password: decode_secret(ssh.password.as_ref()),
            private_key: decode_secret(ssh.private_key.as_ref()),
            passphrase: decode_secret(ssh.passphrase.as_ref()),
        });
    }
    copy
}

pub struct ConnectionStore {
    file_path: PathBuf,
}

impl ConnectionStore {
    pub fn new(app_data_dir: PathBuf) -> Self {
        Self {
            file_path: app_data_dir.join("connections.json"),
        }
    }

    pub fn list(&self) -> Vec<ConnectionConfig> {
        let mut result = vec![create_demo_connection()];
        if let Ok(raw) = fs::read_to_string(&self.file_path) {
            if let Ok(items) = serde_json::from_str::<Vec<ConnectionConfig>>(&raw) {
                for item in items {
                    if item.id != DEMO_CONNECTION_ID {
                        result.push(decode_config(&item));
                    }
                }
            }
        }
        result
    }

    pub fn save_all(&self, connections: &[ConnectionConfig]) -> Result<(), String> {
        if let Some(parent) = self.file_path.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("创建配置目录失败: {e}"))?;
        }
        let persisted: Vec<ConnectionConfig> = connections
            .iter()
            .filter(|c| c.id != DEMO_CONNECTION_ID && !c.is_demo.unwrap_or(false))
            .map(encode_config)
            .collect();
        let json = serde_json::to_string_pretty(&persisted).map_err(|e| e.to_string())?;
        fs::write(&self.file_path, json).map_err(|e| format!("保存连接配置失败: {e}"))?;
        Ok(())
    }

    pub fn upsert(&self, config: ConnectionConfig) -> Result<Vec<ConnectionConfig>, String> {
        let mut current: Vec<ConnectionConfig> = self
            .list()
            .into_iter()
            .filter(|c| c.id != DEMO_CONNECTION_ID)
            .collect();
        let now = Utc::now().timestamp_millis();
        let mut next = config;
        next.updated_at = now;
        if next.created_at == 0 {
            next.created_at = now;
        }
        if let Some(pos) = current.iter().position(|c| c.id == next.id) {
            current[pos] = next;
        } else {
            current.push(next);
        }
        self.save_all(&current)?;
        Ok(self.list())
    }

    pub fn remove(&self, id: &str) -> Result<Vec<ConnectionConfig>, String> {
        if id == DEMO_CONNECTION_ID {
            return Ok(self.list());
        }
        let current: Vec<ConnectionConfig> = self
            .list()
            .into_iter()
            .filter(|c| c.id != DEMO_CONNECTION_ID && c.id != id)
            .collect();
        self.save_all(&current)?;
        Ok(self.list())
    }
}
