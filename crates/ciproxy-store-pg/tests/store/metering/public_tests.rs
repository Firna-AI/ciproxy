//! The fork rule in the job views and metering, and public jobs out of savings.

use std::sync::Arc;

use chrono::Duration;
use ciproxy_metering::service::{Metering, StoredMetering};
use ciproxy_metering::usage::PaymentNotice;
use ciproxy_protocol::jobs::RefusalReason;
use ciproxy_store_interface::github::{DemandPhase, GithubJob, RepositoryIdentity, RunFacts};
use ciproxy_store_interface::labels::Label;
use ciproxy_store_interface::metering::history::{BoatCost, Period};
use ciproxy_store_interface::runners::RunnerPlace;
use ciproxy_store_interface::scale_sets::{RunnerPool, ScaleSet};
use uuid::Uuid;

use super::super::support::{Database, at, runner};
use super::support::{free, usd};

fn identity(id: i64) -> RepositoryIdentity {
    RepositoryIdentity {
        id,
        full_name: format!("customer/{id}"),
    }
}

/// Save one completed Boat job of five minutes, its runner, and its Boat cost.
fn boat_job(
    database: &Database,
    workspace_id: Uuid,
    (label, set): (&Label, &ScaleSet),
    runner_github_id: i64,
    head: Option<i64>,
) -> Uuid {
    let mut vm = runner(
        label,
        set,
        RunnerPlace::Boat {
            key_id: None,
            sandbox_id: Uuid::new_v4().to_string(),
            size_name: "actual".to_owned(),
        },
    );
    vm.github_id = Some(runner_github_id);
    database.store.create_runner(workspace_id, &vm).unwrap();
    database
        .store
        .save_boat_cost(
            workspace_id,
            &BoatCost {
                runner_id: vm.id,
                starts_at: at(),
                ends_at: Some(at() + Duration::minutes(10)),
                start_usd: usd("0.1"),
                minute_usd: usd("0.02"),
            },
        )
        .unwrap();
    let job = GithubJob {
        id: Uuid::new_v4(),
        organization_id: set.organization_id,
        scale_set_id: set.id,
        label_id: label.id,
        actions_job_id: None,
        request_id: 0,
        run_id: runner_github_id,
        repository: "customer/23".to_owned(),
        name: "test".to_owned(),
        workflow_ref: "customer/23/.github/workflows/ci.yml@refs/heads/main".to_owned(),
        phase: DemandPhase::Completed,
        result: Some("succeeded".to_owned()),
        assigned_at: Some(at()),
        started_at: Some(at()),
        completed_at: Some(at() + Duration::minutes(5)),
        runner_github_id: Some(runner_github_id),
        facts: RunFacts {
            id: runner_github_id,
            repository: identity(23),
            event: "pull_request".to_owned(),
            head_branch: Some("feature".to_owned()),
            head_sha: "0123456789abcdef".to_owned(),
            head_repository: head.map(identity),
        },
    };
    database
        .store
        .save_github_job(workspace_id, &job, at() + Duration::minutes(5))
        .unwrap();
    job.id
}

#[test]
fn the_fork_rule_refuses_in_the_views_and_public_jobs_stay_out_of_savings() {
    let database = Database::new();
    let workspace = database.legacy_workspace();
    let organization = database.organization(&workspace);
    let (label, private) = database.label_and_scale_set(&organization);
    let public = ScaleSet {
        id: Uuid::new_v4(),
        github_id: private.github_id ^ 1,
        runner_group_id: 42,
        pool: RunnerPool::Public,
        ..private.clone()
    };
    database
        .store
        .create_scale_set(workspace.id, &public)
        .unwrap();
    let id = workspace.id;
    let private_fork = boat_job(&database, id, (&label, &private), 84, Some(99));
    let trusted = boat_job(&database, id, (&label, &public), 85, Some(23));
    let fork = boat_job(&database, id, (&label, &public), 86, Some(99));
    let missing = boat_job(&database, id, (&label, &public), 87, None);

    let views = database
        .store
        .dashboard_jobs(id, at() - Duration::days(1))
        .unwrap();
    let view = |job: Uuid| {
        views
            .iter()
            .find(|view| view.reported_ids.contains(&job))
            .unwrap()
    };
    assert_eq!(views.len(), 4);
    for job in [private_fork, trusted] {
        assert_eq!(view(job).refusal, None);
        assert!(view(job).counts_as_start());
    }
    for job in [fork, missing] {
        assert_eq!(view(job).refusal, Some(RefusalReason::Fork));
        assert!(view(job).runner_taken);
        assert!(!view(job).counts_as_start());
    }

    let facts = database.store.workspace_usage(id).unwrap();
    let flags = |job: Uuid| {
        let attempt = view(job).id;
        let usage = facts.jobs.iter().find(|usage| usage.id == attempt).unwrap();
        (usage.public, usage.refused)
    };
    assert_eq!(flags(private_fork), (false, false));
    assert_eq!(flags(trusted), (true, false));
    assert_eq!(flags(fork), (true, true));
    assert_eq!(flags(missing), (true, true));

    let service: Arc<dyn Metering> = Arc::new(StoredMetering::new(database.store.clone()));
    let period = Period {
        starts_at: at() - Duration::days(1),
        ends_at: at() + Duration::days(29),
    };
    let later = at() + Duration::hours(1);
    let live = service
        .usage(id, period, free(), later, PaymentNotice::None)
        .unwrap();
    assert_eq!(live.starts, 2);
    service.refresh(id, later).unwrap();
    let recorded = database.store.workspace_usage(id).unwrap();
    assert_eq!(
        recorded
            .starts
            .iter()
            .map(|total| total.starts)
            .sum::<i64>(),
        2
    );
    let counted = service
        .usage(id, period, free(), later, PaymentNotice::None)
        .unwrap();
    assert_eq!(counted.starts, 2);

    let snapshot = database
        .store
        .savings_snapshot(
            id,
            at().date_naive(),
            (at() + Duration::days(1)).date_naive(),
        )
        .unwrap();
    let day = &snapshot.days[0];
    assert_eq!(day.sizes.len(), 1);
    assert_eq!(
        (
            day.sizes[0].boat.starts,
            day.sizes[0].boat.minutes,
            day.sizes[0].public_starts,
            day.boat_usd
        ),
        (1, usd("5"), 1, usd("0.3"))
    );
}
