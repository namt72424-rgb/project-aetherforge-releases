// Copyright (c) 2026 Project Aetherforge. All Rights Reserved. Proprietary Closed-Source Software.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use base64::engine::general_purpose::STANDARD as BASE64_STANDARD;
use base64::Engine;
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use flate2::Compression;
use serde::Serialize;
use sha1::{Digest, Sha1};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream, UdpSocket};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread;
use std::time::{Duration, SystemTime};

const WS_MAGIC_GUID: &str = "258EAFA5-E914-47DA-95CA-C5AB0DC85B11";
const DEFAULT_LAN_PORT: u16 = 5174;
const MAX_HTTP_HEADER_BYTES: usize = 16 * 1024;
const MAX_WS_PAYLOAD_BYTES: usize = 8 * 1024 * 1024;
const MAX_SLOT_ID_LEN: usize = 64;
const MAX_ROOM_LEN: usize = 24;

static LAN_SERVER_STATE: OnceLock<Mutex<Option<(u16, String)>>> = OnceLock::new();
static NEXT_PEER_ID: AtomicU64 = AtomicU64::new(1);
static NEXT_TMP_ID: AtomicU64 = AtomicU64::new(1);

#[derive(Debug, Clone, Serialize)]
pub struct SystemSpecs {
    pub os: String,
    pub arch: String,
    pub cpu_cores: usize,
    pub total_ram_gb: f64,
}

fn app_data_root() -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        if let Ok(appdata) = std::env::var("APPDATA") {
            if !appdata.trim().is_empty() {
                return PathBuf::from(appdata).join("Aetherforge");
            }
        }
        if let Ok(local_appdata) = std::env::var("LOCALAPPDATA") {
            if !local_appdata.trim().is_empty() {
                return PathBuf::from(local_appdata).join("Aetherforge");
            }
        }
        if let Ok(profile) = std::env::var("USERPROFILE") {
            if !profile.trim().is_empty() {
                return PathBuf::from(profile).join("AppData").join("Roaming").join("Aetherforge");
            }
        }
    }

    #[cfg(target_os = "macos")]
    {
        if let Ok(home) = std::env::var("HOME") {
            if !home.trim().is_empty() {
                return PathBuf::from(home)
                    .join("Library")
                    .join("Application Support")
                    .join("Aetherforge");
            }
        }
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    {
        if let Ok(xdg) = std::env::var("XDG_DATA_HOME") {
            if !xdg.trim().is_empty() {
                return PathBuf::from(xdg).join("Aetherforge");
            }
        }
        if let Ok(home) = std::env::var("HOME") {
            if !home.trim().is_empty() {
                return PathBuf::from(home)
                    .join(".local")
                    .join("share")
                    .join("Aetherforge");
            }
        }
    }

    PathBuf::from("aetherforge_data")
}

fn worlds_dir() -> Result<PathBuf, String> {
    let dir = app_data_root().join("worlds");
    fs::create_dir_all(&dir).map_err(|e| format!("Failed to create worlds directory: {e}"))?;
    Ok(dir)
}

fn blueprints_dir() -> Result<PathBuf, String> {
    let dir = app_data_root().join("blueprints");
    fs::create_dir_all(&dir).map_err(|e| format!("Failed to create blueprints directory: {e}"))?;
    Ok(dir)
}

fn sanitize_slot_id(raw: &str) -> Result<String, String> {
    let cleaned: String = raw
        .trim()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .take(MAX_SLOT_ID_LEN)
        .collect();
    if cleaned.is_empty() {
        return Err("Invalid world slot id: must contain ASCII alphanumeric characters".to_string());
    }
    Ok(cleaned)
}

fn sanitize_blueprint_filename(raw: &str) -> Result<String, String> {
    let base = Path::new(raw.trim())
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("blueprint.aether.json");
    let mut cleaned: String = base
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    cleaned = cleaned.trim_matches('.').to_string();
    if cleaned.is_empty() {
        cleaned = "blueprint.aether.json".to_string();
    }
    if !cleaned.to_ascii_lowercase().ends_with(".json") {
        cleaned.push_str(".aether.json");
    }
    if cleaned.len() > 120 {
        cleaned.truncate(120);
        if !cleaned.to_ascii_lowercase().ends_with(".json") {
            cleaned.push_str(".json");
        }
    }
    Ok(cleaned)
}

