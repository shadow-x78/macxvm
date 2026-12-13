// MacXVM - QMP JSON client (Apache-2.0)
// https://github.com/shadow-x78/macxvm

use std::io::{self, BufRead, BufReader, Read, Write};
use std::time::Duration;

use serde::Deserialize;
use serde_json::{json, Value};

pub const MAX_MESSAGE: usize = 8 * 1024 * 1024;

#[derive(Debug, thiserror::Error)]
pub enum QmpError {
    #[error("QMP I/O: {0}")]
    Io(#[from] io::Error),
    #[error("QMP protocol: {0}")]
    Protocol(String),
    #[error("QMP error {class}: {desc}")]
    Command { class: String, desc: String },
}

#[derive(Debug, Clone, Deserialize)]
pub struct Greeting {
    #[serde(rename = "QMP")]
    pub qmp: Value,
}

#[derive(Debug)]
pub struct QmpClient<S> {
    stream: BufReader<S>,
    next_id: u64,
}

impl<S: Read + Write> QmpClient<S> {
    pub fn new(inner: S) -> Result<Self, QmpError> {
        let mut stream = BufReader::new(inner);
        let line = read_line(&mut stream)?;
        serde_json::from_slice::<Greeting>(&line)
            .map_err(|e| QmpError::Protocol(format!("bad greeting: {e}")))?;
        Ok(Self { stream, next_id: 1 })
    }

    pub fn handshake(&mut self) -> Result<(), QmpError> {
        self.execute("qmp_capabilities", None)?;
        Ok(())
    }

    pub fn execute(&mut self, command: &str, arguments: Option<Value>) -> Result<Value, QmpError> {
        let id = self.next_id;
        self.next_id += 1;
        let mut request = json!({ "execute": command, "id": id });
        if let Some(arguments) = arguments {
            request["arguments"] = arguments;
        }
        let raw = serde_json::to_vec(&request).map_err(|e| QmpError::Protocol(e.to_string()))?;
        self.stream.get_mut().write_all(&raw)?;
        self.stream.get_mut().write_all(b"\n")?;
        self.stream.get_mut().flush()?;
        loop {
            let line = read_line(&mut self.stream)?;
            let value: Value = serde_json::from_slice(&line)
                .map_err(|e| QmpError::Protocol(format!("bad response: {e}")))?;
            if value.get("event").is_some() {
                continue;
            }
            if value.get("id").and_then(Value::as_u64) != Some(id) {
                continue;
            }
            if let Some(error) = value.get("error") {
                return Err(QmpError::Command {
                    class: error
                        .get("class")
                        .and_then(Value::as_str)
                        .unwrap_or("unknown")
                        .to_string(),
                    desc: error
                        .get("desc")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_string(),
                });
            }
            return Ok(value.get("return").cloned().unwrap_or(Value::Null));
        }
    }

    pub fn input(&mut self, events: Vec<Value>) -> Result<Value, QmpError> {
        self.execute("input-send-event", Some(json!({ "events": events })))
    }

    pub fn screendump(&mut self, path: &str) -> Result<Value, QmpError> {
        self.execute("screendump", Some(json!({ "filename": path })))
    }

    pub fn pause(&mut self) -> Result<Value, QmpError> {
        self.execute("stop", None)
    }

    pub fn resume(&mut self) -> Result<Value, QmpError> {
        self.execute("cont", None)
    }

    pub fn status(&mut self) -> Result<Value, QmpError> {
        self.execute("query-status", None)
    }

    pub fn powerdown(&mut self) -> Result<Value, QmpError> {
        self.execute("system_powerdown", None)
    }

