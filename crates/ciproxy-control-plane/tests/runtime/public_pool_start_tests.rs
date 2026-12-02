//! The start command of an own runner names the pool of its scale set.

use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Arc, Mutex};

use ciproxy_github::registrations::{RegisteredRunner, RunnerRegistrationsMock};
use ciproxy_protocol::agent::ControlMessage;
use ciproxy_protocol::reports::DrainState;
use ciproxy_protocol::resources::Slots;
use ciproxy_protocol::runners::RunnerPool;
use ciproxy_store_interface::github::DemandPhase;
use ciproxy_store_interface::organizations::{
    PublicPlacement, PublicRepositories, RepositoryAccess,
};
use ciproxy_store_interface::runners::RunnerState;
use ciproxy_store_interface::scale_sets::{self, ScaleSet};
use unimock::{MockFn, Unimock, matching};
use uuid::Uuid;

use super::recovery_support::{gateway, job, runtime};
use super::settled::Settled;
use super::support::{Fixture, at};

async fn started_pools(public: bool) -> Vec<RunnerPool> {
    let mut fixture = Fixture::new();
    let (workspace, organization) = (fixture.workspace, fixture.organization);
    fixture
        .store
        .update_runner(
            workspace,
            organization,
            fixture.intent.runner.id,
            RunnerState::Stopped,
            Some(47),
        )
        .unwrap();
    fixture
        .store
        .set_machine_draining(workspace, fixture.machine, false)
        .unwrap();
    fixture.contact.report.runners.clear();
    fixture.contact.report.capacity = Slots(1);
    fixture.contact.report.drain = DrainState::Active;
    fixture
        .store
        .record_contact(workspace, fixture.machine, &fixture.contact)
        .unwrap();
    let mut demand = job(&fixture);
    if public {
        let public = PublicRepositories {
            allowed: true,
            placement: PublicPlacement::Machines,
        };
        fixture
            .store
            .save_repository_access(
                workspace,
                organization,
                &RepositoryAccess::AllPrivate,
                public,
            )
            .unwrap();
        let set = ScaleSet {
            id: Uuid::new_v4(),
            organization_id: organization,
            label_id: demand.label_id,
            github_id: 54,
            runner_group_id: 55,
            pool: scale_sets::RunnerPool::Public,
        };
        fixture.store.create_scale_set(workspace, &set).unwrap();
        demand.scale_set_id = set.id;
    }
    demand.phase = DemandPhase::Assigned;
    demand.started_at = None;
    demand.runner_github_id = None;
    fixture
        .store
        .save_github_job(workspace, &demand, at())
        .unwrap();
    let ids = AtomicI64::new(100);
    let registrations = Arc::new(Unimock::new(
        RunnerRegistrationsMock::create
            .each_call(matching!(_, _))
            .answers_arc(Arc::new(move |_, request, _| {
                Ok(RegisteredRunner {
                    target: request.target,
                    runner_id: ids.fetch_add(1, Ordering::SeqCst),
                    configuration: "jit-fixture".into(),
                })
            })),
    ));
    let messages = Arc::new(Mutex::new(Vec::new()));
    let runtime = runtime(&fixture, registrations, gateway(messages.clone()));
    runtime.settled_tick().await.unwrap();
    let sent = messages.lock().unwrap().clone();
    sent.into_iter()
        .filter_map(|message| match message {
            ControlMessage::StartRunner { runner, .. } => Some(runner.pool),
            _ => None,
        })
        .collect()
}

#[tokio::test]
async fn own_start_for_a_public_scale_set_names_the_public_pool() {
    assert_eq!(started_pools(true).await, vec![RunnerPool::Public]);
}

#[tokio::test]
async fn own_start_for_a_private_scale_set_names_the_private_pool() {
    assert_eq!(started_pools(false).await, vec![RunnerPool::Private]);
}
