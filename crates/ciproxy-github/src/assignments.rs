//! Expected runtime-token identities assembled from trusted hosted data.

use std::sync::Arc;

use async_trait::async_trait;
use ciproxy_protocol::agent::JobPreparationOutcome;
use ciproxy_protocol::identifiers::{GitRef, JobEvent, OrganizationId, RepositoryId};
use ciproxy_protocol::jobs::{JobAssignment, JobFacts, JobIdBinding, RefusalReason, Repository};
use ciproxy_store_interface::fork_rule::job_refusal;
use ciproxy_store_interface::github::GithubJob;
use ciproxy_store_interface::scale_sets::RunnerPool;

use crate::error::Result;
use crate::persistence::assignment::AssignmentStore;
use crate::persistence::session::ListenerTarget;
use crate::scale_sets::JitRegistration;

/// An explicit preparation outcome for every accepted assignment.
#[unimock::unimock(api = JobAssignmentsMock)]
#[async_trait]
pub trait JobAssignments: Send + Sync {
    /// Build trusted facts, a GitHub-only decision, or a refusal.
    ///
    /// A job of the public pool gets the fork rule of
    /// `ciproxy_store_interface::fork_rule`. It is refused when the rule
    /// does not trust it, or when its repository is missing from the
    /// snapshot. A job of the private pool never gets the fork rule.
    async fn facts(
        &self,
        target: ListenerTarget,
        job: &GithubJob,
        jit: &JitRegistration,
        job_ids: &JobIdBinding,
    ) -> Result<JobPreparationOutcome>;
}

/// Hosted assembly boundary consumed through dyn JobAssignments.
pub struct AssignmentService {
    /// Workspace-scoped repository metadata from the trusted API snapshot.
    pub store: Arc<dyn AssignmentStore>,
}

#[async_trait]
impl JobAssignments for AssignmentService {
    async fn facts(
        &self,
        target: ListenerTarget,
        job: &GithubJob,
        jit: &JitRegistration,
        job_ids: &JobIdBinding,
    ) -> Result<JobPreparationOutcome> {
        let snapshot = self.store.snapshot(target).await?;
        let organization_id = OrganizationId(snapshot.organization_id.to_string());
        let repository = snapshot
            .repositories
            .iter()
            .find(|repo| repo.id == job.facts.repository.id);
        if let Some(reason) = job_refusal(snapshot.pool, Some(&job.facts)) {
            return Ok(JobPreparationOutcome::Refused {
                organization_id,
                reason,
            });
        }
        let Some(repository) = repository else {
            if snapshot.pool == RunnerPool::Public {
                // An unknown repository is not trusted in the public pool.
                return Ok(JobPreparationOutcome::Refused {
                    organization_id,
                    reason: RefusalReason::Fork,
                });
            }
            return Ok(JobPreparationOutcome::GitHubOnly { organization_id });
        };
        Ok(JobPreparationOutcome::TrustedFacts {
            facts: Box::new(JobFacts {
                organization_id,
                repository: Repository {
                    id: RepositoryId(job.facts.repository.id.to_string()),
                    full_name: job.facts.repository.full_name.clone(),
                },
                assignment: JobAssignment {
                    run_id: job.run_id.to_string(),
                    job_ids: job_ids.clone(),
                    runner_id: jit.runner_id.to_string(),
                },
                event: JobEvent(job.facts.event.clone()),
                head_repository: job.facts.head_repository.as_ref().map(|head| Repository {
                    id: RepositoryId(head.id.to_string()),
                    full_name: head.full_name.clone(),
                }),
                default_ref: GitRef(format!("refs/heads/{}", repository.default_branch)),
                sticky_docker: snapshot.sticky_docker,
            }),
        })
    }
}
