use chrono::Utc;
use serde::Serialize;
use serde_json::Value;
use std::{
    io::{Read, Write},
    net::{TcpStream, ToSocketAddrs},
    time::{Duration, Instant},
};

#[derive(Serialize)]
struct ProbeResult {
    host: String,
    port: u16,
    reachable: bool,
    latency_ms: Option<f64>,
    checked_at: String,
    error: Option<String>,
}

#[derive(Serialize)]
struct MinecraftStatus {
    host: String,
    port: u16,
    online: bool,
    latency_ms: Option<f64>,
    version: Option<String>,
    protocol: Option<i64>,
    players_online: Option<u64>,
    players_max: Option<u64>,
    motd: Option<String>,
    checked_at: String,
    error: Option<String>,
}

fn validate_target(host: &str, port: u16, timeout_ms: u64) -> Result<std::net::SocketAddr, String> {
    if host.is_empty() || host.len() > 253 {
        return Err("Host must contain 1–253 characters.".into());
    }
    if port == 0 {
        return Err("Port must be between 1 and 65535.".into());
    }
    if !(500..=5000).contains(&timeout_ms) {
        return Err("Timeout must be between 500 and 5000 ms.".into());
    }
    (host, port).to_socket_addrs()
        .map_err(|e| format!("Could not resolve target: {e}"))?
        .next()
        .ok_or_else(|| "No target address resolved.".to_string())
}

#[tauri::command]
fn probe_target(host: String, port: u16, timeout_ms: u64) -> Result<ProbeResult, String> {
    let host = host.trim().to_string();
    let address = validate_target(&host, port, timeout_ms)?;
    let started = Instant::now();
    let result = TcpStream::connect_timeout(&address, Duration::from_millis(timeout_ms));
    let (reachable, latency_ms, error) = match result {
        Ok(stream) => {
            drop(stream);
            (true, Some(started.elapsed().as_secs_f64() * 1000.0), None)
        }
        Err(e) => (false, None, Some(e.to_string())),
    };
    Ok(ProbeResult {
        host, port, reachable, latency_ms,
        checked_at: Utc::now().to_rfc3339(), error,
    })
}

fn write_varint(mut value: i32, out: &mut Vec<u8>) {
    loop {
        if (value & !0x7F) == 0 {
            out.push(value as u8);
            return;
        }
        out.push(((value & 0x7F) | 0x80) as u8);
        value = ((value as u32) >> 7) as i32;
    }
}

fn read_varint(stream: &mut TcpStream) -> Result<i32, String> {
    let mut result = 0_i32;
    for index in 0..5 {
        let mut byte = [0_u8; 1];
        stream.read_exact(&mut byte).map_err(|e| format!("Minecraft status response failed: {e}"))?;
        result |= ((byte[0] & 0x7F) as i32) << (7 * index);
        if byte[0] & 0x80 == 0 { return Ok(result); }
    }
    Err("Invalid Minecraft packet length.".into())
}

fn write_string(value: &str, out: &mut Vec<u8>) -> Result<(), String> {
    if value.len() > 255 { return Err("Host name is too long for Minecraft status.".into()); }
    write_varint(value.len() as i32, out);
    out.extend_from_slice(value.as_bytes());
    Ok(())
}

fn component_text(value: &Value) -> String {
    match value {
        Value::String(s) => s.clone(),
        Value::Array(items) => items.iter().map(component_text).collect::<Vec<_>>().join(""),
        Value::Object(map) => {
            let mut text = map.get("text").map(component_text).unwrap_or_default();
            if let Some(extra) = map.get("extra") { text.push_str(&component_text(extra)); }
            text
        }
        _ => String::new(),
    }
}

#[tauri::command]
fn minecraft_status(host: String, port: u16, timeout_ms: u64) -> Result<MinecraftStatus, String> {
    let host = host.trim().to_string();
    let address = validate_target(&host, port, timeout_ms)?;
    let timeout = Duration::from_millis(timeout_ms);
    let started = Instant::now();
    let mut stream = TcpStream::connect_timeout(&address, timeout)
        .map_err(|e| format!("Connection failed: {e}"))?;
    stream.set_read_timeout(Some(timeout)).map_err(|e| e.to_string())?;
    stream.set_write_timeout(Some(timeout)).map_err(|e| e.to_string())?;

    // Minecraft Java status handshake (protocol 767 is used as the client protocol marker).
    let mut handshake = Vec::new();
    write_varint(0, &mut handshake);
    write_varint(767, &mut handshake);
    write_string(&host, &mut handshake)?;
    handshake.extend_from_slice(&port.to_be_bytes());
    write_varint(1, &mut handshake);
    let mut packet = Vec::new();
    write_varint(handshake.len() as i32, &mut packet);
    packet.extend_from_slice(&handshake);
    stream.write_all(&packet).map_err(|e| format!("Handshake failed: {e}"))?;

    // Status request packet: packet id 0, no payload.
    stream.write_all(&[1, 0]).map_err(|e| format!("Status request failed: {e}"))?;
    let packet_len = read_varint(&mut stream)?;
    if packet_len <= 0 || packet_len > 1_048_576 {
        return Err("Server returned an invalid status packet size.".into());
    }
    let mut response = vec![0_u8; packet_len as usize];
    stream.read_exact(&mut response).map_err(|e| format!("Could not read status response: {e}"))?;
    let mut cursor = 0_usize;
    let mut packet_id = 0_i32;
    for index in 0..5 {
        let byte = *response.get(cursor).ok_or("Truncated status response.")?;
        cursor += 1;
        packet_id |= ((byte & 0x7F) as i32) << (7 * index);
        if byte & 0x80 == 0 { break; }
        if index == 4 { return Err("Invalid status packet identifier.".into()); }
    }
    if packet_id != 0 { return Err("Unexpected Minecraft status packet.".into()); }
    let mut string_len = 0_i32;
    for index in 0..5 {
        let byte = *response.get(cursor).ok_or("Truncated status JSON length.")?;
        cursor += 1;
        string_len |= ((byte & 0x7F) as i32) << (7 * index);
        if byte & 0x80 == 0 { break; }
        if index == 4 { return Err("Invalid status JSON length.".into()); }
    }
    if string_len < 0 || string_len as usize > response.len().saturating_sub(cursor) {
        return Err("Invalid Minecraft status JSON length.".into());
    }
    let json = std::str::from_utf8(&response[cursor..cursor + string_len as usize])
        .map_err(|_| "Minecraft status response was not valid UTF-8.")?;
    let data: Value = serde_json::from_str(json)
        .map_err(|e| format!("Could not parse Minecraft status: {e}"))?;

    let version = data.pointer("/version/name").and_then(Value::as_str).map(str::to_string);
    let protocol = data.pointer("/version/protocol").and_then(Value::as_i64);
    let players_online = data.pointer("/players/online").and_then(Value::as_u64);
    let players_max = data.pointer("/players/max").and_then(Value::as_u64);
    let motd = data.get("description").map(component_text);
    Ok(MinecraftStatus {
        host, port, online: true,
        latency_ms: Some(started.elapsed().as_secs_f64() * 1000.0),
        version, protocol, players_online, players_max, motd,
        checked_at: Utc::now().to_rfc3339(), error: None,
    })
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![probe_target, minecraft_status])
        .run(tauri::generate_context!())
        .expect("error while running DDOSTOOL");
}
