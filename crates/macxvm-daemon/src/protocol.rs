// MacXVM - daemon control and frame protocol (Apache-2.0)
// https://github.com/shadow-x78/macxvm

use std::io::{self, BufRead, BufReader, Read, Write};
use std::os::unix::net::UnixStream;
use std::sync::Arc;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

pub const FRAME_MAGIC: u32 = 0x4D58_4652;
pub const MAX_CONTROL: usize = 8 * 1024 * 1024;

pub mod command {
    pub const PING: &str = "ping";
    pub const STATUS: &str = "status";
    pub const PAUSE: &str = "pause";
    pub const RESUME: &str = "resume";
    pub const POWERDOWN: &str = "powerdown";
    pub const QUIT: &str = "quit";
    pub const INPUT: &str = "input";
    pub const WINDOWS: &str = "windows";
    pub const APPS: &str = "apps";
    pub const CLIPBOARD_GET: &str = "clipboard_get";
    pub const CLIPBOARD_SET: &str = "clipboard_set";
    pub const LAUNCH: &str = "launch";
    pub const INSTALLER: &str = "installer";
    pub const AUDIO: &str = "audio";
    pub const LATENCY: &str = "latency";
    pub const SHUTDOWN: &str = "shutdown";
}

pub mod arg {
    pub const EVENTS: &str = "events";
    pub const TEXT: &str = "text";
    pub const BUNDLE_ID: &str = "bundle_id";
}

