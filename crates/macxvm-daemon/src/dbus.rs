// MacXVM - org.macxvm.Daemon D-Bus surface (Apache-2.0)
// https://github.com/shadow-x78/macxvm

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde_json::Value;
use zbus::interface;

use crate::protocol::{arg, command, ControlClient};

pub const BUS_NAME: &str = "org.macxvm.Daemon";
pub const OBJECT_PATH: &str = "/org/macxvm/Daemon";

struct Service {
    client: Mutex<ControlClient>,
}

impl Service {
    fn call(&self, cmd: &str, args: Value) -> String {
        let mut client = self.client.lock().unwrap();
        match client.request(cmd, args) {
            Ok(value) => value.to_string(),
            Err(error) => format!("ERR: {error}"),
        }
    }
}

#[interface(name = "org.macxvm.Daemon")]
impl Service {
    fn ping(&self) -> String {
        "pong".into()
    }

    fn status(&self) -> String {
        self.call(command::STATUS, Value::Null)
    }

    fn pause(&self) -> String {
        self.call(command::PAUSE, Value::Null)
    }

    fn resume(&self) -> String {
        self.call(command::RESUME, Value::Null)
    }

    fn powerdown(&self) -> String {
        self.call(command::POWERDOWN, Value::Null)
    }

    fn shutdown(&self) -> String {
        self.call(command::SHUTDOWN, Value::Null)
    }

    fn latency(&self) -> i64 {
        let mut client = self.client.lock().unwrap();
        match client.latency() {
            Ok(Some(us)) => us.min(i64::MAX as u64) as i64,
            _ => -1,
        }
    }

    fn windows(&self) -> String {
        self.call(command::WINDOWS, Value::Null)
    }

    fn apps(&self) -> String {
        self.call(command::APPS, Value::Null)
    }

    fn audio(&self) -> String {
        self.call(command::AUDIO, Value::Null)
    }

    fn installer(&self) -> bool {
        let mut client = self.client.lock().unwrap();
        client.installer().unwrap_or(true)
    }

    fn clipboard_get(&self) -> String {
        let mut client = self.client.lock().unwrap();
        client
            .clipboard_get()
            .unwrap_or_else(|e| format!("ERR: {e}"))
    }

    fn clipboard_set(&self, text: &str) -> String {
        self.call(
            command::CLIPBOARD_SET,
            serde_json::json!({ arg::TEXT: text }),
        )
    }

    fn launch(&self, bundle_id: &str) -> String {
        self.call(
            command::LAUNCH,
            serde_json::json!({ arg::BUNDLE_ID: bundle_id }),
        )
    }

    fn input(&self, events_json: &str) -> String {
        let events: Vec<Value> = match serde_json::from_str(events_json) {
            Ok(events) => events,
            Err(error) => return format!("ERR: {error}"),
        };
        self.call(command::INPUT, serde_json::json!({ arg::EVENTS: events }))
    }
}

pub fn start(control_socket: PathBuf, stop: Arc<AtomicBool>) {
    std::thread::spawn(move || {
        let mut client = None;
        while !stop.load(Ordering::Relaxed) {
            match ControlClient::connect(&control_socket) {
                Ok(candidate) => {
                    client = Some(candidate);
                    break;
                }
                Err(_) => std::thread::sleep(Duration::from_millis(200)),
            }
        }
        let Some(client) = client else { return };
        let service = Service {
            client: Mutex::new(client),
        };
        let connection = match zbus::block_on(async {
            zbus::connection::Builder::session()
                .name(BUS_NAME)
                .serve_at(OBJECT_PATH, service)
                .build()
                .await
        }) {
            Ok(connection) => connection,
            Err(error) => {
                eprintln!("macxvm-daemon: D-Bus {BUS_NAME}: {error}");
                return;
            }
        };
        eprintln!("macxvm-daemon: D-Bus {BUS_NAME} {OBJECT_PATH}");
        while !stop.load(Ordering::Relaxed) {
            std::thread::sleep(Duration::from_millis(200));
        }
        drop(connection);
    });
}
