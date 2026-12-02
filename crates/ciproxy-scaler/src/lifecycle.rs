//! Retire obsolete idle registrations while preserving every running job.

use std::time::Duration;

use crate::actions::StopReason;
use crate::size_policy::allows_boat_runner;
use crate::snapshot::{Runner, RunnerState, Snapshot, WaitingJob};
use crate::state::{Plan, idle, label_for, warm_candidate};

const BOAT_READY_DEADLINE: Duration = Duration::from_secs(600);

pub(crate) fn retire_obsolete(snapshot: &Snapshot, plan: &mut Plan) {
    for machine in &snapshot.machines {
        for runner in &machine.runners {
            let reason = obsolete(snapshot, runner, true).or_else(|| {
                (machine.draining && idle(runner)).then_some(StopReason::MachineDraining)
            });
            if let Some(reason) = reason {
                plan.stop(runner, reason);
            }
        }
    }
    for sandbox in snapshot.sandboxes.iter().filter(|sandbox| sandbox.marked) {
        let reason = match &sandbox.runner {
            Some(retained) => obsolete(snapshot, &retained.runner, false)
                .or_else(|| {
                    let label = label_for(snapshot, &retained.runner)?;
                    (idle(&retained.runner) && !allows_boat_runner(snapshot, label, retained))
                        .then_some(StopReason::SizeNoLongerAllowed)
                })
                .or_else(|| {
                    let deadline = retained.launched_at?.saturating_add(BOAT_READY_DEADLINE);
                    (idle(&retained.runner) && snapshot.now >= deadline)
                        .then_some(StopReason::ReadyDeadlinePassed)
                }),
            None => Some(StopReason::OrphanSandbox),
        };
        if let Some(reason) = reason {
            plan.delete(sandbox, reason);
        }
    }
}

fn obsolete(snapshot: &Snapshot, runner: &Runner, own_machine: bool) -> Option<StopReason> {
    if runner.state == RunnerState::Exited {
        return Some(StopReason::RunnerExited);
    }
    if !idle(runner) {
        return None;
    }
    if !snapshot.organizations.contains(&runner.organization_id) {
        return Some(StopReason::OrganizationRemoved);
    }
    let Some(label) = label_for(snapshot, runner) else {
        return Some(StopReason::LabelChanged);
    };
    if label.size != runner.requested_size {
        return Some(StopReason::LabelChanged);
    }
    let own_allowed = label.destinations.own_machines
        && runner
            .target
            .as_ref()
            .is_none_or(|target| snapshot.allows_own_machines(target));
    if (own_machine && !own_allowed) || (!own_machine && !label.allows_boat()) {
        return Some(StopReason::DestinationDisabled);
    }
    None
}

pub(crate) fn claim_existing(snapshot: &Snapshot, plan: &mut Plan, job: &WaitingJob) -> bool {
    for phase in [RunnerState::Ready, RunnerState::Starting] {
        for machine in &snapshot.machines {
            for runner in &machine.runners {
                if runner.state == phase
                    && (machine.connected || phase == RunnerState::Ready)
                    && claim(plan, runner, job)
                {
                    return true;
                }
            }
        }
        for sandbox in snapshot.sandboxes.iter().filter(|sandbox| sandbox.marked) {
            if let Some(retained) = &sandbox.runner
                && retained.runner.state == phase
                && claim(plan, &retained.runner, job)
            {
                return true;
            }
        }
    }
    false
}

fn claim(plan: &mut Plan, runner: &Runner, job: &WaitingJob) -> bool {
    idle(runner)
        && runner.target.as_ref() == Some(&job.target)
        && !plan.retiring.contains(&runner.id)
        && plan.claimed.insert(runner.id.clone())
}

pub(crate) fn retire_unneeded(snapshot: &Snapshot, plan: &mut Plan) {
    for machine in &snapshot.machines {
        for runner in &machine.runners {
            if idle(runner) && !warm_candidate(runner) && !plan.claimed.contains(&runner.id) {
                plan.stop(runner, StopReason::NoWaitingJob);
            }
        }
    }
    for sandbox in snapshot.sandboxes.iter().filter(|sandbox| sandbox.marked) {
        if let Some(retained) = &sandbox.runner
            && idle(&retained.runner)
            && !plan.claimed.contains(&retained.runner.id)
        {
            plan.delete(sandbox, StopReason::NoWaitingJob);
        }
    }
}