fn validate_safe_disk_path(raw: &str) -> Result<PathBuf, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("File path must not be empty".to_string());
    }
    let path = PathBuf::from(trimmed);
    for component in path.components() {
        if matches!(component, Component::ParentDir) {
            return Err("Path traversal ('..') is not allowed".to_string());
        }
    }
    Ok(path)
}

fn atomic_write_bytes(target: &Path, bytes: &[u8]) -> Result<(), String> {
    let parent = target
        .parent()
        .ok_or_else(|| "Target path has no parent directory".to_string())?;
    fs::create_dir_all(parent).map_err(|e| format!("Failed to create parent directory: {e}"))?;
    let file_name = target
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("temp");
    let tmp_id = NEXT_TMP_ID.fetch_add(1, Ordering::Relaxed);
    let tmp_path = parent.join(format!(".{file_name}.tmp.{}.{}", std::process::id(), tmp_id));
    fs::write(&tmp_path, bytes).map_err(|e| format!("Failed to write temporary file: {e}"))?;
    if let Err(err) = fs::rename(&tmp_path, target) {
        let _ = fs::remove_file(&tmp_path);
        return Err(format!("Failed to finalize file write: {err}"));
    }
    Ok(())
}

fn gzip_compress(text: &str) -> Result<Vec<u8>, String> {
    let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
    encoder
        .write_all(text.as_bytes())
        .map_err(|e| format!("Gzip compression write error: {e}"))?;
    encoder
        .finish()
        .map_err(|e| format!("Gzip compression finish error: {e}"))
}

fn gzip_decompress(bytes: &[u8]) -> Result<String, String> {
    let mut decoder = GzDecoder::new(bytes);
    let mut out = String::new();
    decoder
        .read_to_string(&mut out)
        .map_err(|e| format!("Gzip decompression error: {e}"))?;
    Ok(out)
}

fn read_world_slot_from_dir(dir: &Path, slot_id: &str) -> Result<Option<String>, String> {
    let gz_path = dir.join(format!("{slot_id}.aetherworld.gz"));
    if gz_path.is_file() {
        let bytes = fs::read(&gz_path).map_err(|e| format!("Failed to read world archive: {e}"))?;
        return gzip_decompress(&bytes).map(Some);
    }
    let json_path = dir.join(format!("{slot_id}.json"));
    if json_path.is_file() {
        let text =
            fs::read_to_string(&json_path).map_err(|e| format!("Failed to read world json: {e}"))?;
        return Ok(Some(text));
    }
    Ok(None)
}

fn read_total_ram_gb() -> f64 {
    #[cfg(target_os = "linux")]
    {
        if let Ok(meminfo) = fs::read_to_string("/proc/meminfo") {
            for line in meminfo.lines() {
                if let Some(rest) = line.strip_prefix("MemTotal:") {
                    let kb_str = rest.trim().split_whitespace().next().unwrap_or("");
                    if let Ok(kb) = kb_str.parse::<f64>() {
                        let gb = kb / (1024.0 * 1024.0);
                        return (gb * 10.0).round() / 10.0;
                    }
                }
            }
        }
    }

    #[cfg(target_os = "macos")]
    {
        if let Ok(output) = std::process::Command::new("sysctl")
            .args(["-n", "hw.memsize"])
            .output()
        {
            if output.status.success() {
                if let Ok(raw) = String::from_utf8(output.stdout) {
                    if let Ok(bytes) = raw.trim().parse::<f64>() {
                        let gb = bytes / (1024.0 * 1024.0 * 1024.0);
                        return (gb * 10.0).round() / 10.0;
                    }
                }
            }
        }
    }

    0.0
}

fn detect_lan_ipv4() -> String {
    let probe_targets = ["10.255.255.255:1", "8.8.8.8:80"];
    for target in probe_targets {
        if let Ok(socket) = UdpSocket::bind("0.0.0.0:0") {
            if socket.connect(target).is_ok() {
                if let Ok(addr) = socket.local_addr() {
                    if let std::net::IpAddr::V4(ipv4) = addr.ip() {
                        if !ipv4.is_unspecified() && !ipv4.is_loopback() {
                            return ipv4.to_string();
                        }
                    }
                }
            }
        }
    }
    "127.0.0.1".to_string()
}

