// MacXVM - first-run setup state machine (Apache-2.0)
// https://github.com/shadow-x78/macxvm

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SetupPhase {
    HostCheck,
    Backend,
    Machine,
    Installer,
    Provisioning,
    AppLibrary,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SetupEvent {
    HostPassed,
    BackendBuilt,
    MachineCreated,
    InstallerBooted,
    Provisioned,
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
#[error("cannot apply {event:?} during {phase:?}")]
pub struct SetupError {
    pub phase: SetupPhase,
    pub event: SetupEvent,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SetupState {
    phase: SetupPhase,
}

impl Default for SetupState {
    fn default() -> Self {
        Self {
            phase: SetupPhase::HostCheck,
        }
    }
}

impl SetupState {
    pub fn new() -> Self {
        Self::default()
    }

    #[cfg(test)]
    pub fn phase(&self) -> SetupPhase {
        self.phase
    }

    pub fn advance(&mut self, event: SetupEvent) -> Result<SetupPhase, SetupError> {
        let next = match (self.phase, event) {
            (SetupPhase::HostCheck, SetupEvent::HostPassed) => SetupPhase::Backend,
            (SetupPhase::Backend, SetupEvent::BackendBuilt) => SetupPhase::Machine,
            (SetupPhase::Machine, SetupEvent::MachineCreated) => SetupPhase::Installer,
            (SetupPhase::Installer, SetupEvent::InstallerBooted) => SetupPhase::Provisioning,
            (SetupPhase::Provisioning, SetupEvent::Provisioned) => SetupPhase::AppLibrary,
            _ => {
                return Err(SetupError {
                    phase: self.phase,
                    event,
                })
            }
        };
        self.phase = next;
        Ok(next)
    }

    pub fn next_step(&self) -> &'static str {
        match self.phase {
            SetupPhase::HostCheck => "Fix the required `macxvm doctor` failures.",
            SetupPhase::Backend => "Run `macxvm backend build --yes`, then `macxvm backend verify`.",
            SetupPhase::Machine => {
                "Run `macxvm create NAME --macos tahoe --start` to make the VM and open its installer."
            }
            SetupPhase::Installer => {
                "Complete the macOS installer in `macxvm desktop NAME`, then run `macxvm provision NAME`."
            }
            SetupPhase::Provisioning => {
                "Enable Remote Login in the guest, add the MacXVM key, and rerun `macxvm provision NAME`."
            }
            SetupPhase::AppLibrary => "Install applications with `macxvm apps`, then start one.",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_happy_path_reaches_done() {
        let mut state = SetupState::new();
        for event in [
            SetupEvent::HostPassed,
            SetupEvent::BackendBuilt,
            SetupEvent::MachineCreated,
            SetupEvent::InstallerBooted,
            SetupEvent::Provisioned,
        ] {
            state.advance(event).unwrap();
        }
        assert_eq!(state.phase(), SetupPhase::AppLibrary);
    }

    #[test]
    fn an_out_of_order_event_is_refused() {
        let mut state = SetupState::new();
        assert!(state.advance(SetupEvent::BackendBuilt).is_err());
        assert_eq!(state.phase(), SetupPhase::HostCheck);
    }

    #[test]
    fn every_phase_names_a_next_step() {
        let mut state = SetupState::new();
        assert!(!state.next_step().is_empty());
        for event in [
            SetupEvent::HostPassed,
            SetupEvent::BackendBuilt,
            SetupEvent::MachineCreated,
            SetupEvent::InstallerBooted,
            SetupEvent::Provisioned,
        ] {
            state.advance(event).unwrap();
            assert!(!state.next_step().is_empty());
        }
    }
}
