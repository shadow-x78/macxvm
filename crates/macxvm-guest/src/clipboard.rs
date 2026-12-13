// MacXVM - guest clipboard transport (Apache-2.0)
// https://github.com/shadow-x78/macxvm

use crate::shell::quote;
use crate::ssh::SshTarget;
use crate::GuestError;

pub const MAX_CLIPBOARD: usize = 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    ToHost,
    ToGuest,
}

#[derive(Debug, Default)]
pub struct ClipboardState {
    last_host: Option<String>,
    last_guest: Option<String>,
    initialized: bool,
}

impl ClipboardState {
    pub fn observe(&mut self, host: Option<&str>, guest: &str) -> Option<Direction> {
        let host_changed = self.last_host.as_deref() != host;
        let guest_changed = self.last_guest.as_deref() != Some(guest);
        let direction = if !self.initialized || host == Some(guest) {
            None
        } else if guest_changed {
            Some(Direction::ToHost)
        } else if host_changed && host.is_some() {
            Some(Direction::ToGuest)
        } else {
            None
        };
        self.initialized = true;
        self.last_host = host.map(str::to_string);
        self.last_guest = Some(guest.to_string());
        direction
    }
}

pub fn get(target: &SshTarget) -> Result<String, GuestError> {
    let text = target.run_command("pbpaste")?;
    if text.len() > MAX_CLIPBOARD {
        return Err(GuestError::Clipboard(
            "clipboard is larger than 1 MiB".into(),
        ));
    }
    Ok(text)
}

pub fn set(target: &SshTarget, text: &str) -> Result<(), GuestError> {
    if text.len() > MAX_CLIPBOARD {
        return Err(GuestError::Clipboard(
            "clipboard is larger than 1 MiB".into(),
        ));
    }
    let script = format!("printf '%s' {} | pbcopy", quote(text));
    target.run_script(&script)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_observation_only_sets_baselines() {
        let mut state = ClipboardState::default();
        assert_eq!(state.observe(Some("host"), "guest"), None);
    }

    #[test]
    fn a_guest_change_goes_to_the_host_and_does_not_loop() {
        let mut state = ClipboardState::default();
        state.observe(Some("same"), "same");
        assert_eq!(state.observe(Some("same"), "new"), Some(Direction::ToHost));
        assert_eq!(state.observe(Some("new"), "new"), None);
    }

    #[test]
    fn a_host_change_goes_to_the_guest_and_does_not_loop() {
        let mut state = ClipboardState::default();
        state.observe(Some("same"), "same");
        assert_eq!(state.observe(Some("new"), "same"), Some(Direction::ToGuest));
        assert_eq!(state.observe(Some("new"), "new"), None);
    }

    #[test]
    fn a_missing_host_clipboard_never_erases_the_guest() {
        let mut state = ClipboardState::default();
        state.observe(Some("same"), "same");
        assert_eq!(state.observe(None, "same"), None);
        assert_eq!(state.observe(None, "guest"), Some(Direction::ToHost));
    }

    #[test]
    fn a_simultaneous_change_prefers_the_guest() {
        let mut state = ClipboardState::default();
        state.observe(Some("old"), "old");
        assert_eq!(
            state.observe(Some("host"), "guest"),
            Some(Direction::ToHost)
        );
    }
}
