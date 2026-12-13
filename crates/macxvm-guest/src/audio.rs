// MacXVM - guest audio device probe (Apache-2.0)
// https://github.com/shadow-x78/macxvm

use serde::{Deserialize, Serialize};

use crate::ssh::SshTarget;
use crate::GuestError;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AudioDevices {
    pub outputs: Vec<String>,
    pub inputs: Vec<String>,
}

impl AudioDevices {
    pub fn is_empty(&self) -> bool {
        self.outputs.is_empty() && self.inputs.is_empty()
    }
}

pub fn parse(text: &str) -> AudioDevices {
    let mut devices = AudioDevices::default();
    let mut current: Option<String> = None;
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.ends_with(':') && trimmed != "Devices:" && trimmed != "Audio:" {
            let name = trimmed.trim_end_matches(':');
            if line.len() - line.trim_start().len() >= 6 && !name.is_empty() {
                current = Some(name.to_string());
            }
            continue;
        }
        let Some(name) = current.as_ref() else {
            continue;
        };
        if trimmed.starts_with("Output Channels") && !devices.outputs.contains(name) {
            devices.outputs.push(name.clone());
        }
        if trimmed.starts_with("Input Channels") && !devices.inputs.contains(name) {
            devices.inputs.push(name.clone());
        }
    }
    devices
}

pub fn status(target: &SshTarget) -> Result<AudioDevices, GuestError> {
    let text = target.run_command("system_profiler SPAudioDataType 2>/dev/null")?;
    Ok(parse(&text))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"Audio:

    Devices:

        MacBook Pro Speakers:

          Default Output Device: Yes
          Output Channels: 2
          Current SampleRate: 48000

        MacBook Pro Microphone:

          Default Input Device: Yes
          Input Channels: 1
          Current SampleRate: 48000
"#;

    #[test]
    fn outputs_and_inputs_are_parsed() {
        let devices = parse(SAMPLE);
        assert_eq!(devices.outputs, vec!["MacBook Pro Speakers"]);
        assert_eq!(devices.inputs, vec!["MacBook Pro Microphone"]);
        assert!(!devices.is_empty());
    }

    #[test]
    fn no_devices_is_empty() {
        assert!(parse("Audio:\n    Devices:\n").is_empty());
    }
}
