//! Root-only durable identity and VM ownership. Registrations never enter state.

use std::collections::{BTreeMap, BTreeSet};

use ciproxy_protocol::cache::DockerBudget;
use ciproxy_protocol::guest::JobPreparation;
use ciproxy_protocol::identifiers::{MachineId, WorkspaceId};
use ciproxy_protocol::jobs::{JobFacts, RefusalReason};
use ciproxy_protocol::runners::{RunnerPool, RunnerReport};
use ciproxy_protocol::secret::Secret;
use serde::de::Error;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;

use crate::cache_authority::CacheAuthority;
use crate::endpoint::AgentEndpoint;

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
/// The workspace-bound machine credential saved on this machine.
pub struct Identity {
    pub(crate) workspace_id: WorkspaceId,
    pub(crate) machine_id: MachineId,
    pub(crate) credential: Secret,
    /// Absent only when a legacy identity has no usable saved endpoint.
    #[serde(default)]
    pub(crate) endpoint: Option<AgentEndpoint>,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
/// Durable admission state across service restarts.
pub enum Mode {
    /// The machine accepts new runners.
    #[default]
    Active,
    /// Jobs finish while idle runners stop.
    Draining,
    /// Credentials are revoked and the process exits after its jobs.
    Removed,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
/// Durable pre-action setup state. Started setup never runs again after recovery.
pub(crate) enum PreparationState {
    Waiting,
    Started,
    Completed(JobPreparation),
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
/// A locally generated jail identity and its protocol report.
pub struct VmRecord {
    pub(crate) preparation: PreparationState,
    /// Required original non-secret destination and permission authority.
    pub(crate) cache_authority: CacheAuthority,
    /// CP-confirmed assignment metadata, without runtime credentials.
    #[serde(default, deserialize_with = "saved_job_facts")]
    pub(crate) job_facts: Option<JobFacts>,
    pub(crate) local_id: String,
    pub(crate) network_index: u16,
    pub(crate) report: RunnerReport,
    /// Runner group from the start command. A public-pool job waits for the
    /// decision of the control plane and is never released to GitHub alone.
    #[serde(default)]
    pub(crate) pool: RunnerPool,
    /// A final refusal, replayed to each reconnected guest.
    #[serde(default)]
    pub(crate) refusal: Option<RefusalReason>,
}

impl VmRecord {
    /// A public-pool job without trusted facts or with a refusal never gets
    /// a GitHub-only decision, because that decision runs its steps.
    pub(crate) fn holds_github_release(&self) -> bool {
        self.refusal.is_some() || (self.pool == RunnerPool::Public && self.job_facts.is_none())
    }
}

fn saved_job_facts<'de, D>(deserializer: D) -> Result<Option<JobFacts>, D::Error>
where
    D: Deserializer<'de>,
{
    let Some(value) = Option::<Value>::deserialize(deserializer)? else {
        return Ok(None);
    };
    let obsolete = value
        .get("assignment")
        .and_then(Value::as_object)
        .is_some_and(|assignment| {
            assignment.get("job_id") == Some(&Value::Null) && !assignment.contains_key("job_ids")
        });
    if obsolete {
        tracing::warn!(
            "Discarded saved job facts with a legacy null ID. The VM keeps its saved state."
        );
        return Ok(None);
    }
    match serde_json::from_value(value) {
        Ok(facts) => Ok(Some(facts)),
        Err(error) => Err(D::Error::custom(error)),
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum RegistrationClaim {
    Delivery,
    Retirement,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
/// The root-only state committed before publishing lifecycle changes.
pub struct MachineState {
    /// In-flight owners share the state lock but never survive a process restart.
    #[serde(skip)]
    pub(crate) registration_claims: BTreeMap<String, RegistrationClaim>,
    /// Failed starts retry VM and disk cleanup before releasing their record.
    #[serde(default)]
    pub(crate) failed_starts: BTreeSet<String>,
    /// Completed VMs release slots while their network indices remain owned.
    #[serde(default)]
    pub(crate) pending_networks: BTreeSet<u16>,
    /// Latest hosted spare-disk policy, persisted before any Docker attachment.
    pub(crate) docker_budget: Option<DockerBudget>,
    pub(crate) identity: Option<Identity>,
    pub(crate) mode: Mode,
    pub(crate) runners: Vec<VmRecord>,
}
