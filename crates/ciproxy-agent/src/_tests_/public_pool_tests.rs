//! A public-pool job waits before its first step until the control plane
//! decides, and a saved refusal replays instead of a GitHub-only release.

use std::sync::{Arc, Mutex};

use ciproxy_protocol::agent::{ControlMessage, JobPreparationOutcome};
use ciproxy_protocol::guest::{AgentToGuest, JobDecision};
use ciproxy_protocol::identifiers::{CommandId, JobId, OrganizationId, RunnerId};
use ciproxy_protocol::jobs::RefusalReason;
use ciproxy_protocol::runners::{RunnerPool, RunnerSpec};
use unimock::{MockFn, Unimock, matching};

use crate::boundaries::{CacheMock, GuestProvenance, StoreMock, VmsMock};
use crate::cache_authority_tests::{facts, original, starting};
use crate::controller::{Agent, Controller};
use crate::fixtures::{applied, controller, report_dependencies, spec, start_image, vm};
use crate::state::{MachineState, VmRecord};

type Sent = Arc<Mutex<Vec<JobDecision>>>;

fn outcome(outcome: JobPreparationOutcome) -> ControlMessage {
    ControlMessage::JobPreparation {
        command_id: CommandId("outcome".into()),
        runner_id: RunnerId("job".into()),
        job_id: JobId("job-1".into()),
        outcome,
    }
}

fn github_only() -> ControlMessage {
    outcome(JobPreparationOutcome::GitHubOnly {
        organization_id: OrganizationId("org-1".into()),
    })
}

fn refused() -> ControlMessage {
    outcome(JobPreparationOutcome::Refused {
        organization_id: OrganizationId("org-1".into()),
        reason: RefusalReason::Fork,
    })
}

fn public_vm() -> VmRecord {
    VmRecord {
        pool: RunnerPool::Public,
        ..vm("job", false)
    }
}

fn agent(state: MachineState, sent: &Sent) -> Controller {
    let decisions = sent.clone();
    let mut agent = controller(
        state,
        Unimock::new((
            StoreMock::save
                .each_call(matching!(_))
                .answers(&|_, _| Ok(())),
            VmsMock::send
                .each_call(matching!(_, _))
                .answers_arc(Arc::new(move |_, _, message| {
                    if let AgentToGuest::PrepareJob { decision, .. } = message {
                        decisions.lock().unwrap().push(decision.clone());
                    }
                    Ok(())
                })),
        ))
        .no_verify_in_drop(),
    );
    agent.cache = Arc::new(
        Unimock::new((
            CacheMock::handoff
                .each_call(matching!(_, _, _))
                .answers(&|_, _, _, _| Ok(())),
            CacheMock::prepare
                .each_call(matching!(_, _))
                .answers(&|_, _, _| Ok(None)),
            CacheMock::fallback
                .each_call(matching!(_))
                .answers(&|_, _| Ok(())),
        ))
        .no_verify_in_drop(),
    );
    agent
}

fn one_vm(record: VmRecord) -> MachineState {
    MachineState {
        runners: vec![record],
        ..MachineState::default()
    }
}

#[tokio::test]
async fn public_job_waits_through_each_release_path_until_trusted_facts() {
    let operations = [
        "disconnect",
        "offline start",
        "drain",
        "remove",
        "stop",
        "github only",
    ];
    for operation in operations {
        let sent = Sent::default();
        let agent = agent(one_vm(public_vm()), &sent);
        if operation == "offline start" {
            agent.control_connection(false).await.unwrap();
        }
        let provenance = GuestProvenance::InitialConfiguration;
        agent
            .guest(provenance, "job", starting(original()))
            .await
            .unwrap();
        let command_id = CommandId("hold".into());
        match operation {
            "disconnect" => agent.control_connection(false).await.unwrap(),
            "drain" => drop(agent.control(ControlMessage::Drain { command_id }).await),
            "remove" => agent.remove().await.unwrap(),
            "stop" => drop(
                agent
                    .control(ControlMessage::StopRunner {
                        command_id,
                        organization_id: OrganizationId("org-1".into()),
                        runner_id: RunnerId("job".into()),
                    })
                    .await,
            ),
            "github only" => drop(agent.control(github_only()).await.unwrap()),
            _ => {}
        }
        assert_eq!(*sent.lock().unwrap(), vec![], "{operation}");
        agent.control_connection(true).await.unwrap();
        agent.control(facts()).await.unwrap();
        assert_eq!(
            *sent.lock().unwrap(),
            vec![JobDecision::GitHubOnly],
            "{operation}: trusted facts release the job"
        );
    }
}

