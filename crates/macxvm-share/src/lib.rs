// MacXVM - loopback WebDAV share (Apache-2.0)
// https://github.com/shadow-x78/macxvm

use std::fs;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use base64::Engine;
use serde::{Deserialize, Serialize};

pub const MAX_HEADER: usize = 64 * 1024;
pub const MAX_BODY: usize = 64 * 1024 * 1024;
pub const MAX_PROPFIND_ENTRIES: usize = 4096;

const USER: &str = "macxvm";
const SHARES_SCHEMA: &str = "macxvm-shares-v1";

pub const MOUNTED_MARKER: &str = "MOUNTED";
pub const SHARE_LOGIN_MARKER: &str = "SHARE_LOGIN_SET";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShareConfig {
    pub root: PathBuf,
    pub token: String,
    pub bind: SocketAddr,
    pub readonly: bool,
}

impl ShareConfig {
    pub fn loopback(root: PathBuf, token: String) -> Self {
        let bind = "127.0.0.1:0".parse().expect("loopback address");
        Self {
            root,
            token,
            bind,
            readonly: false,
        }
    }

    pub fn for_entry(entry: &ShareEntry, token: String) -> Self {
        Self {
            root: entry.path.clone(),
            token,
            bind: SocketAddr::from(([127, 0, 0, 1], entry.port)),
            readonly: entry.readonly,
        }
    }

