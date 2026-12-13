// MacXVM - lifecycle state and idle transitions (Apache-2.0)
// https://github.com/shadow-x78/macxvm

use std::time::Duration;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum RuntimeState {
    Stopped,
    Starting,
    Running,
    Paused,
    Stopping,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum RuntimeEvent {
    Start,
    Started,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Action {
    Pause,
    Resume,
    Stop,
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
#[error("cannot apply {event:?} while {state:?}")]
pub struct TransitionError {
    pub state: RuntimeState,
    pub event: RuntimeEvent,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IdlePolicy {
    pub pause_after: Duration,
    pub stop_after: Duration,
}

impl Default for IdlePolicy {
    fn default() -> Self {
        Self {
            pause_after: Duration::from_secs(60),
            stop_after: Duration::from_secs(15 * 60),
        }
    }
}

#[derive(Debug, Clone)]
pub struct RuntimeMachine {
    state: RuntimeState,
    policy: IdlePolicy,
    last_activity: u64,
}

impl RuntimeMachine {
    pub fn new(policy: IdlePolicy, now_secs: u64) -> Self {
        Self {
            state: RuntimeState::Stopped,
            policy,
            last_activity: now_secs,
        }
    }

    #[cfg(test)]
    pub fn state(&self) -> RuntimeState {
        self.state.clone()
    }

    pub fn apply(&mut self, event: RuntimeEvent) -> Result<(), TransitionError> {
        let next = match (&self.state, &event) {
            (RuntimeState::Stopped, RuntimeEvent::Start) => RuntimeState::Starting,
            (RuntimeState::Starting, RuntimeEvent::Started) => RuntimeState::Running,
            _ => {
                return Err(TransitionError {
                    state: self.state.clone(),
                    event,
                })
            }
        };
        self.state = next;
        Ok(())
    }

    pub fn mark_activity(&mut self, now_secs: u64) {
        self.last_activity = now_secs;
    }

    pub fn tick(&mut self, now_secs: u64, app_windows: usize) -> Option<Action> {
        match self.state {
            RuntimeState::Running => {
                if app_windows > 0 {
                    self.last_activity = now_secs;
                    return None;
                }
                let idle = now_secs.saturating_sub(self.last_activity);
                if idle >= self.policy.stop_after.as_secs() {
                    self.state = RuntimeState::Stopping;
                    return Some(Action::Stop);
                }
                if idle >= self.policy.pause_after.as_secs() {
                    self.state = RuntimeState::Paused;
                    return Some(Action::Pause);
                }
                None
            }
            RuntimeState::Paused => {
                if app_windows > 0 {
                    self.last_activity = now_secs;
                    self.state = RuntimeState::Running;
                    return Some(Action::Resume);
                }
                let idle = now_secs.saturating_sub(self.last_activity);
                if idle >= self.policy.stop_after.as_secs() {
                    self.state = RuntimeState::Stopping;
                    return Some(Action::Stop);
                }
                None
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn running() -> RuntimeMachine {
        let mut m = RuntimeMachine::new(IdlePolicy::default(), 0);
        m.apply(RuntimeEvent::Start).unwrap();
        m.apply(RuntimeEvent::Started).unwrap();
        m
    }

    #[test]
    fn illegal_transitions_are_refused() {
        let mut m = RuntimeMachine::new(IdlePolicy::default(), 0);
        assert!(m.apply(RuntimeEvent::Started).is_err());
        m.apply(RuntimeEvent::Start).unwrap();
        assert!(m.apply(RuntimeEvent::Start).is_err());
    }

    #[test]
    fn idle_pauses_then_stops() {
        let mut m = running();
        assert_eq!(m.tick(30, 0), None);
        assert_eq!(m.tick(60, 0), Some(Action::Pause));
        assert_eq!(m.state(), RuntimeState::Paused);
        assert_eq!(m.tick(15 * 60, 0), Some(Action::Stop));
        assert_eq!(m.state(), RuntimeState::Stopping);
    }

    #[test]
    fn a_window_resumes_a_paused_runtime() {
        let mut m = running();
        m.tick(60, 0);
        assert_eq!(m.tick(61, 1), Some(Action::Resume));
        assert_eq!(m.state(), RuntimeState::Running);
    }

    #[test]
    fn activity_while_running_pushes_the_deadline() {
        let mut m = running();
        assert_eq!(m.tick(30, 1), None);
        assert_eq!(m.tick(80, 0), None);
        assert_eq!(m.tick(150, 0), Some(Action::Pause));
    }
}