fn collect_lan_ipv4_list() -> Vec<String> {
    let primary = detect_lan_ipv4();
    let mut ips = vec![primary];
    ips.retain(|ip| !ip.is_empty());
    ips.dedup();
    ips
}

fn normalize_room_code(raw: &str) -> String {
    let cleaned: String = raw
        .trim()
        .to_ascii_uppercase()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-')
        .take(MAX_ROOM_LEN)
        .collect();
    if cleaned.is_empty() {
        "DEFAULT".to_string()
    } else {
        cleaned
    }
}

fn compute_ws_accept(key: &str) -> String {
    let mut hasher = Sha1::new();
    hasher.update(key.trim().as_bytes());
    hasher.update(WS_MAGIC_GUID.as_bytes());
    BASE64_STANDARD.encode(hasher.finalize())
}

fn encode_ws_frame(opcode: u8, payload: &[u8]) -> Vec<u8> {
    let len = payload.len();
    let mut frame = Vec::with_capacity(len + 10);
    frame.push(0x80 | (opcode & 0x0f));
    if len <= 125 {
        frame.push(len as u8);
    } else if len <= u16::MAX as usize {
        frame.push(126);
        frame.extend_from_slice(&(len as u16).to_be_bytes());
    } else {
        frame.push(127);
        frame.extend_from_slice(&(len as u64).to_be_bytes());
    }
    frame.extend_from_slice(payload);
    frame
}

struct BufferedConn {
    stream: TcpStream,
    buf: Vec<u8>,
    pos: usize,
}

impl BufferedConn {
    fn new(stream: TcpStream) -> Self {
        Self {
            stream,
            buf: Vec::with_capacity(2048),
            pos: 0,
        }
    }

    fn read_exact_bytes(&mut self, count: usize) -> std::io::Result<Vec<u8>> {
        let mut out = vec![0u8; count];
        let mut filled = 0;

        let buffered = self.buf.len().saturating_sub(self.pos);
        if buffered > 0 {
            let take = buffered.min(count);
            out[..take].copy_from_slice(&self.buf[self.pos..self.pos + take]);
            self.pos += take;
            filled += take;
            if self.pos == self.buf.len() {
                self.buf.clear();
                self.pos = 0;
            }
        }

        if filled < count {
            self.stream.read_exact(&mut out[filled..])?;
        }
        Ok(out)
    }

    fn read_http_head(&mut self) -> std::io::Result<Option<String>> {
        let mut tmp = [0u8; 1024];
        loop {
            if let Some(end_idx) = find_header_end(&self.buf[self.pos..]) {
                let abs_end = self.pos + end_idx;
                let head_bytes = &self.buf[self.pos..abs_end];
                let head = String::from_utf8_lossy(head_bytes).into_owned();
                self.pos = abs_end + 4;
                if self.pos == self.buf.len() {
                    self.buf.clear();
                    self.pos = 0;
                }
                return Ok(Some(head));
            }
            if self.buf.len().saturating_sub(self.pos) >= MAX_HTTP_HEADER_BYTES {
                return Ok(None);
            }
            let n = self.stream.read(&mut tmp)?;
            if n == 0 {
                return Ok(None);
            }
            self.buf.extend_from_slice(&tmp[..n]);
        }
    }
}

fn find_header_end(bytes: &[u8]) -> Option<usize> {
    bytes.windows(4).position(|w| w == b"\r\n\r\n")
}

struct WsFrame {
    fin: bool,
    opcode: u8,
    payload: Vec<u8>,
}

