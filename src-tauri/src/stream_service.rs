use chrono::{Local, Utc};
use futures_util::StreamExt;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use tauri::{AppHandle, Emitter};
use tokio::sync::{oneshot, Mutex};

use crate::models::{MonitorEvent, PubSubMessage};
use crate::redis_manager::{RedisClientKind, RedisManager};

struct PubSubHandle {
    channels: HashSet<String>,
    cmd_tx: Option<tokio::sync::mpsc::UnboundedSender<PubSubCmd>>,
    stop_tx: Option<oneshot::Sender<()>>,
}

enum PubSubCmd {
    Subscribe(String),
    Unsubscribe(String),
}

pub struct StreamService {
    monitors: Mutex<HashMap<String, oneshot::Sender<()>>>,
    pubsubs: Mutex<HashMap<String, PubSubHandle>>,
}

impl StreamService {
    pub fn new() -> Self {
        Self {
            monitors: Mutex::new(HashMap::new()),
            pubsubs: Mutex::new(HashMap::new()),
        }
    }

    pub async fn start_monitor(
        &self,
        app: AppHandle,
        mgr: Arc<RedisManager>,
        connection_id: String,
    ) -> Result<(), String> {
        self.stop_monitor(&connection_id).await;
        let (stop_tx, mut stop_rx) = oneshot::channel::<()>();

        if RedisManager::is_demo(&connection_id) {
            let conn_id = connection_id.clone();
            tokio::spawn(async move {
                let samples = [
                    "\"GET\" \"cloudcall:tenantconfig:0006\"",
                    "\"HGET\" \"cloudcall:conversationonfig\" \"maxIdleSeconds\"",
                    "\"SCAN\" \"0\" \"MATCH\" \"*tenant*\" \"COUNT\" \"500\"",
                    "\"ZADD\" \"cloudcall:metrics:agent_scores\" \"99\" \"agent_1001\"",
                ];
                let mut idx = 0usize;
                loop {
                    tokio::select! {
                        _ = &mut stop_rx => break,
                        _ = tokio::time::sleep(std::time::Duration::from_millis(1500)) => {
                            let evt = MonitorEvent {
                                connection_id: conn_id.clone(),
                                timestamp: Local::now().format("%H:%M:%S").to_string(),
                                db: "1".into(),
                                client: "10.1.7.10:52314".into(),
                                command: samples[idx % samples.len()].to_string(),
                            };
                            idx += 1;
                            let _ = app.emit("redis:monitorEvent", evt);
                        }
                    }
                }
            });
            self.monitors.lock().await.insert(connection_id, stop_tx);
            return Ok(());
        }

        let client = mgr.open_dedicated_standalone(&connection_id).await?;
        let mut monitor = client
            .get_async_monitor()
            .await
            .map_err(|e| format!("启动 MONITOR 失败: {e}"))?;
        monitor
            .monitor()
            .await
            .map_err(|e| format!("发送 MONITOR 命令失败: {e}"))?;

        let conn_id = connection_id.clone();
        tokio::spawn(async move {
            let mut stream = monitor.into_on_message::<String>();
            loop {
                tokio::select! {
                    _ = &mut stop_rx => break,
                    msg = stream.next() => {
                        match msg {
                            Some(line) => {
                                let evt = MonitorEvent {
                                    connection_id: conn_id.clone(),
                                    timestamp: Local::now().format("%H:%M:%S").to_string(),
                                    db: "0".into(),
                                    client: "-".into(),
                                    command: line,
                                };
                                let _ = app.emit("redis:monitorEvent", evt);
                            }
                            _ => break,
                        }
                    }
                }
            }
        });

        self.monitors.lock().await.insert(connection_id, stop_tx);
        Ok(())
    }

    pub async fn stop_monitor(&self, connection_id: &str) {
        if let Some(tx) = self.monitors.lock().await.remove(connection_id) {
            let _ = tx.send(());
        }
    }

