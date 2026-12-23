//! In-process platform login requests between the local CLI and identity plugin.

use super::{LoginError, LoginSession, LoginStatus, LoginTerminal, LogoutOutcome};
use tokio::sync::{mpsc, oneshot, watch};

/// The platform login actions supported by the local command.
#[derive(Clone)]
pub enum PlatformLoginCommand {
    /// Drive an authorization attempt to completion in one request.
    Login {
        /// Deliver browser instructions to the local command when needed.
        progress: mpsc::Sender<PlatformLoginPrompt>,
        /// Observe whether the local command has been interrupted.
        interrupted: watch::Receiver<bool>,
    },
    /// Read the current public session state.
    Status,
    /// Clear the local session and report remote revocation.
    Logout,
}

/// Browser instructions the local command can show to the user.
#[derive(Debug)]
pub struct PlatformLoginPrompt {
    /// URL where the user completes authorization.
    pub verification_url: String,
    /// Code to enter in the browser when the provider requires one.
    pub user_code: Option<String>,
    /// Confirm the instructions were written and flushed before provider polling begins.
    /// Closing this sender before confirmation signals the caller could not show the prompt.
    pub displayed: oneshot::Sender<()>,
}

/// Final result of a login request.
pub enum PlatformLoginOutcome {
    /// A verified login committed a local session.
    Authenticated(LoginSession),
    /// The attempt ended without committing a new session.
    Terminal(LoginTerminal),
    /// The final outcome could not be determined after interruption.
    UnknownAfterInterrupt,
}

/// A public projection of the result of a local command.
pub enum PlatformLoginCommandResult {
    /// Final outcome of the authorization attempt.
    Login(PlatformLoginOutcome),
    /// Session and provider state.
    Status(LoginStatus),
    /// Result of clearing the session.
    Logout(LogoutOutcome),
}

/// Typed request endpoint used by the local platform login command.
pub trait PlatformLoginCommandEndpoint: Send + Sync {
    /// Send one login action and return the public result or a sanitized error.
    fn request(
        &self,
        command: PlatformLoginCommand,
    ) -> impl std::future::Future<Output = Result<PlatformLoginCommandResult, LoginError>> + Send;
}