fn read_ws_frame(conn: &mut BufferedConn) -> std::io::Result<Option<WsFrame>> {
    let header = match conn.read_exact_bytes(2) {
        Ok(bytes) => bytes,
        Err(err) if err.kind() == std::io::ErrorKind::UnexpectedEof => return Ok(None),
        Err(err) => return Err(err),
    };

    let fin = (header[0] & 0x80) != 0;
    let opcode = header[0] & 0x0f;
    let masked = (header[1] & 0x80) != 0;
    let mut payload_len = (header[1] & 0x7f) as u64;

    if payload_len == 126 {
        let ext = conn.read_exact_bytes(2)?;
        payload_len = u16::from_be_bytes([ext[0], ext[1]]) as u64;
    } else if payload_len == 127 {
        let ext = conn.read_exact_bytes(8)?;
        payload_len = u64::from_be_bytes([
            ext[0], ext[1], ext[2], ext[3], ext[4], ext[5], ext[6], ext[7],
        ]);
    }

    if payload_len > MAX_WS_PAYLOAD_BYTES as u64 {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "WebSocket frame exceeds maximum allowed size",
        ));
    }

    let mask = if masked {
        let m = conn.read_exact_bytes(4)?;
        Some([m[0], m[1], m[2], m[3]])
    } else {
        None
    };

    let mut payload = if payload_len > 0 {
        conn.read_exact_bytes(payload_len as usize)?
    } else {
        Vec::new()
    };

    if let Some(m) = mask {
        for (i, byte) in payload.iter_mut().enumerate() {
            *byte ^= m[i & 3];
        }
    }

    Ok(Some(WsFrame {
        fin,
        opcode,
        payload,
    }))
}

type PeerWriter = Arc<Mutex<TcpStream>>;
type RoomMap = HashMap<String, Vec<(u64, PeerWriter)>>;

fn add_peer_to_room(rooms: &Arc<Mutex<RoomMap>>, room: &str, peer_id: u64, writer: PeerWriter) {
    if let Ok(mut guard) = rooms.lock() {
        guard
            .entry(room.to_string())
            .or_default()
            .push((peer_id, writer));
    }
}

fn remove_peer_from_room(rooms: &Arc<Mutex<RoomMap>>, room: &str, peer_id: u64) {
    if let Ok(mut guard) = rooms.lock() {
        if let Some(list) = guard.get_mut(room) {
            list.retain(|(id, _)| *id != peer_id);
            if list.is_empty() {
                guard.remove(room);
            }
        }
    }
}

fn broadcast_to_room(
    rooms: &Arc<Mutex<RoomMap>>,
    room: &str,
    sender_id: u64,
    opcode: u8,
    payload: &[u8],
) {
    let recipients: Vec<(u64, PeerWriter)> = match rooms.lock() {
        Ok(guard) => guard
            .get(room)
            .map(|list| {
                list.iter()
                    .filter(|(id, _)| *id != sender_id)
                    .map(|(id, w)| (*id, Arc::clone(w)))
                    .collect()
            })
            .unwrap_or_default(),
        Err(_) => return,
    };

    if recipients.is_empty() {
        return;
    }

    let frame = encode_ws_frame(opcode, payload);
    let mut dead_ids = Vec::new();
    for (id, writer) in recipients {
        let write_ok = match writer.lock() {
            Ok(mut stream) => stream.write_all(&frame).and_then(|_| stream.flush()).is_ok(),
            Err(_) => false,
        };
        if !write_ok {
            dead_ids.push(id);
        }
    }

    if !dead_ids.is_empty() {
        if let Ok(mut guard) = rooms.lock() {
            if let Some(list) = guard.get_mut(room) {
                list.retain(|(id, _)| !dead_ids.contains(id));
                if list.is_empty() {
                    guard.remove(room);
                }
            }
        }
    }
}

fn send_http_response(
    stream: &mut TcpStream,
    status: &str,
    content_type: &str,
    extra_headers: &str,
    body: &[u8],
) {
    let response = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n{extra_headers}\r\n",
        body.len()
    );
    let _ = stream.write_all(response.as_bytes());
    if !body.is_empty() {
        let _ = stream.write_all(body);
    }
    let _ = stream.flush();
}

