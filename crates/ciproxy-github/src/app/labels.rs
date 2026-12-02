//! Shared GitHub App label creation.

use std::error;

use ciproxy_store_interface::labels::Label;
use uuid::Uuid;

use crate::error::{CreateLabelError, Error};

use super::AppService;

impl AppService {
    /// Save a label after GitHub checks its name, then reconcile its scale sets.
    pub(super) async fn create_workspace_label(
        &self,
        workspace_id: Uuid,
        label: Label,
    ) -> Result<(), CreateLabelError> {
        if let Err(error) = self.validate_label(workspace_id, label.clone()).await {
            return Err(match label_refusal_message(&error) {
                Some(message) => CreateLabelError::Refused { message },
                None => CreateLabelError::Unchecked(error),
            });
        }
        if let Err(error) = self.store.create_label(workspace_id, label).await {
            return Err(CreateLabelError::NotSaved(error));
        }
        if let Err(error) = self.reconcile_workspace_labels(workspace_id).await {
            return Err(CreateLabelError::Unreconciled(error));
        }
        Ok(())
    }
}

/// Return the validation message from a rejected scale-set creation request.
fn label_refusal_message(error: &Error) -> Option<String> {
    let mut source: Option<&(dyn error::Error + 'static)> = Some(error);
    while let Some(current) = source {
        if let Some(sdk) = current.downcast_ref::<scaleset::Error>()
            && let Some(response) = sdk.api_error()
            && response.method == reqwest::Method::POST
            && reqwest::Url::parse(&response.url)
                .ok()
                .is_some_and(|url| url.path().ends_with("/runnerscalesets"))
            && matches!(response.status.as_u16(), 400 | 422)
            && let Some(exception) = &response.exception
        {
            return Some(exception.message.clone());
        }
        source = current.source();
    }
    None
}
