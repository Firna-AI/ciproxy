//! Persist GitHub-only decisions and refusals before the Worker gets them.
//!
//! A job of the public pool waits before its first step until the control
//! plane decides. A lost connection or a stop never releases it to GitHub.

use ciproxy_protocol::guest::{AgentToGuest, JobDecision};
use ciproxy_protocol::jobs::RefusalReason;
use ciproxy_protocol::runners::RunnerState;

use crate::cache_authority::CacheAuthority;
use crate::controller::Controller;
use crate::error::{Error, Result};
use crate::state::{PreparationState, VmRecord};

impl Controller {
    pub(crate) async fn release_pending_jobs(&self) -> Result<()> {
        let pending = {
            let mut state = self.state.lock().await;
            let mut next = state.clone();
            let mut pending = Vec::new();
            for vm in &mut next.runners {
                if matches!(vm.report.state, RunnerState::Running { .. })
                    && vm.job_facts.is_none()
                    && vm.preparation == PreparationState::Waiting
                    && !vm.holds_github_release()
                {
                    vm.cache_authority = CacheAuthority::GitHubOnly;
                    pending.push(vm.clone());
                }
            }
            if *state != next {
                self.store.save(&next)?;
                *state = next;
            }
            pending
        };
        for vm in pending {
            self.release_github(&vm).await?;
        }
        Ok(())
    }

    pub(crate) async fn release_github(&self, vm: &VmRecord) -> Result<()> {
        let (updated, was_sealed) = {
            let mut state = self.state.lock().await;
            let mut next = state.clone();
            let record = next
                .runners
                .iter_mut()
                .find(|record| record.local_id == vm.local_id)
                .ok_or(Error::GuestMismatch)?;
            if record.holds_github_release() {
                (record.clone(), false)
            } else {
                let was_sealed = matches!(record.cache_authority, CacheAuthority::Sealed(_));
                record.cache_authority = CacheAuthority::GitHubOnly;
                let updated = record.clone();
                if *state != next {
                    self.store.save(&next)?;
                    *state = next;
                }
                (updated, was_sealed)
            }
        };
        if let Some(reason) = updated.refusal {
            return self.refuse_job(&updated, reason).await;
        }
        if updated.holds_github_release() {
            tracing::warn!(
                vm_id = %updated.local_id,
                "public-pool job waits before its first step for a hosted decision"
            );
            return Ok(());
        }
        if was_sealed
            && updated.job_facts.is_some()
            && let Err(error) = self.cache.fallback(&updated).await
        {
            tracing::warn!(%error, "GitHub-only cache cleanup will retry");
        }
        let RunnerState::Running { job_id } = &updated.report.state else {
            return Err(Error::GuestMismatch);
        };
        if let Err(error) = self
            .vms
            .send(
                &updated,
                &AgentToGuest::PrepareJob {
                    job_id: job_id.clone(),
                    decision: JobDecision::GitHubOnly,
                },
            )
            .await
        {
            tracing::warn!(%error, "host decision will replay after guest reconnect");
        }
        Ok(())
    }

    /// Save a refusal, then send it. The guest keeps it over every later
    /// decision, and the agent replays it to a reconnected guest.
    pub(crate) async fn refuse_job(&self, vm: &VmRecord, reason: RefusalReason) -> Result<()> {
        let (updated, was_sealed) = {
            let mut state = self.state.lock().await;
            let mut next = state.clone();
            let record = next
                .runners
                .iter_mut()
                .find(|record| record.local_id == vm.local_id)
                .ok_or(Error::GuestMismatch)?;
            let was_sealed = matches!(record.cache_authority, CacheAuthority::Sealed(_));
            record.refusal.get_or_insert(reason);
            record.cache_authority = CacheAuthority::GitHubOnly;
            let updated = record.clone();
            if *state != next {
                self.store.save(&next)?;
                *state = next;
            }
            (updated, was_sealed)
        };
        if was_sealed
            && updated.job_facts.is_some()
            && let Err(error) = self.cache.fallback(&updated).await
        {
            tracing::warn!(%error, "refused-job cache cleanup will retry");
        }
        let (RunnerState::Running { job_id }, Some(reason)) =
            (&updated.report.state, updated.refusal)
        else {
            return Err(Error::GuestMismatch);
        };
        let decision = AgentToGuest::PrepareJob {
            job_id: job_id.clone(),
            decision: JobDecision::Refused { reason },
        };
        if let Err(error) = self.vms.send(&updated, &decision).await {
            tracing::warn!(%error, "refusal will replay after guest reconnect");
        }
        Ok(())
    }
}
