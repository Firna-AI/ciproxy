//! A public-pool Boat sandbox asks the control plane for the decision on
//! its job. A private-pool sandbox never asks.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use ciproxy_protocol::boat::{BoatJobDecision, BoatJobStart};
use ciproxy_protocol::guest::{AgentToGuest, GuestToAgent, JobDecision, JobPreparation};
use ciproxy_protocol::identifiers::{ImageId, JobId, OrganizationId, RunnerId};
use ciproxy_protocol::jobs::RefusalReason;
use ciproxy_protocol::runners::RunnerExit;
use ciproxy_protocol::runtime::{CachePermissions, RuntimeCredentials};
use ciproxy_protocol::secret::Secret;
use ciproxy_protocol::version::ProtocolVersion;
use tokio::sync::Notify;
use unimock::{Clause, MockFn, Unimock, matching};

use crate::boundary::{Channel, PowerMock, RunnerEvent, RunnerMock};
use crate::error::Error;
use crate::service::{Guest, Supervisor};

use super::{BoatChannel, ControlPlaneMock};

fn configure() -> AgentToGuest {
    AgentToGuest::ConfigureRunner {
        protocol_version: ProtocolVersion::CURRENT,
        runner_id: runner_id(),
        organization_id: OrganizationId("org-1".into()),
        registration: Secret::new("jit-for-one-runner"),
    }
}

fn runner_id() -> RunnerId {
    RunnerId("runner-7".into())
}

fn job_id() -> JobId {
    JobId("job-1".into())
}

fn runtime() -> RuntimeCredentials {
    RuntimeCredentials {
        docker_data_bytes: 0,
        proxy_url: String::new(),
        github_token: Secret::new("original-runtime"),
        cache_url: Secret::new("https://cache.example/"),
        results_url: Secret::new("https://results.example/"),
        permissions: CachePermissions {
            read: true,
            write: true,
        },
    }
}

fn starting() -> GuestToAgent {
    GuestToAgent::JobStarting {
        runner_id: runner_id(),
        job_id: job_id(),
        runtime: runtime(),
    }
}

/// A control plane that gives the answers in order and records each question.
fn answers(
    replies: Vec<Result<BoatJobDecision, ()>>,
) -> (impl Clause, Arc<Mutex<Vec<BoatJobStart>>>) {
    let replies = Arc::new(Mutex::new(VecDeque::from(replies)));
    let asked = Arc::new(Mutex::new(Vec::new()));
    let questions = asked.clone();
    let clause = ControlPlaneMock::job_start
        .each_call(matching!(_))
        .answers_arc(Arc::new(move |_, start| {
            questions.lock().unwrap().push(start);
            match replies.lock().unwrap().pop_front().expect("next answer") {
                Ok(answer) => Ok(answer),
                Err(()) => Err(Error::internal_message("fixture network error")),
            }
        }));
    (clause, asked)
}

fn public_channel(control: Unimock) -> BoatChannel {
    BoatChannel::new(configure(), Box::new(control), true, Duration::ZERO)
}

#[tokio::test]
async fn public_pool_asks_again_after_pending_and_errors_until_refused() {
    let (control, asked) = answers(vec![
        Ok(BoatJobDecision::Pending),
        Err(()),
        Ok(BoatJobDecision::Refused {
            reason: RefusalReason::Fork,
        }),
    ]);
    let mut channel = public_channel(Unimock::new(control));
    assert_eq!(channel.receive().await.unwrap(), Some(configure()));
    channel.send(starting()).await.unwrap();
    assert_eq!(
        channel.receive().await.unwrap(),
        Some(AgentToGuest::PrepareJob {
            job_id: job_id(),
            decision: JobDecision::Refused {
                reason: RefusalReason::Fork
            },
        })
    );
    let expected = BoatJobStart {
        runner_id: runner_id(),
        job_id: job_id(),
    };
    assert_eq!(*asked.lock().unwrap(), vec![expected; 3]);
}