    pub fn new_token() -> String {
        let mut bytes = [0u8; 32];
        if let Ok(mut file) = fs::File::open("/dev/urandom") {
            if file.read_exact(&mut bytes).is_ok() {
                return hex::encode(bytes);
            }
        }

        String::new()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShareEntry {
    pub name: String,
    pub path: PathBuf,
    pub readonly: bool,
    #[serde(default = "default_share_port")]
    pub port: u16,
}

fn default_share_port() -> u16 {
    8765
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShareSet {
    pub schema: String,
    pub token: String,
    pub entries: Vec<ShareEntry>,
}

fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 64
        && name != "."
        && name != ".."
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.')
}

impl ShareSet {
    pub fn new(token: String) -> Self {
        Self {
            schema: SHARES_SCHEMA.into(),
            token,
            entries: Vec::new(),
        }
    }

    pub fn load(path: &Path) -> Result<Option<Self>, ShareError> {
        match fs::read(path) {
            Ok(raw) => {
                let set: Self =
                    serde_json::from_slice(&raw).map_err(|e| ShareError::State(e.to_string()))?;
                if set.schema != SHARES_SCHEMA {
                    return Err(ShareError::State(format!(
                        "unknown shares schema {:?}",
                        set.schema
                    )));
                }
                if let Some(entry) = set.entries.iter().find(|e| !valid_name(&e.name)) {
                    return Err(ShareError::State(format!(
                        "invalid share name {:?} in {}",
                        entry.name,
                        path.display()
                    )));
                }
                Ok(Some(set))
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(ShareError::Io(e)),
        }
    }

    pub fn save(&self, path: &Path) -> Result<(), ShareError> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let tmp = path.with_extension("json.tmp");
        fs::write(
            &tmp,
            serde_json::to_vec_pretty(self).map_err(|e| ShareError::State(e.to_string()))?,
        )?;
        fs::rename(&tmp, path)?;
        Ok(())
    }

    pub fn next_port(&self) -> Result<u16, ShareError> {
        for port in default_share_port()..=u16::MAX {
            if !self.entries.iter().any(|entry| entry.port == port) {
                return Ok(port);
            }
        }
        Err(ShareError::State("no free share port".into()))
    }

    pub fn add(
        &mut self,
        name: &str,
        path: PathBuf,
        readonly: bool,
        port: u16,
    ) -> Result<(), ShareError> {
        if !valid_name(name) {
            return Err(ShareError::State(
                "a share name is 1-64 letters, digits, '-', '_' or '.'".into(),
            ));
        }
        if self.entries.iter().any(|entry| entry.name == name) {
            return Err(ShareError::State(format!("share {name} already exists")));
        }
        if port == 0 {
            return Err(ShareError::State("a share port cannot be 0".into()));
        }
        if self.entries.iter().any(|entry| entry.port == port) {
            return Err(ShareError::State(format!("port {port} is already used")));
        }
        self.entries.push(ShareEntry {
            name: name.to_string(),
            path,
            readonly,
            port,
        });
        Ok(())
    }

    pub fn guest_target(entry: &ShareEntry) -> String {
        format!("$HOME/MacXVM/{}", entry.name)
    }

    pub fn guest_url(token: &str, port: u16) -> String {
        format!("http://{USER}:{token}@10.0.2.2:{port}/")
    }

    fn mount_block(entry: &ShareEntry, token: &str) -> String {
        let name = &entry.name;
        let target = Self::guest_target(entry);
        let url = Self::guest_url(token, entry.port);
        format!(
            "TARGET=\"{target}\"\nmkdir -p \"$HOME/MacXVM\"\nif ! mount | grep -q \" on $TARGET \"; then\n  mkdir -p \"$TARGET\"\n  mount_webdav -S -v 'MacXVM-{name}' '{url}' \"$TARGET\"\nfi\n"
        )
    }

    pub fn mount_script(entry: &ShareEntry, token: &str) -> String {
        format!(
            "set -eu\n{}echo {MOUNTED_MARKER}\n",
            Self::mount_block(entry, token)
        )
    }

    pub fn login_script(set: &ShareSet) -> String {
        let mounts = set
            .entries
            .iter()
            .map(|entry| Self::mount_block(entry, &set.token))
            .collect::<Vec<_>>()
            .join("\n");
        format!(
            r#"set -eu
SUPPORT="$HOME/Library/Application Support/MacXVM"
AGENT="$HOME/Library/LaunchAgents"
mkdir -p "$SUPPORT" "$AGENT"
cat > "$SUPPORT/mount-shares.sh" <<'MACXVM_SHARE'
{mounts}
MACXVM_SHARE
chmod 700 "$SUPPORT/mount-shares.sh"
cat > "$AGENT/org.macxvm.share.plist" <<MACXVM_PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>Label</key><string>org.macxvm.share</string>
<key>ProgramArguments</key><array><string>/bin/sh</string><string>$SUPPORT/mount-shares.sh</string></array>
<key>RunAtLoad</key><true/>
</dict></plist>
MACXVM_PLIST
chmod 600 "$AGENT/org.macxvm.share.plist"
launchctl unload "$AGENT/org.macxvm.share.plist" 2>/dev/null || true
launchctl load "$AGENT/org.macxvm.share.plist"
echo {login_marker}
"#,
            login_marker = SHARE_LOGIN_MARKER
        )
    }

    pub fn remove(&mut self, name: &str) -> bool {
        let before = self.entries.len();
        self.entries.retain(|entry| entry.name != name);
        self.entries.len() != before
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ShareError {
    #[error("share state: {0}")]
    State(String),
    #[error("share I/O: {0}")]
    Io(#[from] io::Error),
    #[error("unsupported WebDAV request: {0}")]
    Request(String),
    #[error("the share token is empty")]
    EmptyToken,
    #[error("the path escapes the share root")]
    Escape,
}

pub struct ShareServer {
    config: ShareConfig,
    listener: TcpListener,
}

impl ShareServer {
    pub fn bind(config: ShareConfig) -> Result<Self, ShareError> {
        if config.token.is_empty() {
            return Err(ShareError::EmptyToken);
        }
        let listener = TcpListener::bind(config.bind)?;
        Ok(Self { config, listener })
    }

    pub fn local_addr(&self) -> io::Result<SocketAddr> {
        self.listener.local_addr()
    }

    pub fn serve_until(&self, stop: Arc<AtomicBool>) -> io::Result<()> {
        self.listener.set_nonblocking(true)?;
        while !stop.load(Ordering::Relaxed) {
            match self.listener.accept() {
                Ok((stream, _)) => {
                    let config = self.config.clone();
                    std::thread::spawn(move || {
                        let _ = handle_stream(stream, &config);
                    });
                }
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                    std::thread::sleep(Duration::from_millis(10));
                }
                Err(e) => return Err(e),
            }
        }
        Ok(())
    }
}

fn handle_stream(stream: TcpStream, config: &ShareConfig) -> Result<(), ShareError> {
    stream.set_read_timeout(Some(Duration::from_secs(10)))?;
    stream.set_write_timeout(Some(Duration::from_secs(10)))?;
    let mut reader = BufReader::new(stream.try_clone()?);
    let request = read_request(&mut reader)?;
    let response = respond(&request, config);
    let mut out = stream;
    out.write_all(&response)?;
    out.flush()?;
    Ok(())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    pub method: String,
    pub target: String,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

impl Request {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }
}

fn read_head<R: BufRead>(reader: &mut R) -> Result<Vec<u8>, ShareError> {
    let mut head = Vec::new();
    loop {
        let available = reader.fill_buf()?;
        if available.is_empty() {
            return Err(ShareError::Request("empty request".into()));
        }
        let crlf = available
            .windows(4)
            .position(|w| w == b"\r\n\r\n")
            .map(|i| i + 4);
        let lf = available
            .windows(2)
            .position(|w| w == b"\n\n")
            .map(|i| i + 2);
        let end = match (crlf, lf) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        };
        let chunk = end.unwrap_or(available.len());
        if head.len() + chunk > MAX_HEADER {
            return Err(ShareError::Request("headers too large".into()));
        }
        head.extend_from_slice(&available[..chunk]);
        reader.consume(chunk);
        if end.is_some() {
            return Ok(head);
        }
    }
}

fn read_request<R: BufRead>(reader: &mut R) -> Result<Request, ShareError> {
    let head = read_head(reader)?;
    let text = String::from_utf8_lossy(&head);
    let mut lines = text.lines();
    let start = lines
        .next()
        .ok_or_else(|| ShareError::Request("no request line".into()))?;
    let mut parts = start.split_whitespace();
    let method = parts.next().unwrap_or("").to_ascii_uppercase();
    let target = parts.next().unwrap_or("").to_string();
    if method.is_empty() || target.is_empty() {
        return Err(ShareError::Request("bad request line".into()));
    }
    let mut headers = Vec::new();
    for line in lines {
        if line.is_empty() {
            break;
        }
        if let Some((k, v)) = line.split_once(':') {
            headers.push((k.trim().to_string(), v.trim().to_string()));
        }
    }
    let length = headers
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case("content-length"))
        .and_then(|(_, v)| v.parse::<usize>().ok())
        .unwrap_or(0);
    if length > MAX_BODY {
        return Err(ShareError::Request("body too large".into()));
    }
    let mut body = vec![0u8; length];
    reader.read_exact(&mut body)?;
    Ok(Request {
        method,
        target,
        headers,
        body,
    })
}

fn respond(request: &Request, config: &ShareConfig) -> Vec<u8> {
    if !authorized(request, &config.token) {
        return response(
            401,
            "Unauthorized",
            &[("WWW-Authenticate", "Basic realm=\"MacXVM\"")],
            b"",
        );
    }
    let path = match resolve(&config.root, &request.target) {
        Ok(path) => path,
        Err(_) => return response(403, "Forbidden", &[], b""),
    };
    match request.method.as_str() {
        "OPTIONS" => response(
            200,
            "OK",
            &[
                ("DAV", "1,2"),
                ("Allow", "OPTIONS, GET, HEAD, PUT, DELETE, PROPFIND, MKCOL"),
            ],
            b"",
        ),
        "GET" | "HEAD" => match fs::read(&path) {
            Ok(data) => {
                let body: &[u8] = if request.method == "HEAD" { &[] } else { &data };
                let mut out = format!(
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nContent-Type: application/octet-stream\r\nConnection: close\r\n\r\n",
                    data.len()
                )
                .into_bytes();
                out.extend_from_slice(body);
                out
            }
            Err(_) => response(404, "Not Found", &[], b""),
        },
        "PUT" | "MKCOL" | "DELETE" if config.readonly => response(403, "Forbidden", &[], b""),
        "PUT" => {
            if path.is_dir() {
                return response(409, "Conflict", &[], b"");
            }
            if let Some(parent) = path.parent() {
                if !parent.exists() {
                    return response(409, "Conflict", &[], b"");
                }
            }
            match fs::write(&path, &request.body) {
                Ok(()) => response(201, "Created", &[], b""),
                Err(_) => response(500, "Internal Server Error", &[], b""),
            }
        }
        "MKCOL" => match fs::create_dir(&path) {
            Ok(()) => response(201, "Created", &[], b""),
            Err(_) => response(409, "Conflict", &[], b""),
        },
        "DELETE" => {
            if path == config.root {
                return response(403, "Forbidden", &[], b"");
            }
            let result = if path.is_dir() {
                fs::remove_dir_all(&path)
            } else {
                fs::remove_file(&path)
            };
            match result {
                Ok(()) => response(204, "No Content", &[], b""),
                Err(_) => response(404, "Not Found", &[], b""),
            }
        }
        "PROPFIND" => {
            let depth = request.header("Depth").unwrap_or("1");
            match propfind(&config.root, &path, depth != "0") {
                Ok(body) => response(
                    207,
                    "Multi-Status",
                    &[("Content-Type", "application/xml")],
                    body.as_bytes(),
                ),
                Err(_) => response(404, "Not Found", &[], b""),
            }
        }
        _ => response(405, "Method Not Allowed", &[], b""),
    }
}

fn authorized(request: &Request, token: &str) -> bool {
    let Some(value) = request.header("Authorization") else {
        return false;
    };
    let Some(encoded) = value.strip_prefix("Basic ") else {
        return false;
    };
    let Ok(decoded) = base64::engine::general_purpose::STANDARD.decode(encoded.trim()) else {
        return false;
    };
    let Ok(text) = String::from_utf8(decoded) else {
        return false;
    };
    let Some((user, password)) = text.split_once(':') else {
        return false;
    };
    user == USER && constant_time_eq(password.as_bytes(), token.as_bytes())
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

fn resolve(root: &Path, target: &str) -> Result<PathBuf, ShareError> {
    let raw = target
        .strip_prefix("http://")
        .or_else(|| target.strip_prefix("https://"))
        .map(|rest| {
            rest.split_once('/')
                .map(|(_, p)| format!("/{p}"))
                .unwrap_or_else(|| "/".into())
        })
        .unwrap_or_else(|| target.to_string());
    let decoded = percent_decode(&raw);
    let mut out = PathBuf::from(root);
    for part in decoded.split('/') {
        if part.is_empty() || part == "." {
            continue;
        }
        if part == ".." {
            return Err(ShareError::Escape);
        }
        if part.contains('\0') {
            return Err(ShareError::Escape);
        }
        out.push(part);
    }
    if !out.starts_with(root) {
        return Err(ShareError::Escape);
    }

    let root_real = root.canonicalize().map_err(|_| ShareError::Escape)?;
    let real = match std::fs::symlink_metadata(&out) {
        Ok(_) => out.canonicalize().map_err(|_| ShareError::Escape)?,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            let parent = out.parent().ok_or(ShareError::Escape)?;
            let parent = parent.canonicalize().map_err(|_| ShareError::Escape)?;
            parent.join(out.file_name().unwrap_or_default())
        }
        Err(_) => return Err(ShareError::Escape),
    };
    if !real.starts_with(&root_real) {
        return Err(ShareError::Escape);
    }
    Ok(out)
}

fn percent_decode(value: &str) -> String {
    let bytes = value.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let (Some(hi), Some(lo)) = (hex_digit(bytes[i + 1]), hex_digit(bytes[i + 2])) {
                out.push(hi * 16 + lo);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).to_string()
}

fn hex_digit(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

fn propfind(root: &Path, path: &Path, recurse: bool) -> io::Result<String> {
    let mut body =
        String::from("<?xml version=\"1.0\" encoding=\"utf-8\"?><D:multistatus xmlns:D=\"DAV:\">");
    add_prop(&mut body, root, path)?;
    if recurse && path.is_dir() {
        for (count, entry) in fs::read_dir(path)?.enumerate() {
            if count >= MAX_PROPFIND_ENTRIES {
                break;
            }
            add_prop(&mut body, root, &entry?.path())?;
        }
    }
    body.push_str("</D:multistatus>");
    Ok(body)
}

fn add_prop(body: &mut String, root: &Path, path: &Path) -> io::Result<()> {
    let rel = path.strip_prefix(root).unwrap_or(Path::new(""));
    let href = if rel.as_os_str().is_empty() {
        "/".to_string()
    } else {
        format!("/{}", rel.to_string_lossy().replace(' ', "%20"))
    };
    let meta = fs::metadata(path)?;
    let kind = if meta.is_dir() { "<D:collection/>" } else { "" };
    body.push_str(&format!(
        "<D:response><D:href>{}</D:href><D:propstat><D:prop><D:resourcetype>{}</D:resourcetype><D:getcontentlength>{}</D:getcontentlength></D:prop><D:status>HTTP/1.1 200 OK</D:status></D:propstat></D:response>",
        xml_escape(&href),
        kind,
        meta.len()
    ));
    Ok(())
}

fn xml_escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn response(status: u16, reason: &str, headers: &[(&str, &str)], body: &[u8]) -> Vec<u8> {
    let mut out = format!(
        "HTTP/1.1 {status} {reason}\r\nContent-Length: {}\r\nConnection: close\r\n",
        body.len()
    )
    .into_bytes();
    for (key, value) in headers {
        out.extend_from_slice(key.as_bytes());
        out.extend_from_slice(b": ");
        out.extend_from_slice(value.as_bytes());
        out.extend_from_slice(b"\r\n");
    }
    out.extend_from_slice(b"\r\n");
    out.extend_from_slice(body);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn auth(token: &str) -> String {
        let raw = format!("{USER}:{token}");
        format!(
            "Basic {}",
            base64::engine::general_purpose::STANDARD.encode(raw)
        )
    }

    fn text(bytes: Vec<u8>) -> String {
        String::from_utf8_lossy(&bytes).to_string()
    }

    fn request(raw: &str) -> Request {
        let mut reader = BufReader::new(raw.as_bytes());
        read_request(&mut reader).unwrap()
    }

    #[test]
    fn a_missing_token_is_refused_at_bind() {
        let dir = tempfile::tempdir().unwrap();
        let config = ShareConfig::loopback(dir.path().to_path_buf(), String::new());
        assert!(matches!(
            ShareServer::bind(config),
            Err(ShareError::EmptyToken)
        ));
    }

    #[test]
    fn unauthorized_requests_get_a_challenge() {
        let dir = tempfile::tempdir().unwrap();
        let config = ShareConfig::loopback(dir.path().to_path_buf(), "secret".into());
        let req = request("PROPFIND / HTTP/1.1\r\nHost: x\r\n\r\n");
        let out = text(respond(&req, &config));
        assert!(out.starts_with("HTTP/1.1 401"), "{out}");
        assert!(out.contains("WWW-Authenticate"));
    }

    #[test]
    fn a_path_that_escapes_the_root_is_forbidden() {
        let dir = tempfile::tempdir().unwrap();
        let config = ShareConfig::loopback(dir.path().to_path_buf(), "secret".into());
        let raw = format!(
            "GET /../etc/passwd HTTP/1.1\r\nAuthorization: {}\r\n\r\n",
            auth("secret")
        );
        let out = text(respond(&request(&raw), &config));
        assert!(out.starts_with("HTTP/1.1 403"), "{out}");
    }

    #[test]
    fn a_dangling_symlink_cannot_be_written_through() {
        let dir = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        std::os::unix::fs::symlink(
            outside.path().join("missing.txt"),
            dir.path().join("link.txt"),
        )
        .unwrap();
        let config = ShareConfig::loopback(dir.path().to_path_buf(), "secret".into());
        let raw = format!(
            "PUT /link.txt HTTP/1.1\r\nAuthorization: {}\r\nContent-Length: 1\r\n\r\nx",
            auth("secret")
        );
        let out = text(respond(&request(&raw), &config));
        assert!(out.starts_with("HTTP/1.1 403"), "{out}");
        assert!(!outside.path().join("missing.txt").exists());
    }

    #[test]
    fn a_write_through_a_symlinked_directory_is_forbidden() {
        let outside = tempfile::tempdir().unwrap();
        let dir = tempfile::tempdir().unwrap();
        std::os::unix::fs::symlink(outside.path(), dir.path().join("escape")).unwrap();
        let config = ShareConfig::loopback(dir.path().to_path_buf(), "secret".into());
        let raw = format!(
            "PUT /escape/new.txt HTTP/1.1\r\nAuthorization: {}\r\nContent-Length: 1\r\n\r\nx",
            auth("secret")
        );
        let out = text(respond(&request(&raw), &config));
        assert!(out.starts_with("HTTP/1.1 403"), "{out}");
        assert!(!outside.path().join("new.txt").exists());
    }

    #[test]
    fn get_put_and_propfind_round_trip() {
        let dir = tempfile::tempdir().unwrap();
        let config = ShareConfig::loopback(dir.path().to_path_buf(), "secret".into());
        fs::write(dir.path().join("hello.txt"), b"world").unwrap();

        let get = format!(
            "GET /hello.txt HTTP/1.1\r\nAuthorization: {}\r\n\r\n",
            auth("secret")
        );
        let out = text(respond(&request(&get), &config));
        assert!(out.starts_with("HTTP/1.1 200"), "{out}");
        assert!(out.ends_with("world"), "{out}");

        let put = format!(
            "PUT /new.txt HTTP/1.1\r\nAuthorization: {}\r\nContent-Length: 3\r\n\r\nnew",
            auth("secret")
        );
        let out = text(respond(&request(&put), &config));
        assert!(out.starts_with("HTTP/1.1 201"), "{out}");
        assert_eq!(fs::read(dir.path().join("new.txt")).unwrap(), b"new");

        let propfind = format!(
            "PROPFIND / HTTP/1.1\r\nAuthorization: {}\r\nDepth: 1\r\n\r\n",
            auth("secret")
        );
        let out = text(respond(&request(&propfind), &config));
        assert!(out.starts_with("HTTP/1.1 207"), "{out}");
        assert!(out.contains("hello.txt"));
    }

    #[test]
    fn a_large_body_is_refused_before_reading() {
        let raw = "PUT /x HTTP/1.1\r\nContent-Length: 999999999\r\n\r\n";
        let mut reader = BufReader::new(raw.as_bytes());
        assert!(matches!(
            read_request(&mut reader),
            Err(ShareError::Request(_))
        ));
    }

    #[test]
    fn a_share_set_round_trips_and_rejects_duplicates() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("shares.json");
        let mut set = ShareSet::new(ShareConfig::new_token());
        set.add("docs", dir.path().to_path_buf(), true, 8765)
            .unwrap();
        assert!(set
            .add("docs", dir.path().to_path_buf(), false, 8766)
            .is_err());
        set.save(&path).unwrap();
        let mut loaded = ShareSet::load(&path).unwrap().unwrap();
        assert_eq!(loaded.entries.len(), 1);
        let docs = loaded.entries.iter().find(|e| e.name == "docs").unwrap();
        assert!(docs.readonly);
        assert_eq!(docs.port, 8765);
        assert!(loaded.remove("docs"));
        assert!(!loaded.remove("docs"));
    }

    #[test]
    fn dot_names_are_refused() {
        let dir = tempfile::tempdir().unwrap();
        let mut set = ShareSet::new("token".into());
        assert!(set.add(".", dir.path().to_path_buf(), false, 8765).is_err());
        assert!(set
            .add("..", dir.path().to_path_buf(), false, 8765)
            .is_err());
        assert!(set
            .add("docs", dir.path().to_path_buf(), false, 8765)
            .is_ok());
    }

    #[test]
    fn the_next_port_reuses_a_freed_port() {
        let dir = tempfile::tempdir().unwrap();
        let mut set = ShareSet::new("token".into());
        set.add("one", dir.path().to_path_buf(), false, 8765)
            .unwrap();
        set.add("two", dir.path().to_path_buf(), false, 8766)
            .unwrap();
        assert_eq!(set.next_port().unwrap(), 8767);
        set.remove("one");
        assert_eq!(set.next_port().unwrap(), 8765);
        set.remove("two");
        assert_eq!(set.next_port().unwrap(), 8765);
    }

    #[test]
    fn the_mount_script_uses_the_guest_alias_and_token() {
        let entry = ShareEntry {
            name: "docs".into(),
            path: PathBuf::from("/tmp/docs"),
            readonly: false,
            port: 8765,
        };
        let script = ShareSet::mount_script(&entry, "abc123");
        assert!(script.contains("10.0.2.2:8765"));
        assert!(script.contains("macxvm:abc123"));
        assert!(script.contains("$HOME/MacXVM/docs"));
        assert!(script.contains("mount_webdav"));
    }

    #[test]
    fn share_names_cannot_inject_shell() {
        let dir = tempfile::tempdir().unwrap();
        let mut set = ShareSet::new("token".into());
        assert!(set
            .add("x;rm -rf", dir.path().to_path_buf(), false, 8765)
            .is_err());
        assert!(set
            .add("ok-name.1", dir.path().to_path_buf(), false, 8765)
            .is_ok());
    }

    #[test]
    fn the_login_script_installs_a_launch_agent() {
        let mut set = ShareSet::new("abc123".into());
        set.add("docs", PathBuf::from("/tmp/docs"), false, 8765)
            .unwrap();
        let script = ShareSet::login_script(&set);
        assert!(script.contains("Library/LaunchAgents"));
        assert!(script.contains("org.macxvm.share.plist"));
        assert!(script.contains("mount_webdav"));
        assert!(script.contains("10.0.2.2:8765"));
        assert!(script.contains("launchctl load"));
        assert!(script.contains(SHARE_LOGIN_MARKER));
    }

    #[test]
    fn a_readonly_share_refuses_writes() {
        let dir = tempfile::tempdir().unwrap();
        let mut config = ShareConfig::loopback(dir.path().to_path_buf(), "secret".into());
        config.readonly = true;
        let put = format!(
            "PUT /new.txt HTTP/1.1\r\nAuthorization: {}\r\nContent-Length: 3\r\n\r\nnew",
            auth("secret")
        );
        let out = text(respond(&request(&put), &config));
        assert!(out.starts_with("HTTP/1.1 403"), "{out}");
        assert!(!dir.path().join("new.txt").exists());
    }

    #[test]
    fn tokens_are_hex_and_not_empty() {
        let token = ShareConfig::new_token();
        assert_eq!(token.len(), 64);
        assert!(token.bytes().all(|b| b.is_ascii_hexdigit()));
    }
}
