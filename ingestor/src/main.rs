mod config;
mod forwarder;
mod parser;
mod state;

use anyhow::Result;
use chrono::Utc;
use config::{AppEnv, DynamicConfig};
use forwarder::Forwarder;
use parser::parse_syslog_line;
use state::{ObjectStore, SessionStore};
use std::sync::Arc;
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::net::{TcpListener, UdpSocket};
use tokio::sync::{Mutex, RwLock};
use tracing::{error, info, warn};

struct SharedState {
    cfg: RwLock<DynamicConfig>,
    sessions: Mutex<SessionStore>,
    objects: Mutex<ObjectStore>,
    forwarder: Forwarder,
}

async fn handle_line(shared: Arc<SharedState>, line: String, peer_ip: String) {
    let cfg = shared.cfg.read().await.clone();
    let parsed = {
        let mut sessions = shared.sessions.lock().await;
        let mut objects = shared.objects.lock().await;
        parse_syslog_line(&line, &peer_ip, Utc::now(), &cfg, &mut sessions, &mut objects)
    };
    if let Some(event) = parsed {
        shared.forwarder.dispatch(event, cfg).await;
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "mikrotik_syslog_ingestor=info".into()),
        )
        .init();

    let env = AppEnv::from_env();
    let sessions = SessionStore::load(Some(env.state_dir.join("sessions.json")));
    let objects = ObjectStore::load(Some(env.state_dir.join("objects.json")));
    let forwarder = Forwarder::new(env.clone());

    let initial_cfg = forwarder.fetch_config().await.unwrap_or_default();
    let shared = Arc::new(SharedState {
        cfg: RwLock::new(initial_cfg),
        sessions: Mutex::new(sessions),
        objects: Mutex::new(objects),
        forwarder,
    });

    // Periodic config sync from Laravel Web UI
    {
        let s = shared.clone();
        let interval_secs = env.config_sync_secs;
        tokio::spawn(async move {
            let mut ticker = tokio::time::interval(Duration::from_secs(interval_secs));
            loop {
                ticker.tick().await;
                if let Some(new_cfg) = s.forwarder.fetch_config().await {
                    *s.cfg.write().await = new_cfg;
                }
            }
        });
    }

    // UDP syslog listener
    {
        let s = shared.clone();
        let udp_addr = env.udp_addr.clone();
        tokio::spawn(async move {
            match UdpSocket::bind(&udp_addr).await {
                Ok(sock) => {
                    info!("UDP syslog listening on {udp_addr}");
                    let mut buf = vec![0u8; 8192];
                    loop {
                        match sock.recv_from(&mut buf).await {
                            Ok((n, peer)) => {
                                let text = String::from_utf8_lossy(&buf[..n]).to_string();
                                let peer_ip = peer.ip().to_string();
                                for line in text.lines() {
                                    let l = line.trim();
                                    if !l.is_empty() {
                                        tokio::spawn(handle_line(
                                            s.clone(),
                                            l.to_string(),
                                            peer_ip.clone(),
                                        ));
                                    }
                                }
                            }
                            Err(e) => error!("UDP recv error: {e}"),
                        }
                    }
                }
                Err(e) => error!("UDP bind {udp_addr} failed: {e}"),
            }
        });
    }

    // TCP syslog listener
    match TcpListener::bind(&env.tcp_addr).await {
        Ok(listener) => {
            info!("TCP syslog listening on {}", env.tcp_addr);
            loop {
                match listener.accept().await {
                    Ok((stream, peer)) => {
                        let s = shared.clone();
                        let peer_ip = peer.ip().to_string();
                        tokio::spawn(async move {
                            let mut reader = BufReader::new(stream).lines();
                            while let Ok(Some(line)) = reader.next_line().await {
                                if !line.trim().is_empty() {
                                    handle_line(s.clone(), line, peer_ip.clone()).await;
                                }
                            }
                        });
                    }
                    Err(e) => warn!("TCP accept error: {e}"),
                }
            }
        }
        Err(e) => {
            error!("TCP bind {} failed: {e}", env.tcp_addr);
            tokio::signal::ctrl_c().await?;
        }
    }

    Ok(())
}
