//! A hosted refusal reaches the guest and never becomes a GitHub-only release.

use std::sync::{Arc, Mutex};

use ciproxy_protocol::agent::{
    AgentMessage, CommandOutcome, ControlMessage, JobPreparationOutcome,
};
use ciproxy_protocol::guest::{AgentToGuest, JobDecision};
use ciproxy_protocol::identifiers::{CommandId, JobId, OrganizationId, RunnerId};
use ciproxy_protocol::jobs::RefusalReason;
use unimock::{MockFn, Unimock, matching};

use crate::boundaries::{CacheMock, GuestProvenance, StoreMock, VmsMock};
use crate::cache_authority_tests::{original, starting};
use crate::controller::Agent;
use crate::fixtures::{controller, vm};
use crate::state::MachineState;

fn refused(organization: &str) -> ControlMessage {
    ControlMessage::JobPreparation {
        command_id: CommandId("refused".into()),
        runner_id: RunnerId("job".into()),
        job_id: JobId("job-1".into()),
        outcome: JobPreparationOutcome::Refused {
            organization_id: OrganizationId(organization.into()),
            reason: RefusalReason::Fork,
        },
    }
}

#[tokio::test]
async fn hosted_refusal_is_sent_to_the_guest_of_the_running_job() {
    let sent = Arc::new(Mutex::new(Vec::new()));
    let messages = sent.clone();
    let mock = Unimock::new((
        StoreMock::save
            .each_call(matching!(_))
            .answers(&|_, _| Ok(())),
        CacheMock::handoff
            .some_call(matching!(_, _, _))
            .returns(Ok(())),
        VmsMock::send
            .each_call(matching!(_, _))
            .answers_arc(Arc::new(move |_, _, message| {
                messages.lock().unwrap().push(message.clone());
                Ok(())
            })),
    ))
    .no_verify_in_drop();
    let agent = controller(
        MachineState {
            runners: vec![vm("job", false)],
            ..MachineState::default()
        },
        mock,
    );
    agent
        .guest(
            GuestProvenance::InitialConfiguration,
            "job",
            starting(original()),
        )
        .await
        .unwrap();
    sent.lock().unwrap().clear();
    let applied = Some(AgentMessage::CommandResult {
        command_id: CommandId("refused".into()),
        outcome: CommandOutcome::Applied,
    });
    assert_eq!(agent.control(refused("org-1")).await.unwrap(), applied);
    assert_eq!(
        *sent.lock().unwrap(),
        vec![AgentToGuest::PrepareJob {
            job_id: JobId("job-1".into()),
            decision: JobDecision::Refused {
                reason: RefusalReason::Fork,
            },
        }]
    );
    assert_ne!(agent.control(refused("org-2")).await.unwrap(), applied);
    assert_eq!(sent.lock().unwrap().len(), 1);
}
