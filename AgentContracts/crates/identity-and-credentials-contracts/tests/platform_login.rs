use cordis_rs::Service;
use identity_and_credentials_contracts::{
    platform_login::{
        self, LoginError, LoginScope, LoginSecret, LoginSession, LoginStatus, LoginTerminal,
        LogoutOutcome, PlatformAccount, PlatformAccountKey, PlatformLoginStorageKey,
        RemoteRevocation,
        local_command::{
            PlatformLoginCommand, PlatformLoginCommandEndpoint, PlatformLoginCommandResult,
            PlatformLoginOutcome, PlatformLoginPrompt,
        },
    },
    services::{PlatformAccountView, PlatformLoginService},
};
use std::{collections::BTreeMap, sync::Arc, time::Duration};
use tokio::sync::{mpsc, oneshot, watch};

/// SDV for the final states reported by the local platform login commands.
#[test]
fn sdv_platform_login_command_final_states() {
    use PlatformLoginCommandResult as Response;
    use PlatformLoginOutcome as Outcome;

    let session = fixture_session();
    let status = LoginStatus {
        provider_available: true,
        session: None,
    };
    let logout = LogoutOutcome {
        had_session: true,
        remote: RemoteRevocation::Revoked,
    };
    for response in [
        Response::Login(Outcome::Authenticated(session.clone())),
        Response::Login(Outcome::Terminal(LoginTerminal::Cancelled)),
        Response::Login(Outcome::UnknownAfterInterrupt),
        Response::Status(status.clone()),
        Response::Logout(logout),
    ] {
        match response {
            Response::Login(Outcome::Authenticated(value)) => assert_eq!(value, session),
            Response::Login(Outcome::Terminal(value)) => {
                assert_eq!(value, LoginTerminal::Cancelled)
            }
            Response::Login(Outcome::UnknownAfterInterrupt) => {}
            Response::Status(value) => assert_eq!(value, status),
            Response::Logout(value) => assert_eq!(value, logout),
        }
    }
}

/// SDV for receiving and acknowledging a prompt, then interrupting one sendable request.
#[tokio::test]
async fn sdv_platform_login_command_endpoint_acknowledges_prompt_and_observes_interrupt() {
    struct Endpoint(mpsc::Sender<()>);

    impl PlatformLoginCommandEndpoint for Endpoint {
        async fn request(
            &self,
            command: PlatformLoginCommand,
        ) -> Result<PlatformLoginCommandResult, LoginError> {
            let PlatformLoginCommand::Login {
                progress,
                mut interrupted,
            } = command
            else {
                return Err(LoginError::UnsupportedOperation);
            };
            let (displayed, display_confirmation) = oneshot::channel();
            progress
                .send(PlatformLoginPrompt {
                    verification_url: String::from("https://fixture.example.test/pair"),
                    user_code: Some(String::from("123456")),
                    displayed,
                })
                .await
                .map_err(|_| LoginError::AttemptUnavailable)?;
            display_confirmation
                .await
                .map_err(|_| LoginError::AttemptUnavailable)?;
            self.0
                .send(())
                .await
                .map_err(|_| LoginError::AttemptUnavailable)?;
            if interrupted.wait_for(|value| *value).await.is_err() {
                return Err(LoginError::AttemptUnavailable);
            }
            Ok(PlatformLoginCommandResult::Login(
                PlatformLoginOutcome::UnknownAfterInterrupt,
            ))
        }
    }

    async fn login(
        endpoint: &impl platform_login::PlatformLoginCommandEndpoint,
        command: platform_login::PlatformLoginCommand,
    ) -> Result<platform_login::PlatformLoginCommandResult, LoginError> {
        fn assert_send<T: Send>(_: &T) {}

        let request = endpoint.request(command);
        assert_send(&request);
        request.await
    }

    let (progress, mut prompts) = mpsc::channel(1);
    let (polling, mut poll_started) = mpsc::channel(1);
    let endpoint = Endpoint(polling);
    let (interrupt, interrupted) = watch::channel(false);
    let command = PlatformLoginCommand::Login {
        progress,
        interrupted,
    };
    let request = command.clone();
    drop(command);

    let (outcome, ()) = tokio::time::timeout(Duration::from_secs(2), async {
        tokio::join!(login(&endpoint, request), async {
            let prompt = prompts.recv().await.unwrap();
            assert_eq!(prompt.verification_url, "https://fixture.example.test/pair");
            assert_eq!(prompt.user_code.as_deref(), Some("123456"));
            assert_eq!(
                poll_started.try_recv(),
                Err(mpsc::error::TryRecvError::Empty)
            );
            prompt.displayed.send(()).unwrap();
            assert_eq!(poll_started.recv().await, Some(()));
            interrupt.send(true).unwrap();
        })
    })
    .await
    .unwrap();
    assert!(matches!(
        outcome,
        Ok(PlatformLoginCommandResult::Login(
            PlatformLoginOutcome::UnknownAfterInterrupt
        ))
    ));
}

/// SDV for opaque inputs and the stable login and account-view service slots.
#[test]
fn sdv_platform_login_service_names_and_secret_contract() {
    assert_eq!(
        PlatformLoginService::NAME,
        "codeagent.identity.platform_login.v1"
    );
    assert_eq!(
        PlatformAccountView::NAME,
        "codeagent.identity.platform_account_view.v1"
    );

    let secret = LoginSecret::new(String::from("fixture-credential")).unwrap();
    assert_eq!(secret.expose(), "fixture-credential");
    assert_eq!(format!("{secret:?}"), "LoginSecret([REDACTED])");
    let key = PlatformLoginStorageKey::new([1; 32]).unwrap();
    assert_eq!(key.expose(), &[1; 32]);
    assert_eq!(format!("{key:?}"), "PlatformLoginStorageKey([REDACTED])");
    assert!(matches!(
        LoginSecret::new(String::new()),
        Err(LoginError::InvalidInput)
    ));
    assert!(matches!(
        PlatformLoginStorageKey::new([0; 32]),
        Err(LoginError::InvalidInput)
    ));
}

/// SDV for the public account channel delivering identity and clearing it.
#[test]
fn sdv_subscribers_receive_public_session_and_withdrawal() {
    let scope = LoginScope::global();
    let (publisher, receiver) = watch::channel(Arc::new(BTreeMap::new()));
    let view = PlatformAccountView::new(receiver);
    let mut subscriber = view.subscribe();
    assert!(view.snapshot().is_empty());
    let session = fixture_session();
    publisher.send_replace(Arc::new(BTreeMap::from([(scope.clone(), session.clone())])));
    assert!(subscriber.has_changed().unwrap());
    assert_eq!(subscriber.borrow_and_update().get(&scope), Some(&session));
    assert_eq!(view.snapshot().get(&scope), Some(&session));

    publisher.send_replace(Arc::new(BTreeMap::new()));
    assert!(subscriber.has_changed().unwrap());
    assert!(subscriber.borrow_and_update().is_empty());
    assert!(view.snapshot().is_empty());
}

fn fixture_session() -> LoginSession {
    LoginSession {
        account: PlatformAccount {
            key: PlatformAccountKey {
                provider_id: String::from("fixture"),
                authority: String::from("https://fixture.example.test"),
                domain: String::from("fixture-org"),
                subject: String::from("fixture-account"),
            },
            display_name: Some(String::from("Fixture")),
            avatar_url: None,
            email: None,
        },
        expires_at: 600,
        login_version: 1,
        credential_version: 1,
    }
}