    pub fn quit(&mut self) -> Result<Value, QmpError> {
        self.execute("quit", None)
    }
}

impl<S> QmpClient<S> {
    #[cfg(test)]
    pub fn inner(&self) -> &S {
        self.stream.get_ref()
    }
}

#[cfg(unix)]
pub fn connect_unix(
    path: &std::path::Path,
) -> Result<QmpClient<std::os::unix::net::UnixStream>, QmpError> {
    let stream = std::os::unix::net::UnixStream::connect(path)?;
    stream.set_read_timeout(Some(Duration::from_secs(10)))?;
    stream.set_write_timeout(Some(Duration::from_secs(10)))?;
    QmpClient::new(stream)
}

fn read_line<R: BufRead>(reader: &mut R) -> Result<Vec<u8>, QmpError> {
    let mut out = Vec::new();
    loop {
        let buf = reader.fill_buf()?;
        if buf.is_empty() {
            if out.is_empty() {
                return Err(QmpError::Protocol("QMP closed".into()));
            }
            return Ok(out);
        }
        if let Some(pos) = buf.iter().position(|&b| b == b'\n') {
            out.extend_from_slice(&buf[..=pos]);
            reader.consume(pos + 1);
            return Ok(out);
        }
        out.extend_from_slice(buf);
        let n = buf.len();
        reader.consume(n);
        if out.len() > MAX_MESSAGE {
            return Err(QmpError::Protocol("QMP message too large".into()));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    struct Duplex {
        read: Cursor<Vec<u8>>,
        write: Vec<u8>,
    }

    impl Read for Duplex {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            self.read.read(buf)
        }
    }

    impl Write for Duplex {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            self.write.extend_from_slice(buf);
            Ok(buf.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    fn duplex(input: &[u8]) -> Duplex {
        Duplex {
            read: Cursor::new(input.to_vec()),
            write: Vec::new(),
        }
    }

    #[test]
    fn handshake_and_execute_skip_events() {
        let input = concat!(
            "{\"QMP\":{\"version\":{}}}\n",
            "{\"event\":\"RESET\",\"data\":{}}\n",
            "{\"return\":{},\"id\":1}\n",
            "{\"return\":{\"status\":\"running\"},\"id\":2}\n"
        );
        let mut client = QmpClient::new(duplex(input.as_bytes())).unwrap();
        client.handshake().unwrap();
        let status = client.execute("query-status", None).unwrap();
        assert_eq!(status["status"], "running");
        let written = String::from_utf8(client.inner().write.clone()).unwrap();
        assert!(written.contains("qmp_capabilities"));
        assert!(written.contains("query-status"));
    }

    #[test]
    fn a_qmp_error_is_returned() {
        let input = concat!(
            "{\"QMP\":{}}\n",
            "{\"error\":{\"class\":\"CommandNotFound\",\"desc\":\"no\"},\"id\":1}\n"
        );
        let mut client = QmpClient::new(duplex(input.as_bytes())).unwrap();
        let err = client.execute("nope", None).unwrap_err();
        assert!(matches!(err, QmpError::Command { .. }));
    }

    #[test]
    fn pause_and_resume_use_the_qmp_commands() {
        let input = concat!(
            "{\"QMP\":{}}\n",
            "{\"return\":{},\"id\":1}\n",
            "{\"return\":{},\"id\":2}\n",
            "{\"return\":{\"running\":false},\"id\":3}\n"
        );
        let mut client = QmpClient::new(duplex(input.as_bytes())).unwrap();
        client.pause().unwrap();
        client.resume().unwrap();
        let status = client.status().unwrap();
        assert_eq!(status["running"], false);
        let written = String::from_utf8(client.inner().write.clone()).unwrap();
        assert!(written.contains("\"stop\""));
        assert!(written.contains("\"cont\""));
        assert!(written.contains("query-status"));
    }

    #[test]
    fn input_event_json_is_well_formed() {
        let event = input::key(true, "a");
        assert_eq!(event["type"], "key");
        assert_eq!(event["data"]["down"], true);
        assert_eq!(event["data"]["key"]["data"], "a");
    }
}

pub mod input {
    use serde_json::{json, Value};

    pub fn key(down: bool, qcode: &str) -> Value {
        json!({
            "type": "key",
            "data": { "down": down, "key": { "type": "qcode", "data": qcode } }
        })
    }

    pub fn pointer_move(x: i64, y: i64) -> Value {
        json!({ "type": "move", "data": { "x": x, "y": y } })
    }

    pub fn pointer_abs(position: (i64, i64)) -> Vec<Value> {
        vec![
            json!({ "type": "abs", "data": { "axis": "x", "value": position.0 } }),
            json!({ "type": "abs", "data": { "axis": "y", "value": position.1 } }),
        ]
    }

    pub fn pointer_button(down: bool, button: &str) -> Value {
        json!({ "type": "btn", "data": { "down": down, "button": button } })
    }
}
