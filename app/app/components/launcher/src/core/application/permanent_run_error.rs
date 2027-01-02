//! Why a command of the permanent run failed.

/// What stands in the way of the permanent run.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum PermanentRunError {
    /// Another system than macOS.
    #[error("the permanent run needs macOS")]
    NeedsMacos,
    /// A trainer that the permanent run did not start answers at the port.
    #[error("a trainer started by hand runs at port {port}")]
    TrainerRuns { port: u16 },
    /// Another program holds the port.
    #[error("port {port} is used by another program")]
    PortTaken { port: u16 },
    /// The program does not answer after its start, and none ran before.
    #[error("the trainer did not start")]
    NotStarted { last_lines: Vec<String> },
    /// The program does not answer after its start; the one before it is back.
    #[error("the trainer did not start, the previous one is back")]
    TakenBack {
        /// The version that answers again; nothing when it is silent too.
        previous: Option<String>,
        last_lines: Vec<String>,
    },
    /// A file or the system refused.
    #[error("{0}")]
    Refused(String),
}

#[cfg(test)]
#[path = "permanent_run_error_test.rs"]
mod permanent_run_error_test;
