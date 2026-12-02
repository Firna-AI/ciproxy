//! Shared GitHub App label creation.

use ciproxy_store_interface::labels::CheckedLabel;
use uuid::Uuid;

use crate::error::{CreateLabelError, Error};

use super::AppService;

impl AppService {
    /// Save a label after GitHub checks its name, then reconcile its scale sets.
    pub(super) async fn create_workspace_label(
        &self,
        workspace_id: Uuid,
        label: CheckedLabel,
    ) -> Result<(), CreateLabelError> {
        if let Err(error) = self
            .validate_label(workspace_id, label.label().clone())
            .await
        {
            return Err(match error {
                Error::ScaleSetRefused { name, message }
                    if name.for_workspace().to_lowercase() == label.label().name.to_lowercase() =>
                {
                    CreateLabelError::Refused { message }
                }
                error => CreateLabelError::Unchecked(error),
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
