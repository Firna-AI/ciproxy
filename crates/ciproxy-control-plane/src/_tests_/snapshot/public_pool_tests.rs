//! Runner pools and the public placement reach the scaler input.

use ciproxy_agent::root_sizing::RootSizing;
use ciproxy_protocol::identifiers::OrganizationId;
use ciproxy_protocol::runners::RunnerPool;
use ciproxy_scaler::actions::{Action, Destination, StartReason};
use ciproxy_scaler::decision::decide;
use ciproxy_store_interface::github::DemandPhase;
use ciproxy_store_interface::organizations::{PublicPlacement, PublicRepositories};
use ciproxy_store_interface::own_runners::RoutingSnapshot;
use ciproxy_store_interface::scale_sets::{self, ScaleSet};
use uuid::Uuid;

use crate::snapshot::build;

use super::fixtures::{at, binding, input, job, organization};

fn public_binding(org: u128) -> ScaleSet {
    ScaleSet {
        id: Uuid::from_u128(org + 200),
        github_id: org as i64 + 1000,
        runner_group_id: 46,
        pool: scale_sets::RunnerPool::Public,
        ..binding(org)
    }
}

/// Organization 2 with a public binding and one public job that waits.
fn public_input(placement: PublicPlacement) -> RoutingSnapshot {
    let mut input = input();
    input.scale_sets = vec![binding(2), public_binding(2)];
    input.organizations[0].public_repositories = PublicRepositories {
        allowed: true,
        placement,
    };
    input.machines[0].machine.warm_runners = 0;
    let mut waiting = job(10, 2, 0);
    waiting.scale_set_id = public_binding(2).id;
    waiting.phase = DemandPhase::Assigned;
    input.jobs = vec![waiting];
    input
}

fn runnable(input: &RoutingSnapshot) -> Vec<Uuid> {
    input.organizations.iter().map(|o| o.id).collect()
}

#[test]
fn pools_and_placement_reach_the_scaler_input() {
    let input = public_input(PublicPlacement::Machines);
    let snapshot = build(&input, &runnable(&input), at(), RootSizing::default());
    let pools: Vec<_> = snapshot.labels[0]
        .targets
        .iter()
        .map(|target| (target.scale_set_id.clone(), target.pool))
        .collect();
    assert_eq!(
        pools,
        vec![
            (binding(2).id.to_string(), RunnerPool::Private),
            (public_binding(2).id.to_string(), RunnerPool::Public),
        ]
    );
    assert_eq!(snapshot.queue.len(), 1);
    assert_eq!(snapshot.queue[0].target.pool, RunnerPool::Public);
    assert_eq!(
        snapshot.public_on_machines,
        vec![OrganizationId(Uuid::from_u128(2).to_string())]
    );

    for (allowed, placement) in [
        (true, PublicPlacement::Boat),
        (false, PublicPlacement::Machines),
    ] {
        let mut boat_only = public_input(placement);
        boat_only.organizations[0].public_repositories.allowed = allowed;
        let snapshot = build(
            &boat_only,
            &runnable(&boat_only),
            at(),
            RootSizing::default(),
        );
        assert_eq!(
            snapshot.public_on_machines,
            vec![],
            "{allowed} {placement:?}"
        );
    }
}

#[test]
fn boat_only_starts_no_own_runner_and_machines_starts_one() {
    // The fixture label allows own machines only, so "Boat only" starts none.
    let input = public_input(PublicPlacement::Boat);
    let snapshot = build(&input, &runnable(&input), at(), RootSizing::default());
    assert_eq!(decide(&snapshot), vec![]);

    let input = public_input(PublicPlacement::Machines);
    let snapshot = build(&input, &runnable(&input), at(), RootSizing::default());
    let actions = decide(&snapshot);
    let [Action::StartRunner(start)] = actions.as_slice() else {
        panic!("one own start: {actions:?}");
    };
    assert_eq!(start.target.pool, RunnerPool::Public);
    assert_eq!(start.reason, StartReason::OwnMachineCapacity);
    assert!(matches!(start.destination, Destination::Machine(_)));
}

#[test]
fn warm_history_counts_only_private_pool_jobs() {
    let mut input = input();
    input.organizations.push(organization(6));
    input.scale_sets = vec![binding(2), binding(6), public_binding(6)];
    let mut public_jobs: Vec<_> = (20..23)
        .map(|id| {
            let mut public = job(id, 6, 1);
            public.scale_set_id = public_binding(6).id;
            public
        })
        .collect();
    input.jobs = vec![job(10, 2, 1)];
    input.jobs.append(&mut public_jobs);
    let snapshot = build(&input, &runnable(&input), at(), RootSizing::default());
    assert_eq!(
        snapshot.machines[0].warm_allocation,
        vec![OrganizationId(Uuid::from_u128(2).to_string()); 2]
    );
}
