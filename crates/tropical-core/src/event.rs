use crate::Provider;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Failure {
    Quota,
    Weekly,
    RateLimit,
    Auth,
    Network,
    Outage,
    Context,
    Invalid,
    Denied,
    Cancelled,
    Crash,
    Timeout,
    Malformed,
    Unknown,
}
impl Failure {
    pub fn exhausted(self) -> bool {
        matches!(self, Self::Quota | Self::Weekly)
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Event {
    SessionStarted,
    Permissions(crate::Permission),
    EffortSelected(crate::Effort),
    WritePrepared(crate::Revision),
    WriteAborted,
    Reverted(String),
    ApprovalPending(crate::Operation),
    OperationStarted,
    OperationFinished(String),
    Decision {
        digest: String,
        scope: String,
    },
    Paused,
    Resolved,
    AutomationStarted {
        overnight: bool,
    },
    Progress,
    Verification(String),
    CompletionReport(String),
    ContextCompacted,
    ContextWindow {
        input: u64,
        capacity: u64,
    },
    UserMessage(String),
    AssistantMessage(String),
    /// Transient text for the interactive preview. Only complete replies are journaled.
    #[serde(skip)]
    AssistantDelta(String),
    RateWindow(crate::Window),
    ToolStarted(String),
    ToolCompleted(String),
    FileModified(String),
    CommandExecuted(String),
    PermissionRequested(String),
    UsageUpdated {
        input: u64,
        output: u64,
    },
    QuotaExhausted {
        kind: Failure,
        reset: Option<u64>,
    },
    ProviderUnavailable(Provider),
    CheckpointCreated(String),
    ProviderChanged(Provider),
    Route(String),
    NativeSession(String),
    Model(String),
    ReadOnlyCommandsAllowed,
    ProposalWithdrawn(String),
    TaskCompleted,
    TaskFailed(Failure),
    SessionInterrupted,
    Note {
        category: String,
        text: String,
    },
    Applied(String),
    ProposedDiff(String),
}
#[derive(Debug, Serialize, Deserialize)]
pub struct Record {
    pub id: Uuid,
    pub session: Uuid,
    pub task: Uuid,
    pub run: Uuid,
    pub at: u64,
    pub event: Event,
}
