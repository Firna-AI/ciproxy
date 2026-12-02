//! Private Boat launch files, the public-pool job-start check, and
//! sandbox-scoped runner-exit callbacks.

use std::future::pending;
use std::os::unix::fs::{MetadataExt, OpenOptionsExt, PermissionsExt};
use std::path::Path;
use std::time::Duration;
use std::{fs, io::ErrorKind, io::Read};

use async_trait::async_trait;
use ciproxy_protocol::boat::{BoatJobDecision, BoatJobStart};
use ciproxy_protocol::guest::{AgentToGuest, GuestToAgent};
use ciproxy_protocol::identifiers::JobId;
use ciproxy_protocol::secret::Secret;
use reqwest::{Client, redirect::Policy};
use rustix::process::geteuid;
use serde::Deserialize;
use tracing::{info, warn};

use crate::boundary::{Channel, CommandFuture};
use crate::error::{Error, ErrorResultExt, Result};

/// The wait before the guest asks again after `pending` or a failed call.
const JOB_START_RETRY: Duration = Duration::from_secs(2);

#[derive(Deserialize)]
struct Registration {
    configure: AgentToGuest,
    exit_report_url: Secret,
    exit_report_token: Secret,
    /// Present only for a sandbox of the public runner group.
    #[serde(default)]
    job_start_url: Option<Secret>,
}

/// The HTTPS calls of a Boat guest to the control plane.
#[cfg_attr(test, unimock::unimock(api = ControlPlaneMock))]
#[async_trait]
pub(crate) trait ControlPlane: Send + Sync {
    /// Report the runner exit, so that the control plane deletes the sandbox.
    async fn report_exit(&self, message: GuestToAgent) -> Result<()>;
    /// Ask for the decision on the job of the runner.
    async fn job_start(&self, start: BoatJobStart) -> Result<BoatJobDecision>;
}

struct HttpsControlPlane {
    client: Client,
    exit_report_url: Secret,
    job_start_url: Option<Secret>,
    token: Secret,
}

#[async_trait]
impl ControlPlane for HttpsControlPlane {
    async fn report_exit(&self, message: GuestToAgent) -> Result<()> {
        let response = self
            .client
            .post(self.exit_report_url.expose_secret())
            .bearer_auth(self.token.expose_secret())
            .json(&message)
            .send()
            .await
            .context("send scoped exit report")?;
        response.error_for_status().context("accept exit report")?;
        Ok(())
    }

    async fn job_start(&self, start: BoatJobStart) -> Result<BoatJobDecision> {
        let url = self
            .job_start_url
            .as_ref()
            .ok_or_else(|| Error::internal_message("no job-start URL"))?;
        self.client
            .post(url.expose_secret())
            .bearer_auth(self.token.expose_secret())
            .json(&start)
            .send()
            .await
            .context("send job-start check")?
            .error_for_status()
            .context("accept job-start check")?
            .json()
            .await
            .context("decode job-start decision")
    }
}

pub(crate) struct BoatChannel {
    configure: Option<AgentToGuest>,
    control: Box<dyn ControlPlane>,
    job_hook: bool,
    retry: Duration,
    waiting: Option<BoatJobStart>,
    decided: Option<JobId>,
}

impl BoatChannel {
    pub(crate) fn new(
        configure: AgentToGuest,
        control: Box<dyn ControlPlane>,
        job_hook: bool,
        retry: Duration,
    ) -> Self {
        Self {
            configure: Some(configure),
            control,
            job_hook,
            retry,
            waiting: None,
            decided: None,
        }
    }

    pub(crate) fn from_file(path: &Path) -> Result<Self> {
        let opened = fs::OpenOptions::new()
            .read(true)
            .custom_flags(libc::O_NOFOLLOW)
            .open(path);
        let mut file = match opened {
            Err(error) if error.kind() == ErrorKind::NotFound => {
                return Err(Error::MissingRegistrationFile);
            }
            other => other.context("open private registration")?,
        };
        let metadata = file.metadata().context("read registration permissions")?;
        if metadata.permissions().mode() & 0o077 != 0 || metadata.uid() != geteuid().as_raw() {
            return Err(Error::InsecureRegistrationFile);
        }
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes).context("read registration")?;
        fs::remove_file(path).context("remove consumed registration")?;
        let registration: Registration =
            serde_json::from_slice(&bytes).context("decode private registration")?;
        let client = Client::builder()
            .https_only(true)
            .redirect(Policy::none())
            .timeout(Duration::from_secs(30))
            .build()
            .context("build exit-report client")?;
        let job_hook = registration.job_start_url.is_some();
        Ok(Self::new(
            registration.configure,
            Box::new(HttpsControlPlane {
                client,
                exit_report_url: registration.exit_report_url,
                job_start_url: registration.job_start_url,
                token: registration.exit_report_token,
            }),
            job_hook,
            JOB_START_RETRY,
        ))
    }

    /// The sandbox is in the public pool, so its runner uses the source hook.
    pub(crate) fn job_hook(&self) -> bool {
        self.job_hook
    }

    /// Ask until the control plane decides. Cancellation keeps the question.
    async fn decision(&mut self, start: BoatJobStart) -> AgentToGuest {
        loop {
            match self.control.job_start(start.clone()).await {
                Ok(answer) => {
                    if let Some(decision) = answer.job_decision() {
                        self.waiting = None;
                        self.decided = Some(start.job_id.clone());
                        return AgentToGuest::PrepareJob {
                            job_id: start.job_id,
                            decision,
                        };
                    }
                }
                Err(error) => warn!(%error, "job-start check failed; the job keeps waiting"),
            }
            tokio::time::sleep(self.retry).await;
        }
    }
}

#[async_trait]
impl Channel for BoatChannel {
    fn receive(&mut self) -> CommandFuture<'_> {
        Box::pin(async move {
            if let Some(configure) = self.configure.take() {
                return Ok(Some(configure));
            }
            match self.waiting.clone() {
                Some(start) => Ok(Some(self.decision(start).await)),
                None => pending().await,
            }
        })
    }

    async fn send(&mut self, message: GuestToAgent) -> Result<()> {
        match message {
            GuestToAgent::RunnerExited { .. } => {
                self.control.report_exit(message).await?;
                info!("runner exit report accepted");
            }
            // The runtime values stay in the sandbox. Only the identities go.
            GuestToAgent::JobStarting {
                runner_id, job_id, ..
            } if self.job_hook && self.decided.as_ref() != Some(&job_id) => {
                self.waiting = Some(BoatJobStart { runner_id, job_id });
            }
            _ => {}
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "_tests_/boat_tests.rs"]
mod boat_tests;
