use async_trait::async_trait;
use russh::client::{self, Handle};
use russh_keys::key::PublicKey;
use std::sync::Arc;
use std::time::Duration;
use tokio::io::copy_bidirectional;
use tokio::net::TcpListener;
use tokio::sync::oneshot;

use crate::models::SshTunnelConfig;

struct ClientHandler;

#[async_trait]
impl client::Handler for ClientHandler {
    type Error = russh::Error;

    async fn check_server_key(&mut self, _server_public_key: &PublicKey) -> Result<bool, Self::Error> {
        Ok(true)
    }
}

pub struct SshTunnelHandle {
    pub local_host: String,
    pub local_port: u16,
    shutdown_tx: Option<oneshot::Sender<()>>,
    session: Arc<Handle<ClientHandler>>,
}

impl SshTunnelHandle {
    pub async fn close(mut self) {
        if let Some(tx) = self.shutdown_tx.take() {
            let _ = tx.send(());
        }
        let _ = self
            .session
            .disconnect(russh::Disconnect::ByApplication, "", "en")
            .await;
    }
}

pub async fn create_ssh_tunnel(
    ssh: &SshTunnelConfig,
    target_host: &str,
    target_port: u16,
    timeout_ms: u64,
) -> Result<SshTunnelHandle, String> {
    let config = Arc::new(client::Config {
        inactivity_timeout: Some(Duration::from_secs(600)),
        ..Default::default()
    });

    let addr = format!("{}:{}", ssh.host, if ssh.port == 0 { 22 } else { ssh.port });
    let timeout = Duration::from_millis(timeout_ms.max(3000));

    let mut session = tokio::time::timeout(timeout, client::connect(config, addr.as_str(), ClientHandler))
        .await
        .map_err(|_| format!("SSH 隧道连接超时 ({}:{})", ssh.host, ssh.port))?
        .map_err(|e| format!("SSH 连接失败: {e}"))?;

    let auth_ok = if ssh.auth_type == "privateKey" {
        let key_str = ssh
            .private_key
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .ok_or_else(|| "SSH 私钥内容不能为空".to_string())?;
        let passphrase = ssh.passphrase.as_deref().filter(|s| !s.is_empty());
        let key_pair = russh_keys::decode_secret_key(key_str, passphrase)
            .map_err(|e| format!("解析 SSH 私钥失败: {e}"))?;
        session
            .authenticate_publickey(&ssh.username, Arc::new(key_pair))
            .await
            .map_err(|e| format!("SSH 私钥认证失败: {e}"))?
    } else {
        let pwd = ssh.password.as_deref().unwrap_or("");
        session
            .authenticate_password(&ssh.username, pwd)
            .await
            .map_err(|e| format!("SSH 密码认证失败: {e}"))?
    };

    if !auth_ok {
        return Err("SSH 认证未通过，请检查用户名或密码/私钥".to_string());
    }

    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .map_err(|e| format!("SSH 本地端口转发绑定失败: {e}"))?;
    let local_port = listener
        .local_addr()
        .map_err(|e| format!("获取本地端口失败: {e}"))?
        .port();

    let session_arc = Arc::new(session);
    let session_for_task = Arc::clone(&session_arc);
    let target_host_owned = target_host.to_string();
    let (shutdown_tx, mut shutdown_rx) = oneshot::channel::<()>();

    tokio::spawn(async move {
        loop {
            tokio::select! {
                _ = &mut shutdown_rx => {
                    break;
                }
                accept_res = listener.accept() => {
                    match accept_res {
                        Ok((mut tcp_stream, peer_addr)) => {
                            let sess = Arc::clone(&session_for_task);
                            let t_host = target_host_owned.clone();
                            tokio::spawn(async move {
                                if let Ok(channel) = sess
                                    .channel_open_direct_tcpip(
                                        t_host,
                                        target_port as u32,
                                        "127.0.0.1",
                                        peer_addr.port() as u32,
                                    )
                                    .await
                                {
                                    let mut ssh_stream = channel.into_stream();
                                    let _ = copy_bidirectional(&mut tcp_stream, &mut ssh_stream).await;
                                }
                            });
                        }
                        Err(_) => break,
                    }
                }
            }
        }
    });

    Ok(SshTunnelHandle {
        local_host: "127.0.0.1".to_string(),
        local_port,
        shutdown_tx: Some(shutdown_tx),
        session: session_arc,
    })
}
