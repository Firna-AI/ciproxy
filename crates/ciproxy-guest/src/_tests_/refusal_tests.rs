//! A refused job reaches the runner as a refusal, and the guest then ends
//! with the runner, so the job VM ends with the job.

use std::collections::VecDeque;
use std::future::pending;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use ciproxy_protocol::guest::{AgentToGuest, GuestToAgent, JobDecision, JobPreparation};
use ciproxy_protocol::identifiers::{JobId, RunnerId};
use ciproxy_protocol::jobs::RefusalReason;
use ciproxy_protocol::runners::RunnerExit;
use ciproxy_protocol::runtime::{CachePermissions, RuntimeCredentials};
use ciproxy_protocol::secret::Secret;
use unimock::{MockFn, Unimock, matching};

use crate::boundary::{ChannelMock, RunnerEvent, RunnerMock};
use crate::service::Guest;

use super::service_tests::support::{Observation, configure, supervisor};

fn runtime() -> RuntimeCredentials {
    RuntimeCredentials {
        docker_data_bytes: 0,
        proxy_url: String::new(),
        github_token: Secret::new("original-runtime"),
        cache_url: Secret::new("https://cache.example/"),
        results_url: Secret::new("https://results.example/"),
        permissions: CachePermissions {
            read: true,
            write: false,
        },
    }
}

#[tokio::test]
async fn refused_job_reaches_the_runner_and_the_guest_powers_off_after_its_exit() {
    let refused = JobDecision::Refused {
        reason: RefusalReason::Fork,
    };
    let job_id = JobId("job-1".to_owned());
    let commands = Arc::new(Mutex::new(VecDeque::from(vec![
        configure(),
        AgentToGuest::PrepareJob {
            job_id: job_id.clone(),
            decision: refused.clone(),
        },
    ])));
    let assigned = Arc::new(AtomicBool::new(false));
    let started = assigned.clone();
    let trace = Arc::new(Mutex::new(Vec::new()));
    let sent = trace.clone();
    let control = Unimock::new((
        ChannelMock::receive
            .each_call(matching!())
            .answers_arc(Arc::new(move |_| {
                let commands = commands.clone();
                let assigned = assigned.clone();
                Box::pin(async move {
                    let next = {
                        let mut commands = commands.lock().unwrap();
                        let waiting =
                            matches!(commands.front(), Some(AgentToGuest::PrepareJob { .. }))
                                && !assigned.load(Ordering::SeqCst);
                        if waiting { None } else { commands.pop_front() }
                    };
                    match next {
                        Some(command) => Ok(Some(command)),
                        None => pending().await,
                    }
                })
            })),
        ChannelMock::send
            .each_call(matching!(_))
            .answers_arc(Arc::new(move |_, message| {
                if matches!(message, GuestToAgent::JobStarting { .. }) {
                    started.store(true, Ordering::SeqCst);
                }
                sent.lock().unwrap().push(Observation::Message(message));
                Ok(())
            })),
    ));
    let decisions = Arc::new(Mutex::new(Vec::new()));
    let decided = decisions.clone();
    let events = Arc::new(Mutex::new(VecDeque::from(vec![
        RunnerEvent::Starting {
            job_id: job_id.clone(),
            runtime: runtime(),
        },
        RunnerEvent::Exited(RunnerExit { code: Some(0) }),
    ])));
    let process = Unimock::new((
        RunnerMock::start.some_call(matching!(_)).returns(Ok(())),
        RunnerMock::next_event
            .each_call(matching!())
            .answers_arc(Arc::new(move |_| {
                let events = events.clone();
                Box::pin(async move {
                    let event = events.lock().unwrap().pop_front();
                    match event {
                        Some(event) => Ok(event),
                        None => pending().await,
                    }
                })
            })),
        RunnerMock::prepare
            .some_call(matching!(_, _))
            .answers_arc(Arc::new(move |_, job, decision| {
                decided.lock().unwrap().push((job, decision));
                Ok(JobPreparation::default())
            })),
    ));
    let mut guest = supervisor(control, process, &trace);
    guest.run().await.unwrap();

    assert_eq!(*decisions.lock().unwrap(), vec![(job_id.clone(), refused)]);
    let runner_id = RunnerId("runner-7".to_owned());
    let trace = trace.lock().unwrap();
    let tail = &trace[trace.len() - 3..];
    assert_eq!(
        tail,
        [
            Observation::Message(GuestToAgent::JobPrepared {
                runner_id: runner_id.clone(),
                job_id,
                outcome: JobPreparation::default(),
            }),
            Observation::Message(GuestToAgent::RunnerExited {
                runner_id,
                exit: RunnerExit { code: Some(0) },
            }),
            Observation::Poweroff,
        ]
    );
}