fn handle_lan_client(stream: TcpStream, port: u16, rooms: Arc<Mutex<RoomMap>>) {
    let _ = stream.set_nodelay(true);
    let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(10)));

    let mut conn = BufferedConn::new(stream);
    let head = match conn.read_http_head() {
        Ok(Some(h)) => h,
        _ => return,
    };

    let mut lines = head.split("\r\n");
    let request_line = match lines.next() {
        Some(line) => line,
        None => return,
    };

    let mut parts = request_line.split_whitespace();
    let method = parts.next().unwrap_or("");
    let raw_target = parts.next().unwrap_or("/");
    let pathname = raw_target.split('?').next().unwrap_or("/");

    let mut headers = HashMap::new();
    for line in lines {
        if let Some((k, v)) = line.split_once(':') {
            headers.insert(k.trim().to_ascii_lowercase(), v.trim().to_string());
        }
    }

    if pathname == "/aether-lan-info" {
        if method == "OPTIONS" {
            send_http_response(
                &mut conn.stream,
                "204 No Content",
                "text/plain",
                "Access-Control-Allow-Origin: *\r\nAccess-Control-Allow-Methods: GET, OPTIONS\r\nCache-Control: no-store\r\n",
                b"",
            );
            return;
        }
        if method == "GET" {
            let payload = serde_json::json!({
                "lanIps": collect_lan_ipv4_list(),
                "port": port,
            })
            .to_string();
            send_http_response(
                &mut conn.stream,
                "200 OK",
                "application/json; charset=utf-8",
                "Access-Control-Allow-Origin: *\r\nCache-Control: no-store\r\n",
                payload.as_bytes(),
            );
            return;
        }
    }

    let is_upgrade = headers
        .get("upgrade")
        .map(|v| v.eq_ignore_ascii_case("websocket"))
        .unwrap_or(false);
    let ws_key = headers.get("sec-websocket-key").cloned();

    if method == "GET" && pathname.starts_with("/aether-lan") && is_upgrade {
        if let Some(key) = ws_key {
            let accept = compute_ws_accept(&key);
            let handshake = format!(
                "HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: {accept}\r\n\r\n"
            );
            if conn.stream.write_all(handshake.as_bytes()).is_err() || conn.stream.flush().is_err() {
                return;
            }

            let _ = conn.stream.set_read_timeout(None);
            let writer_stream = match conn.stream.try_clone() {
                Ok(cloned) => cloned,
                Err(_) => return,
            };
            let writer = Arc::new(Mutex::new(writer_stream));
            let peer_id = NEXT_PEER_ID.fetch_add(1, Ordering::Relaxed);
            let mut current_room = "DEFAULT".to_string();
            add_peer_to_room(&rooms, &current_room, peer_id, Arc::clone(&writer));

            let mut frag_opcode: Option<u8> = None;
            let mut frag_buf: Vec<u8> = Vec::new();

            loop {
                let frame = match read_ws_frame(&mut conn) {
                    Ok(Some(f)) => f,
                    Ok(None) | Err(_) => break,
                };

                match frame.opcode {
                    0x8 => {
                        let close_frame = encode_ws_frame(0x8, &[]);
                        if let Ok(mut w) = writer.lock() {
                            let _ = w.write_all(&close_frame);
                            let _ = w.flush();
                        }
                        break;
                    }
                    0x9 => {
                        let pong_frame = encode_ws_frame(0xA, &frame.payload);
                        if let Ok(mut w) = writer.lock() {
                            if w.write_all(&pong_frame).and_then(|_| w.flush()).is_err() {
                                break;
                            }
                        }
                    }
                    0xA => {
                        // Pong frame requires no response.
                    }
                    0x0 | 0x1 | 0x2 => {
                        let effective_opcode = if frame.opcode == 0x0 {
                            match frag_opcode {
                                Some(op) => op,
                                None => continue,
                            }
                        } else if !frame.fin {
                            frag_opcode = Some(frame.opcode);
                            frag_buf.clear();
                            if frame.payload.len() > MAX_WS_PAYLOAD_BYTES {
                                break;
                            }
                            frag_buf.extend_from_slice(&frame.payload);
                            continue;
                        } else {
                            frame.opcode
                        };

                        let full_payload = if frame.opcode == 0x0 {
                            if frag_buf.len().saturating_add(frame.payload.len()) > MAX_WS_PAYLOAD_BYTES {
                                break;
                            }
                            frag_buf.extend_from_slice(&frame.payload);
                            if !frame.fin {
                                continue;
                            }
                            frag_opcode = None;
                            std::mem::take(&mut frag_buf)
                        } else {
                            frame.payload
                        };

                        if effective_opcode == 0x2 {
                            broadcast_to_room(&rooms, &current_room, peer_id, 0x2, &full_payload);
                        } else if effective_opcode == 0x1 {
                            if let Ok(text) = std::str::from_utf8(&full_payload) {
                                if let Ok(parsed) = serde_json::from_str::<serde_json::Value>(text) {
                                    if parsed.get("type").and_then(|v| v.as_str()) == Some("join_room") {
                                        if let Some(room_val) = parsed.get("room").and_then(|v| v.as_str()) {
                                            let next_room = normalize_room_code(room_val);
                                            if next_room != current_room {
                                                remove_peer_from_room(&rooms, &current_room, peer_id);
                                                current_room = next_room;
                                                add_peer_to_room(
                                                    &rooms,
                                                    &current_room,
                                                    peer_id,
                                                    Arc::clone(&writer),
                                                );
                                            }
                                        }
                                    }
                                    broadcast_to_room(&rooms, &current_room, peer_id, 0x1, text.as_bytes());
                                }
                            }
                        }
                    }
                    _ => {}
                }
            }

            remove_peer_from_room(&rooms, &current_room, peer_id);
            return;
        }
    }

    send_http_response(
        &mut conn.stream,
        "404 Not Found",
        "application/json; charset=utf-8",
        "Cache-Control: no-store\r\n",
        br#"{"error":"Not Found"}"#,
    );
}