    pub async fn subscribe(
        &self,
        app: AppHandle,
        mgr: Arc<RedisManager>,
        connection_id: String,
        channel: String,
    ) -> Result<Vec<String>, String> {
        let mut map = self.pubsubs.lock().await;

        if RedisManager::is_demo(&connection_id) {
            let entry = map.entry(connection_id).or_insert_with(|| PubSubHandle {
                channels: HashSet::new(),
                cmd_tx: None,
                stop_tx: None,
            });
            entry.channels.insert(channel);
            return Ok(entry.channels.iter().cloned().collect());
        }

        if let Some(entry) = map.get_mut(&connection_id) {
            if let Some(tx) = &entry.cmd_tx {
                let _ = tx.send(PubSubCmd::Subscribe(channel.clone()));
            }
            entry.channels.insert(channel);
            return Ok(entry.channels.iter().cloned().collect());
        }

        let client = mgr.open_dedicated_standalone(&connection_id).await?;
        let mut pubsub = client
            .get_async_pubsub()
            .await
            .map_err(|e| format!("启动 PubSub 失败: {e}"))?;
        pubsub
            .subscribe(&channel)
            .await
            .map_err(|e| format!("订阅频道失败: {e}"))?;

        let (cmd_tx, mut cmd_rx) = tokio::sync::mpsc::unbounded_channel::<PubSubCmd>();
        let (stop_tx, mut stop_rx) = oneshot::channel::<()>();
        let conn_id = connection_id.clone();

        tokio::spawn(async move {
            loop {
                let next_msg = {
                    let mut stream = pubsub.on_message();
                    tokio::select! {
                        _ = &mut stop_rx => return,
                        cmd = cmd_rx.recv() => {
                            drop(stream);
                            match cmd {
                                Some(PubSubCmd::Subscribe(ch)) => {
                                    let _ = pubsub.subscribe(ch).await;
                                }
                                Some(PubSubCmd::Unsubscribe(ch)) => {
                                    let _ = pubsub.unsubscribe(ch).await;
                                }
                                None => return,
                            }
                            continue;
                        }
                        item = stream.next() => item,
                    }
                };
                if let Some(msg) = next_msg {
                    let ch = msg.get_channel_name().to_string();
                    let payload: String = msg.get_payload().unwrap_or_default();
                    let _ = app.emit(
                        "redis:pubsubMessage",
                        PubSubMessage {
                            connection_id: conn_id.clone(),
                            channel: ch,
                            message: payload,
                            timestamp: Utc::now().timestamp_millis(),
                        },
                    );
                } else {
                    break;
                }
            }
        });

        let mut channels = HashSet::new();
        channels.insert(channel);
        map.insert(
            connection_id,
            PubSubHandle {
                channels: channels.clone(),
                cmd_tx: Some(cmd_tx),
                stop_tx: Some(stop_tx),
            },
        );
        Ok(channels.into_iter().collect())
    }

    pub async fn unsubscribe(&self, connection_id: &str, channel: &str) -> Result<Vec<String>, String> {
        let mut map = self.pubsubs.lock().await;
        if let Some(entry) = map.get_mut(connection_id) {
            entry.channels.remove(channel);
            if let Some(tx) = &entry.cmd_tx {
                let _ = tx.send(PubSubCmd::Unsubscribe(channel.to_string()));
            }
            return Ok(entry.channels.iter().cloned().collect());
        }
        Ok(vec![])
    }

    pub async fn publish(
        &self,
        app: AppHandle,
        mgr: Arc<RedisManager>,
        connection_id: &str,
        channel: &str,
        message: &str,
    ) -> Result<i64, String> {
        if RedisManager::is_demo(connection_id) {
            let map = self.pubsubs.lock().await;
            let subscribed = map
                .get(connection_id)
                .map(|e| e.channels.contains(channel))
                .unwrap_or(false);
            if subscribed {
                let _ = app.emit(
                    "redis:pubsubMessage",
                    PubSubMessage {
                        connection_id: connection_id.to_string(),
                        channel: channel.to_string(),
                        message: message.to_string(),
                        timestamp: Utc::now().timestamp_millis(),
                    },
                );
            }
            return Ok(if subscribed { 1 } else { 0 });
        }

        let arc = mgr.get_conn_arc(connection_id).await?;
        let mut guard = arc.lock().await;
        match &mut guard.client {
            RedisClientKind::Standalone(c) => redis::cmd("PUBLISH")
                .arg(channel)
                .arg(message)
                .query_async(c)
                .await
                .map_err(|e| format!("发布失败: {e}")),
            RedisClientKind::Cluster(c) => redis::cmd("PUBLISH")
                .arg(channel)
                .arg(message)
                .query_async(c)
                .await
                .map_err(|e| format!("发布失败: {e}")),
        }
    }

    pub async fn cleanup_connection(&self, connection_id: &str) {
        self.stop_monitor(connection_id).await;
        if let Some(mut handle) = self.pubsubs.lock().await.remove(connection_id) {
            if let Some(tx) = handle.stop_tx.take() {
                let _ = tx.send(());
            }
        }
    }
}
