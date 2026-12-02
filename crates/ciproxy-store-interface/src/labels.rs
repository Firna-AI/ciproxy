//! Label configuration queries.

use ciproxy_protocol::platform::Platform;
use uuid::Uuid;

use crate::error::{Error, Result};
use crate::vm_size::VmSize;

/// What to do when no allowed machine or Boat size fits a label.
#[derive(Clone, Copy, Debug, Eq, PartialEq, strum::EnumString, strum::IntoStaticStr)]
#[strum(serialize_all = "snake_case")]
pub enum WhenNothingFits {
    /// Keep the job queued.
    Wait,
    /// Use the largest Boat size that the account can start.
    LargestBoat,
}

/// A VM size selected by a workflow label.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Label {
    /// The internal label identifier.
    pub id: Uuid,
    /// The workflow label name.
    pub name: String,
    /// The platform of the label's job VMs. It does not change after insertion.
    pub platform: Platform,
    /// The requested VM resources.
    pub size: VmSize,
    /// Whether own machines may serve the label.
    pub allow_machines: bool,
    /// Whether Boat may serve the label.
    pub allow_boat: bool,
    /// The action when no current resource fits.
    pub when_nothing_fits: WhenNothingFits,
}

/// A label with valid size and platform settings.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CheckedLabel(Label);

impl CheckedLabel {
    /// Check that counts are positive and Boat settings are valid for the platform.
    pub fn new(label: Label) -> Result<Self> {
        let size = label.size;
        if size.vcpus < 1 || size.memory_gb < 1 || size.disk_gb < 1 {
            return Err(Error::InvalidValue);
        }
        if label.platform != Platform::LinuxX64
            && (label.allow_boat || label.when_nothing_fits != WhenNothingFits::Wait)
        {
            return Err(Error::InvalidValue);
        }
        Ok(Self(label))
    }

    /// Read the checked label.
    pub fn label(&self) -> &Label {
        &self.0
    }

    /// Take the checked label.
    pub fn into_label(self) -> Label {
        self.0
    }
}

/// Queries scoped to the workspace that owns each label.
pub trait LabelStore: Send + Sync {
    /// Insert a label. Label names and platforms do not change after insertion.
    fn create_label(&self, workspace_id: Uuid, label: &Label) -> Result<()>;
    /// Read all labels of one workspace.
    fn labels(&self, workspace_id: Uuid) -> Result<Vec<Label>>;
    /// Change the size, source switches, and fallback of a label.
    /// Keep its name and platform.
    fn update_label(&self, workspace_id: Uuid, label: &Label) -> Result<()>;
}

#[cfg(test)]
#[path = "_tests_/labels_tests.rs"]
mod labels_tests;