#[tokio::test]
async fn private_job_still_gets_github_only_when_the_connection_drops() {
    let sent = Sent::default();
    let agent = agent(one_vm(vm("job", false)), &sent);
    let provenance = GuestProvenance::InitialConfiguration;
    agent
        .guest(provenance, "job", starting(original()))
        .await
        .unwrap();
    agent.control_connection(false).await.unwrap();
    assert_eq!(*sent.lock().unwrap(), vec![JobDecision::GitHubOnly]);
}

#[tokio::test]
async fn saved_refusal_replays_to_reconnected_and_restarted_guests() {
    let refusal = JobDecision::Refused {
        reason: RefusalReason::Fork,
    };
    let sent = Sent::default();
    let agent = agent(one_vm(public_vm()), &sent);
    let provenance = GuestProvenance::InitialConfiguration;
    agent
        .guest(provenance, "job", starting(original()))
        .await
        .unwrap();
    agent.control(refused()).await.unwrap();
    assert_eq!(*sent.lock().unwrap(), vec![refusal.clone()]);
    let saved = agent.state.lock().await.clone();
    assert_eq!(saved.runners[0].refusal, Some(RefusalReason::Fork));

    agent.control(github_only()).await.unwrap();
    agent.control_connection(false).await.unwrap();
    agent
        .control(ControlMessage::Drain {
            command_id: CommandId("drain".into()),
        })
        .await
        .unwrap();
    agent
        .guest(GuestProvenance::Recovery, "job", starting(original()))
        .await
        .unwrap();
    agent.control_connection(true).await.unwrap();
    agent.control(facts()).await.unwrap();
    assert!(
        sent.lock()
            .unwrap()
            .iter()
            .all(|decision| *decision == refusal),
        "{:?}",
        sent.lock().unwrap()
    );
    assert_eq!(sent.lock().unwrap().len(), 3, "reconnect and facts replay");

    let restarted_sent = Sent::default();
    let restarted = self::agent(saved, &restarted_sent);
    restarted.control_connection(false).await.unwrap();
    restarted
        .guest(GuestProvenance::Recovery, "job", starting(original()))
        .await
        .unwrap();
    assert_eq!(*restarted_sent.lock().unwrap(), vec![refusal]);
}

#[tokio::test]
async fn start_saves_the_pool_and_a_retry_must_name_the_same_pool() {
    let saved = Arc::new(Mutex::new(Vec::new()));
    let states = saved.clone();
    let mock = Unimock::new((
        report_dependencies(),
        start_image(),
        StoreMock::save
            .each_call(matching!(_))
            .answers_arc(Arc::new(move |_, state| {
                states.lock().unwrap().push(state.clone());
                Ok(())
            })),
        VmsMock::allocate
            .some_call(matching!(_, _))
            .answers(&|_, report, _| {
                Ok(VmRecord {
                    report,
                    ..vm("new", false)
                })
            }),
        VmsMock::start.some_call(matching!(_, _)).returns(Ok(())),
        CacheMock::budget
            .each_call(matching!(_))
            .answers(&|_, _| Ok(())),
    ))
    .no_verify_in_drop();
    let agent = controller(MachineState::default(), mock);
    let public = RunnerSpec {
        pool: RunnerPool::Public,
        ..spec()
    };
    let start = |runner| ControlMessage::StartRunner {
        command_id: CommandId("command-1".to_owned()),
        runner,
    };
    assert_eq!(agent.control(start(public)).await.unwrap(), applied());
    assert_eq!(agent.state.lock().await.runners[0].pool, RunnerPool::Public);
    assert!(
        saved
            .lock()
            .unwrap()
            .iter()
            .all(|state| state.runners[0].pool == RunnerPool::Public),
        "the first saved record already names the pool"
    );
    assert_ne!(agent.control(start(spec())).await.unwrap(), applied());
}

#[test]
fn a_saved_record_without_pool_or_refusal_is_private_and_not_refused() {
    let mut value = serde_json::to_value(public_vm()).unwrap();
    let record = value.as_object_mut().unwrap();
    record.remove("pool").unwrap();
    record.remove("refusal").unwrap();
    let restored: VmRecord = serde_json::from_value(value).unwrap();
    assert_eq!(restored, vm("job", false));
}
