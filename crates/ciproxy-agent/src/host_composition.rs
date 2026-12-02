//! Linux host preparation dependencies constructed at the CLI composition root.

use std::sync::Arc;
use std::time::Duration;

use reqwest::Client;
use tokio::sync::Mutex;

use crate::area::{AreaFiles, PersistentArea};
use crate::area_mounts::LinuxAreaMounts;
use crate::error::{ErrorResultExt, Result};
use crate::host_packages::{DistributionPackages, Packages};
use crate::host_preparation::HostPreparation;
use crate::host_release::Release;
use crate::host_system::HostSystem;
use crate::host_tool_files::LinuxToolFiles;
use crate::host_tools::{HttpsHostDownload, Tools, VerifiedTools};
use crate::linux_architecture::LinuxArchitecture;
use crate::network_preparation::NetworkPackages;
use crate::preparation::Preparation;

pub(crate) struct HostServices {
    pub(crate) preparation: Arc<dyn Preparation>,
    pub(crate) tools: Arc<dyn Tools>,
    pub(crate) network_packages: Arc<dyn Packages>,
}

pub(crate) fn services(
    files: Arc<dyn AreaFiles>,
    system: Arc<dyn HostSystem>,
    requested_budget: Option<u64>,
) -> Result<HostServices> {
    let tools: Arc<dyn Tools> = Arc::new(VerifiedTools {
        files: Arc::new(LinuxToolFiles),
        release: Release::for_architecture(LinuxArchitecture::NATIVE),
        operation: Mutex::new(()),
        download: Arc::new(HttpsHostDownload {
            client: Client::builder()
                .https_only(true)
                .connect_timeout(Duration::from_secs(20))
                .timeout(Duration::from_secs(300))
                .build()
                .context("configure pinned host downloads")?,
        }),
    });
    let preparation: Arc<dyn Preparation> = Arc::new(HostPreparation {
        files: files.clone(),
        packages: Arc::new(DistributionPackages {
            system: system.clone(),
        }),
        tools: tools.clone(),
        area: Arc::new(PersistentArea {
            files,
            mounts: Arc::new(LinuxAreaMounts {
                system: system.clone(),
            }),
            requested_budget,
        }),
    });
    Ok(HostServices {
        preparation,
        tools,
        network_packages: Arc::new(NetworkPackages { system }),
    })
}