#[tokio::test]
async fn public_pool_github_only_is_asked_once_for_a_reconnected_hook() {
    let (control, asked) = answers(vec![Ok(BoatJobDecision::GitHubOnly)]);
    let mut channel = public_channel(Unimock::new(control));
    channel.receive().await.unwrap();
    channel.send(starting()).await.unwrap();
    assert_eq!(
        channel.receive().await.unwrap(),
        Some(AgentToGuest::PrepareJob {
            job_id: job_id(),
            decision: JobDecision::GitHubOnly,
        })
    );
    // The supervisor replays the saved decision to a reconnected hook.
    channel.send(starting()).await.unwrap();
    tokio::select! {
        biased;
        _ = channel.receive() => panic!("a decided job needs no second question"),
        () = std::future::ready(()) => {}
    }
    assert_eq!(asked.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn private_pool_never_asks_the_control_plane() {
    let mut channel = BoatChannel::new(
        configure(),
        Box::new(Unimock::new(())),
        false,
        Duration::ZERO,
    );
    assert!(!channel.job_hook());
    channel.receive().await.unwrap();
    channel.send(starting()).await.unwrap();
    tokio::select! {
        biased;
        _ = channel.receive() => panic!("a private sandbox waits for no decision"),
        () = std::future::ready(()) => {}
    }
}

#[tokio::test]
async fn refused_boat_job_ends_with_the_exit_report_after_the_runner_exits() {
    let (control, _) = answers(vec![
        Ok(BoatJobDecision::Pending),
        Ok(BoatJobDecision::Refused {
            reason: RefusalReason::Fork,
        }),
    ]);
    let reports = Arc::new(Mutex::new(Vec::new()));
    let reported = reports.clone();
    let control = Unimock::new((
        control,
        ControlPlaneMock::report_exit
            .each_call(matching!(_))
            .answers_arc(Arc::new(move |_, message| {
                reported.lock().unwrap().push(message);
                Ok(())
            })),
    ));
    let refused = Arc::new(Notify::new());
    let worker = refused.clone();
    let events = Arc::new(Mutex::new(VecDeque::from(vec![
        RunnerEvent::Ready,
        RunnerEvent::Starting {
            job_id: job_id(),
            runtime: runtime(),
        },
    ])));
    let decisions = Arc::new(Mutex::new(Vec::new()));
    let decided = decisions.clone();
    let runner = Unimock::new((
        RunnerMock::start.some_call(matching!(_)).returns(Ok(())),
        RunnerMock::next_event
            .each_call(matching!())
            .answers_arc(Arc::new(move |_| {
                let events = events.clone();
                let refused = refused.clone();
                Box::pin(async move {
                    let event = events.lock().unwrap().pop_front();
                    match event {
                        Some(event) => Ok(event),
                        // The Worker fails the refused job, and the runner exits.
                        None => {
                            refused.notified().await;
                            Ok(RunnerEvent::Exited(RunnerExit { code: Some(0) }))
                        }
                    }
                })
            })),
        RunnerMock::prepare
            .some_call(matching!(_, _))
            .answers_arc(Arc::new(move |_, job, decision| {
                decided.lock().unwrap().push((job, decision));
                worker.notify_one();
                Ok(JobPreparation::default())
            })),
    ));
    let mut guest = Supervisor {
        image_id: ImageId("image-1".into()),
        channel: Box::new(public_channel(control)),
        runner: Box::new(runner),
        power: Box::new(Unimock::new(
            PowerMock::shutdown.some_call(matching!()).returns(Ok(())),
        )),
    };
    guest.run().await.unwrap();

    assert_eq!(
        *decisions.lock().unwrap(),
        vec![(
            job_id(),
            JobDecision::Refused {
                reason: RefusalReason::Fork
            }
        )]
    );
    assert_eq!(
        *reports.lock().unwrap(),
        vec![GuestToAgent::RunnerExited {
            runner_id: runner_id(),
            exit: RunnerExit { code: Some(0) },
        }]
    );
}

#[test]
fn only_a_registration_with_a_job_start_url_enables_the_hook() {
    use std::os::unix::fs::PermissionsExt;

    let directory = tempfile::tempdir().unwrap();
    for (public, expected) in [(false, false), (true, true)] {
        let path = directory.path().join("registration.json");
        let mut file = serde_json::json!({
            "configure": configure(),
            "exit_report_url": "https://control.example/hooks/boat/runner-exit",
            "exit_report_token": "fixture-exit-token",
        });
        if public {
            file["job_start_url"] = "https://control.example/hooks/boat/job-start".into();
        }
        std::fs::write(&path, file.to_string()).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600)).unwrap();
        let channel = BoatChannel::from_file(&path).unwrap();
        assert_eq!(channel.job_hook(), expected, "public pool: {public}");
        assert!(!path.exists(), "the guest removes the consumed file");
    }
}
