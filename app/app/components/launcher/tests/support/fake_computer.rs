//! A computer in memory: its ports, its jobs and the installed program.

use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use async_trait::async_trait;
use jiff::{SignedDuration, Timestamp};
use launcher::{
    ClockService, FailedUpdateRepository, FailedUpdateValueObject, PermanentJobService,
    PermanentRunError, PermanentRunPorts, PortProbeService, PortUseEnum, RunLogRepository,
    RunningTrainerService, RunningTrainerValueObject, ServiceProgramRepository,
};

/// What a version that cannot start prints.
pub(crate) const REASON: &str = "the word list cannot be read";

/// The programs on its disk, each one only a version.
#[derive(Debug, Default)]
pub(crate) struct Programs {
    /// The version of the program that runs the command.
    pub(crate) at_hand: String,
    /// The version that cannot start.
    pub(crate) broken: Option<String>,
    /// The version in place, and the one kept beside it.
    pub(crate) installed: Option<String>,
    pub(crate) kept: Option<String>,
}

/// The state of the computer.
#[derive(Debug, Default)]
pub(crate) struct Computer {
    /// Another system than macOS.
    pub(crate) other_system: bool,
    /// The port the settings name.
    pub(crate) port: u16,
    pub(crate) programs: Programs,
    /// Whether the system keeps the installed program running.
    pub(crate) job: bool,
    /// The version the job runs, and its port.
    pub(crate) running: Option<(String, u16)>,
    /// The port of a trainer started by hand, and of another program.
    pub(crate) by_hand: Option<u16>,
    pub(crate) other_program: Option<u16>,
    /// How long someone goes on typing.
    pub(crate) typing_until: Timestamp,
    /// Whether a trainer was ended while someone typed.
    pub(crate) interrupted: bool,
    pub(crate) log: Vec<String>,
    pub(crate) failed_update: Option<FailedUpdateValueObject>,
    pub(crate) now: Timestamp,
}

/// Plays every part of the computer the permanent run needs.
#[derive(Debug, Default)]
pub(crate) struct FakeComputer(Mutex<Computer>);

impl FakeComputer {
    pub(crate) fn state(&self) -> MutexGuard<'_, Computer> {
        self.0.lock().unwrap()
    }

    /// Someone types for so many seconds from now on.
    pub(crate) fn type_for(&self, seconds: i64) {
        let mut state = self.state();
        state.typing_until = state.now + SignedDuration::from_secs(seconds);
    }

    /// The computer behind each port of the component.
    pub(crate) fn ports(computer: &Arc<Self>) -> PermanentRunPorts {
        PermanentRunPorts {
            job: Arc::<Self>::clone(computer),
            programs: Arc::<Self>::clone(computer),
            failed_updates: Arc::<Self>::clone(computer),
            log: Arc::<Self>::clone(computer),
            trainers: Arc::<Self>::clone(computer),
            port_uses: Arc::<Self>::clone(computer),
            clock: Arc::<Self>::clone(computer),
        }
    }
}

#[async_trait]
impl PermanentJobService for FakeComputer {
    fn is_supported(&self) -> bool {
        !self.state().other_system
    }

    fn is_on(&self) -> Result<bool, PermanentRunError> {
        Ok(self.state().job)
    }

    fn start(&self) -> Result<(), PermanentRunError> {
        let mut state = self.state();
        state.job = true;
        let starts = state
            .programs
            .installed
            .clone()
            .filter(|version| state.programs.broken.as_ref() != Some(version));
        if starts.is_none() {
            state.log.push(format!("✗ {REASON}"));
        }
        state.running = starts.map(|version| (version, state.port));
        Ok(())
    }

    async fn stop(&self) -> Result<(), PermanentRunError> {
        let mut state = self.state();
        state.interrupted |= state.running.is_some() && state.now < state.typing_until;
        state.job = false;
        state.running = None;
        Ok(())
    }
}

impl ServiceProgramRepository for FakeComputer {
    fn install(&self) -> Result<(), PermanentRunError> {
        let mut state = self.state();
        let version = state.programs.at_hand.clone();
        state.programs.kept = state.programs.installed.replace(version);
        Ok(())
    }

    fn take_back(&self) -> Result<(), PermanentRunError> {
        let mut state = self.state();
        state.programs.installed = state.programs.kept.take();
        Ok(())
    }

    fn delete(&self) -> Result<(), PermanentRunError> {
        let mut state = self.state();
        state.programs.installed = None;
        state.programs.kept = None;
        state.failed_update = None;
        Ok(())
    }
}

impl FailedUpdateRepository for FakeComputer {
    fn find(&self) -> Result<Option<FailedUpdateValueObject>, PermanentRunError> {
        Ok(self.state().failed_update.clone())
    }

    fn save(&self, failed: &FailedUpdateValueObject) -> Result<(), PermanentRunError> {
        self.state().failed_update = Some(failed.clone());
        Ok(())
    }

    fn delete(&self) -> Result<(), PermanentRunError> {
        self.state().failed_update = None;
        Ok(())
    }
}

impl RunLogRepository for FakeComputer {
    fn last_lines(&self) -> Vec<String> {
        self.state().log.clone()
    }

    fn port(&self) -> Option<u16> {
        self.state().running.as_ref().map(|(_, port)| *port)
    }

    fn empty(&self) -> Result<(), PermanentRunError> {
        self.state().log.clear();
        Ok(())
    }
}

#[async_trait]
impl RunningTrainerService for FakeComputer {
    async fn find(&self, port: u16) -> Option<RunningTrainerValueObject> {
        let state = self.state();
        let typing = state.now < state.typing_until;
        let running = state.running.as_ref().filter(|(_, own)| *own == port);
        running.map(|(version, _)| RunningTrainerValueObject {
            version: version.clone(),
            typing,
        })
    }
}

#[async_trait]
impl PortProbeService for FakeComputer {
    async fn probe(&self, port: u16) -> PortUseEnum {
        let state = self.state();
        let own = state.running.as_ref().map(|(_, own)| *own);
        if state.other_program == Some(port) {
            PortUseEnum::OtherProgram
        } else if state.by_hand == Some(port) || own == Some(port) {
            PortUseEnum::Trainer
        } else {
            PortUseEnum::Free
        }
    }
}

#[async_trait]
impl ClockService for FakeComputer {
    fn now(&self) -> Timestamp {
        self.state().now
    }

    async fn pause(&self, length: Duration) {
        self.state().now += length;
    }
}
