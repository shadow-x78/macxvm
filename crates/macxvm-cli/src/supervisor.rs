// MacXVM - idle policy wiring (Apache-2.0)
// https://github.com/shadow-x78/macxvm

use crate::state::{Action, RuntimeMachine};

pub trait RuntimeControl {
    fn pause(&mut self) -> Result<(), String>;
    fn resume(&mut self) -> Result<(), String>;
    fn stop(&mut self) -> Result<(), String>;
}

pub struct Supervisor<C: RuntimeControl> {
    machine: RuntimeMachine,
    control: C,
}

impl<C: RuntimeControl> Supervisor<C> {
    pub fn new(machine: RuntimeMachine, control: C) -> Self {
        Self { machine, control }
    }

    pub fn mark_activity(&mut self, now_secs: u64) {
        self.machine.mark_activity(now_secs);
    }

    pub fn control_mut(&mut self) -> &mut C {
        &mut self.control
    }

    pub fn poll(&mut self, now_secs: u64, app_windows: usize) -> Result<Option<Action>, String> {
        let action = self.machine.tick(now_secs, app_windows);
        match action {
            Some(Action::Pause) => self.control.pause()?,
            Some(Action::Resume) => self.control.resume()?,
            Some(Action::Stop) => self.control.stop()?,
            None => {}
        }
        Ok(action)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{IdlePolicy, RuntimeEvent};
    use std::time::Duration;

    #[derive(Default)]
    struct FakeControl {
        pauses: usize,
        resumes: usize,
        stops: usize,
    }

    impl RuntimeControl for FakeControl {
        fn pause(&mut self) -> Result<(), String> {
            self.pauses += 1;
            Ok(())
        }
        fn resume(&mut self) -> Result<(), String> {
            self.resumes += 1;
            Ok(())
        }
        fn stop(&mut self) -> Result<(), String> {
            self.stops += 1;
            Ok(())
        }
    }

    fn running() -> RuntimeMachine {
        let mut machine = RuntimeMachine::new(
            IdlePolicy {
                pause_after: Duration::from_secs(60),
                stop_after: Duration::from_secs(600),
            },
            0,
        );
        machine.apply(RuntimeEvent::Start).unwrap();
        machine.apply(RuntimeEvent::Started).unwrap();
        machine
    }

    #[test]
    fn idle_pauses_then_stops_through_the_control() {
        let mut supervisor = Supervisor::new(running(), FakeControl::default());
        assert_eq!(supervisor.poll(60, 0).unwrap(), Some(Action::Pause));
        assert_eq!(supervisor.poll(600, 0).unwrap(), Some(Action::Stop));
        assert_eq!(supervisor.control.pauses, 1);
        assert_eq!(supervisor.control.stops, 1);
    }

    #[test]
    fn a_window_resumes_the_vm() {
        let mut supervisor = Supervisor::new(running(), FakeControl::default());
        supervisor.poll(60, 0).unwrap();
        assert_eq!(supervisor.poll(61, 1).unwrap(), Some(Action::Resume));
        assert_eq!(supervisor.control.resumes, 1);
    }

    #[test]
    fn a_control_error_is_returned_without_swallowing_it() {
        struct Broken;
        impl RuntimeControl for Broken {
            fn pause(&mut self) -> Result<(), String> {
                Err("QMP closed".into())
            }
            fn resume(&mut self) -> Result<(), String> {
                Ok(())
            }
            fn stop(&mut self) -> Result<(), String> {
                Ok(())
            }
        }
        let mut supervisor = Supervisor::new(running(), Broken);
        assert_eq!(supervisor.poll(60, 0).unwrap_err(), "QMP closed");
    }
}
