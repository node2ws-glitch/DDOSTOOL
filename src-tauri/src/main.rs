use chrono::Utc;
use serde::Serialize;
use std::{net::{TcpStream, ToSocketAddrs}, time::Instant};

#[derive(Serialize)]
struct ProbeResult {
    host: String,
    port: u16,
    reachable: bool,
    latency_ms: Option<f64>,
    checked_at: String,
    error: Option<String>,
}

#[tauri::command]
fn probe_target(host: String, port: u16, timeout_ms: u64) -> Result<ProbeResult, String> {
    let host = host.trim().to_string();
    if host.is_empty() || host.len() > 253 {
        return Err("Host must contain 1–253 characters.".into());
    }
    if port == 0 {
        return Err("Port must be between 1 and 65535.".into());
    }
    if !(500..=5000).contains(&timeout_ms) {
        return Err("Timeout must be between 500 and 5000 ms.".into());
    }

    let address = (host.as_str(), port)
        .to_socket_addrs()
        .map_err(|e| format!("Could not resolve target: {e}"))?
        .next()
        .ok_or_else(|| "No target address resolved.".to_string())?;

    let started = Instant::now();
    let result = TcpStream::connect_timeout(
        &address,
        std::time::Duration::from_millis(timeout_ms),
    );
    let (reachable, latency_ms, error) = match result {
        Ok(stream) => {
            drop(stream);
            (true, Some(started.elapsed().as_secs_f64() * 1000.0), None)
        }
        Err(e) => (false, None, Some(e.to_string())),
    };

    Ok(ProbeResult {
        host,
        port,
        reachable,
        latency_ms,
        checked_at: Utc::now().to_rfc3339(),
        error,
    })
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![probe_target])
        .run(tauri::generate_context!())
        .expect("error while running DDOSTOOL");
}