#[tauri::command]
fn save_world_file(slot_id: String, content: String) -> Result<bool, String> {
    let safe_id = sanitize_slot_id(&slot_id)?;
    let dir = worlds_dir()?;
    let target = dir.join(format!("{safe_id}.aetherworld.gz"));
    let compressed = gzip_compress(&content)?;
    atomic_write_bytes(&target, &compressed)?;
    Ok(true)
}

#[tauri::command]
fn load_world_file(slot_id: String) -> Result<Option<String>, String> {
    let safe_id = sanitize_slot_id(&slot_id)?;
    let dir = worlds_dir()?;
    read_world_slot_from_dir(&dir, &safe_id)
}

#[tauri::command]
fn list_saved_worlds() -> Result<Vec<String>, String> {
    let dir = worlds_dir()?;
    let entries = fs::read_dir(&dir).map_err(|e| format!("Failed to list worlds directory: {e}"))?;
    let mut seen_slots = HashSet::new();
    let mut gz_slots = Vec::new();
    let mut json_slots = Vec::new();

    for entry in entries.flatten() {
        let name = match entry.file_name().to_str() {
            Some(n) => n.to_string(),
            None => continue,
        };
        if let Some(stem) = name.strip_suffix(".aetherworld.gz") {
            if let Ok(safe) = sanitize_slot_id(stem) {
                gz_slots.push(safe);
            }
        } else if let Some(stem) = name.strip_suffix(".json") {
            if let Ok(safe) = sanitize_slot_id(stem) {
                json_slots.push(safe);
            }
        }
    }

    let mut worlds = Vec::new();
    for slot in gz_slots.into_iter().chain(json_slots.into_iter()) {
        if !seen_slots.insert(slot.clone()) {
            continue;
        }
        if let Ok(Some(raw)) = read_world_slot_from_dir(&dir, &slot) {
            if let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw) {
                if val.get("id").and_then(|v| v.as_str()).is_some() {
                    worlds.push(raw);
                }
            }
        }
    }

    Ok(worlds)
}

#[tauri::command]
fn delete_world_file(slot_id: String) -> Result<bool, String> {
    let safe_id = sanitize_slot_id(&slot_id)?;
    let dir = worlds_dir()?;
    let mut deleted = false;
    for candidate in [
        dir.join(format!("{safe_id}.aetherworld.gz")),
        dir.join(format!("{safe_id}.json")),
    ] {
        if candidate.is_file() {
            fs::remove_file(&candidate)
                .map_err(|e| format!("Failed to remove world file: {e}"))?;
            deleted = true;
        }
    }
    Ok(deleted)
}

#[tauri::command]
fn save_aether_disk_file(path: String, contents: String) -> Result<(), String> {
    let target = validate_safe_disk_path(&path)?;
    if let Some(parent) = target.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
    }
    fs::write(target, contents).map_err(|e| e.to_string())
}

#[tauri::command]
fn load_aether_disk_file(path: String) -> Result<String, String> {
    let target = validate_safe_disk_path(&path)?;
    fs::read_to_string(target).map_err(|e| e.to_string())
}