#[derive(Debug, thiserror::Error)]
pub enum ProtocolError {
    #[error("IPC I/O: {0}")]
    Io(#[from] io::Error),
    #[error("IPC JSON: {0}")]
    Json(#[from] serde_json::Error),
    #[error("daemon: {0}")]
    Remote(String),
    #[error("IPC protocol: {0}")]
    Protocol(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Request {
    pub id: u64,
    pub cmd: String,
    #[serde(default)]
    pub args: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Response {
    pub id: u64,
    pub ok: bool,
    #[serde(default)]
    pub data: Value,
    #[serde(default)]
    pub error: String,
}

#[derive(Debug, Clone)]
pub struct Frame {
    pub width: u32,
    pub height: u32,
    pub pixels: Arc<Vec<u8>>,
}

impl Frame {
    pub fn new(width: u32, height: u32, pixels: Vec<u8>) -> Result<Self, ProtocolError> {
        let size = macxvm_window::Size::new(width, height)
            .map_err(|_| ProtocolError::Protocol("frame dimensions out of bounds".into()))?;
        if size.pixels() * 4 != pixels.len() {
            return Err(ProtocolError::Protocol("frame length mismatch".into()));
        }
        Ok(Self {
            width,
            height,
            pixels: Arc::new(pixels),
        })
    }
}

pub fn write_json<T: Serialize>(writer: &mut impl Write, value: &T) -> Result<(), ProtocolError> {
    let mut raw = serde_json::to_vec(value)?;
    raw.push(b'\n');
    if raw.len() > MAX_CONTROL {
        return Err(ProtocolError::Protocol("control message too large".into()));
    }
    writer.write_all(&raw)?;
    writer.flush()?;
    Ok(())
}

pub fn read_json<T: for<'de> Deserialize<'de>>(
    reader: &mut impl BufRead,
) -> Result<T, ProtocolError> {
    let mut line = Vec::new();
    loop {
        let buf = reader.fill_buf()?;
        if buf.is_empty() {
            return Err(ProtocolError::Protocol("control connection closed".into()));
        }
        if let Some(pos) = buf.iter().position(|&b| b == b'\n') {
            line.extend_from_slice(&buf[..=pos]);
            reader.consume(pos + 1);
            break;
        }
        line.extend_from_slice(buf);
        let len = buf.len();
        reader.consume(len);
        if line.len() > MAX_CONTROL {
            return Err(ProtocolError::Protocol("control message too large".into()));
        }
    }
    Ok(serde_json::from_slice(&line)?)
}

pub fn write_frame(writer: &mut impl Write, frame: &Frame) -> Result<(), ProtocolError> {
    let len = u32::try_from(frame.pixels.len())
        .map_err(|_| ProtocolError::Protocol("frame exceeds u32".into()))?;
    writer.write_all(&FRAME_MAGIC.to_le_bytes())?;
    writer.write_all(&frame.width.to_le_bytes())?;
    writer.write_all(&frame.height.to_le_bytes())?;
    writer.write_all(&len.to_le_bytes())?;
    writer.write_all(&frame.pixels)?;
    writer.flush()?;
    Ok(())
}

pub fn read_frame(reader: &mut impl Read) -> Result<Frame, ProtocolError> {
    let mut header = [0u8; 16];
    reader.read_exact(&mut header)?;
    let magic = u32::from_le_bytes(header[0..4].try_into().unwrap());
    if magic != FRAME_MAGIC {
        return Err(ProtocolError::Protocol("bad frame magic".into()));
    }
    let width = u32::from_le_bytes(header[4..8].try_into().unwrap());
    let height = u32::from_le_bytes(header[8..12].try_into().unwrap());
    let len = u32::from_le_bytes(header[12..16].try_into().unwrap()) as usize;
    let size = macxvm_window::Size::new(width, height)
        .map_err(|_| ProtocolError::Protocol("frame dimensions out of bounds".into()))?;
    if size.pixels() != len / 4 || len % 4 != 0 {
        return Err(ProtocolError::Protocol("frame length mismatch".into()));
    }
    let mut pixels = vec![0u8; len];
    reader.read_exact(&mut pixels)?;
    Ok(Frame {
        width,
        height,
        pixels: Arc::new(pixels),
    })
}

pub struct ControlClient {
    stream: UnixStream,
    reader: BufReader<UnixStream>,
    next_id: u64,
}

impl ControlClient {
    pub fn connect(path: &std::path::Path) -> Result<Self, ProtocolError> {
        let stream = UnixStream::connect(path)?;
        stream.set_read_timeout(Some(Duration::from_secs(30)))?;
        stream.set_write_timeout(Some(Duration::from_secs(30)))?;
        let reader = BufReader::new(stream.try_clone()?);
        Ok(Self {
            stream,
            reader,
            next_id: 1,
        })
    }

    pub fn request(&mut self, cmd: &str, args: Value) -> Result<Value, ProtocolError> {
        let id = self.next_id;
        self.next_id += 1;
        write_json(
            &mut self.stream,
            &Request {
                id,
                cmd: cmd.to_string(),
                args,
            },
        )?;
        let response: Response = read_json(&mut self.reader)?;
        if response.id != id {
            return Err(ProtocolError::Protocol("response id mismatch".into()));
        }
        if !response.ok {
            return Err(ProtocolError::Remote(response.error));
        }
        Ok(response.data)
    }

    pub fn ping(&mut self) -> Result<(), ProtocolError> {
        self.request(command::PING, Value::Null).map(|_| ())
    }
    pub fn status(&mut self) -> Result<Value, ProtocolError> {
        self.request(command::STATUS, Value::Null)
    }
    pub fn pause(&mut self) -> Result<Value, ProtocolError> {
        self.request(command::PAUSE, Value::Null)
    }
    pub fn resume(&mut self) -> Result<Value, ProtocolError> {
        self.request(command::RESUME, Value::Null)
    }
    pub fn powerdown(&mut self) -> Result<Value, ProtocolError> {
        self.request(command::POWERDOWN, Value::Null)
    }
    pub fn shutdown(&mut self) -> Result<Value, ProtocolError> {
        self.request(command::SHUTDOWN, Value::Null)
    }
    pub fn quit(&mut self) -> Result<Value, ProtocolError> {
        self.request(command::QUIT, Value::Null)
    }
    pub fn input(&mut self, events: Vec<Value>) -> Result<Value, ProtocolError> {
        self.request(command::INPUT, json!({ arg::EVENTS: events }))
    }
    pub fn windows(&mut self) -> Result<Vec<macxvm_window::WindowDescriptor>, ProtocolError> {
        let data = self.request(command::WINDOWS, Value::Null)?;
        serde_json::from_value(data).map_err(ProtocolError::Json)
    }
    pub fn clipboard_get(&mut self) -> Result<String, ProtocolError> {
        let data = self.request(command::CLIPBOARD_GET, Value::Null)?;
        Ok(data.as_str().unwrap_or_default().to_string())
    }

    pub fn latency(&mut self) -> Result<Option<u64>, ProtocolError> {
        let data = self.request(command::LATENCY, Value::Null)?;
        Ok(data.as_u64())
    }

    pub fn installer(&mut self) -> Result<bool, ProtocolError> {
        self.request(command::INSTALLER, Value::Null)?
            .as_bool()
            .ok_or_else(|| ProtocolError::Protocol("installer is not a bool".into()))
    }
}

pub struct FrameClient {
    reader: BufReader<UnixStream>,
}

impl FrameClient {
    pub fn connect(path: &std::path::Path) -> Result<Self, ProtocolError> {
        let stream = UnixStream::connect(path)?;
        stream.set_read_timeout(None)?;
        Ok(Self {
            reader: BufReader::new(stream),
        })
    }

    pub fn read_frame(&mut self) -> Result<Frame, ProtocolError> {
        read_frame(&mut self.reader)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;
    use std::os::unix::net::UnixStream;

    #[test]
    fn frames_round_trip_with_bounds() {
        let frame = Frame::new(2, 2, vec![1u8; 16]).unwrap();
        let mut bytes = Vec::new();
        write_frame(&mut bytes, &frame).unwrap();
        let read = read_frame(&mut Cursor::new(bytes)).unwrap();
        assert_eq!(read.width, 2);
        assert_eq!(read.pixels.as_slice(), &[1u8; 16]);
    }

    #[test]
    fn a_bad_frame_length_is_refused() {
        assert!(Frame::new(2, 2, vec![0u8; 10]).is_err());
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&FRAME_MAGIC.to_le_bytes());
        bytes.extend_from_slice(&2u32.to_le_bytes());
        bytes.extend_from_slice(&2u32.to_le_bytes());
        bytes.extend_from_slice(&10u32.to_le_bytes());
        assert!(read_frame(&mut Cursor::new(bytes)).is_err());
    }

    #[test]
    fn a_closed_control_socket_is_an_error() {
        let (client, server) = UnixStream::pair().unwrap();
        drop(server);
        let stream = client.try_clone().unwrap();
        let mut client = ControlClient {
            stream,
            reader: BufReader::new(client),
            next_id: 1,
        };
        assert!(client.ping().is_err());
    }

    #[test]
    fn a_closed_frame_socket_is_an_error() {
        let (client, server) = UnixStream::pair().unwrap();
        drop(server);
        let mut client = FrameClient {
            reader: BufReader::new(client),
        };
        assert!(client.read_frame().is_err());
    }

    #[test]
    fn control_requests_round_trip_over_a_socket() {
        let (client, mut server) = UnixStream::pair().unwrap();
        let handle = std::thread::spawn(move || {
            let mut reader = BufReader::new(server.try_clone().unwrap());
            let request: Request = read_json(&mut reader).unwrap();
            assert_eq!(request.cmd, "ping");
            write_json(
                &mut server,
                &Response {
                    id: request.id,
                    ok: true,
                    data: json!("pong"),
                    error: String::new(),
                },
            )
            .unwrap();
        });
        let stream = client.try_clone().unwrap();
        let mut client = ControlClient {
            stream,
            reader: BufReader::new(client),
            next_id: 1,
        };
        assert_eq!(client.request("ping", Value::Null).unwrap(), "pong");
        handle.join().unwrap();
    }
}
