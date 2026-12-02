//! Scale-set fixture for checking only the candidate name through the SDK.

use std::sync::Arc;

use async_trait::async_trait;
use ciproxy_github::error::Result;
use ciproxy_github::scale_sets::{JitRegistration, MessageQueue, ScaleSetApi, ScaleSetFactory};
use ciproxy_store_interface::organizations::Organization;

use super::resource_fixture::Resources;
use super::support::Factory;

/// Use saved fixture bindings while sending new bindings to the SDK.
pub(super) struct CandidateFactory {
    /// Scale sets with saved bindings.
    pub(super) existing: Arc<Resources>,
    /// SDK factory for scale sets without a saved binding.
    pub(super) sdk: Factory,
}

#[async_trait]
impl ScaleSetFactory for CandidateFactory {
    async fn for_organization(&self, organization: &Organization) -> Result<Arc<dyn ScaleSetApi>> {
        Ok(Arc::new(CandidateApi {
            existing: self.existing.clone(),
            sdk: self.sdk.for_organization(organization).await?,
        }))
    }
}

struct CandidateApi {
    existing: Arc<Resources>,
    sdk: Arc<dyn ScaleSetApi>,
}

#[async_trait]
impl ScaleSetApi for CandidateApi {
    async fn ensure(
        &self,
        label: &str,
        group: i64,
        saved: Option<i64>,
        requested_labels: &[&str],
    ) -> Result<i64> {
        let api: &dyn ScaleSetApi = if saved.is_some() {
            &*self.existing
        } else {
            &*self.sdk
        };
        api.ensure(label, group, saved, requested_labels).await
    }

    async fn open(&self, id: i64, owner: &str) -> Result<Box<dyn MessageQueue>> {
        self.sdk.open(id, owner).await
    }

    async fn register(&self, id: i64, name: &str) -> Result<JitRegistration> {
        self.sdk.register(id, name).await
    }

    async fn remove_runner(&self, id: i64) -> Result<()> {
        self.sdk.remove_runner(id).await
    }

    async fn find_runner(&self, name: &str) -> Result<Option<i64>> {
        self.sdk.find_runner(name).await
    }

    async fn remove_scale_set(&self, id: i64) -> Result<()> {
        self.sdk.remove_scale_set(id).await
    }

    async fn rename_scale_set(&self, id: i64, name: &str, requested_labels: &[&str]) -> Result<()> {
        self.sdk.rename_scale_set(id, name, requested_labels).await
    }
}