#[tauri::command]
fn export_blueprint_native(filename: String, content: String) -> Result<bool, String> {
    let safe_name = sanitize_blueprint_filename(&filename)?;
    let dir = blueprints_dir()?;
    let target = dir.join(safe_name);
    atomic_write_bytes(&target, content.as_bytes())?;
    Ok(true)
}

#[tauri::command]
fn import_blueprint_native() -> Result<Option<String>, String> {
    let dir = blueprints_dir()?;
    let entries = fs::read_dir(&dir).map_err(|e| format!("Failed to read blueprints directory: {e}"))?;
    let mut latest: Option<(SystemTime, PathBuf)> = None;

    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let name = path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        if !name.ends_with(".json") {
            continue;
        }
        let modified = entry
            .metadata()
            .and_then(|m| m.modified())
            .unwrap_or(SystemTime::UNIX_EPOCH);
        match &latest {
            Some((best_time, _)) if modified <= *best_time => {}
            _ => latest = Some((modified, path)),
        }
    }

    match latest {
        Some((_, path)) => {
            let content =
                fs::read_to_string(&path).map_err(|e| format!("Failed to read blueprint: {e}"))?;
            Ok(Some(content))
        }
        None => Ok(None),
    }
}

#[tauri::command]
fn get_system_specs() -> SystemSpecs {
    SystemSpecs {
        os: std::env::consts::OS.to_string(),
        arch: std::env::consts::ARCH.to_string(),
        cpu_cores: thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(1),
        total_ram_gb: read_total_ram_gb(),
    }
}

#[tauri::command]
fn get_lan_ip() -> String {
    detect_lan_ipv4()
}

#[tauri::command]
fn start_lan_signaling_server(port: Option<u16>) -> Result<String, String> {
    let state = LAN_SERVER_STATE.get_or_init(|| Mutex::new(None));
    let mut guard = state
        .lock()
        .map_err(|_| "LAN signaling server state lock poisoned".to_string())?;

    if let Some((_, existing_url)) = guard.as_ref() {
        return Ok(existing_url.clone());
    }

    let bind_port = port.unwrap_or(DEFAULT_LAN_PORT);
    let listener = TcpListener::bind(("0.0.0.0", bind_port))
        .map_err(|e| format!("Failed to bind LAN relay on port {bind_port}: {e}"))?;
    let actual_port = listener
        .local_addr()
        .map(|a| a.port())
        .unwrap_or(bind_port);
    let lan_ip = detect_lan_ipv4();
    let ws_url = format!("ws://{lan_ip}:{actual_port}/aether-lan");
    let rooms: Arc<Mutex<RoomMap>> = Arc::new(Mutex::new(HashMap::new()));

    thread::Builder::new()
        .name("aether-lan-relay".to_string())
        .spawn(move || {
            for incoming in listener.incoming() {
                match incoming {
                    Ok(stream) => {
                        let rooms_clone = Arc::clone(&rooms);
                        let _ = thread::Builder::new()
                            .name("aether-lan-peer".to_string())
                            .spawn(move || handle_lan_client(stream, actual_port, rooms_clone));
                    }
                    Err(_) => {
                        thread::sleep(Duration::from_millis(25));
                    }
                }
            }
        })
        .map_err(|e| format!("Failed to spawn LAN relay thread: {e}"))?;

    *guard = Some((actual_port, ws_url.clone()));
    Ok(ws_url)
}

#[tauri::command]
fn set_fullscreen(window: tauri::Window, fullscreen: bool) -> Result<(), String> {
    window.set_fullscreen(fullscreen).map_err(|e| e.to_string())
}

#[tauri::command]
fn exit_app(app: tauri::AppHandle) {
    app.exit(0);
}

fn main() {
    #[cfg(target_os = "linux")]
    {
        if std::env::var("WEBKIT_DISABLE_DMABUF_RENDERER").is_err() {
            std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "0");
        }
    }

    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            save_world_file,
            load_world_file,
            list_saved_worlds,
            delete_world_file,
            save_aether_disk_file,
            load_aether_disk_file,
            export_blueprint_native,
            import_blueprint_native,
            get_system_specs,
            start_lan_signaling_server,
            get_lan_ip,
            set_fullscreen,
            exit_app
        ])
        .run(tauri::generate_context!())
        .expect("error while running Project Aetherforge desktop application");
}
