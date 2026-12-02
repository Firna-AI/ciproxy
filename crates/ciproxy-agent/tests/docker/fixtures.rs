//! Unique temporary layouts and typed inputs for Docker filesystem regressions.

use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use ciproxy_protocol::identifiers::{
    GitRef, ImageId, JobEvent, JobId, LabelName, OrganizationId, RepositoryId, RunnerId,
};
use ciproxy_protocol::images::ImageMetadata;
use ciproxy_protocol::jobs::{JobAssignment, JobFacts, JobIdBinding, JobScope, Repository};
use ciproxy_protocol::platform::{Platform, Virtualization};
use ciproxy_protocol::reports::{DiskReport, HardwareReport};
use ciproxy_protocol::resources::VmSize;
use ciproxy_protocol::runners::{RunnerReport, RunnerState};
use unimock::{MockFn, Unimock, matching};

use crate::boundaries::DockerDisks;
use crate::boundaries::{Cache, CacheMock, HostMock};
use crate::cache_authority::CacheAuthority;
use crate::docker::LinuxDockers;
use crate::docker_files;
use crate::error::Error;
use crate::layout::Layout;
use crate::state::{MachineState, PreparationState, VmRecord};
use crate::workload_space::{MachineWorkloadSpace, WorkloadSpace};

pub(super) struct TemporaryLayout {
    pub(super) layout: Layout,
}

impl TemporaryLayout {
    pub(super) fn new() -> Self {
        let data = std::env::temp_dir().join(format!("ciproxy-docker-{}", uuid::Uuid::new_v4()));
        fs::create_dir(&data).unwrap();
        Self {
            layout: Layout {
                data,
                firecracker: PathBuf::from("/usr/bin/firecracker"),
                jailer: PathBuf::from("/usr/bin/jailer"),
            },
        }
    }

    pub(super) fn adapter(&self, mock: Unimock) -> LinuxDockers {
        let mock = Arc::new(mock);
        LinuxDockers {
            layout: self.layout.clone(),
            commands: mock.clone(),
            allocation: Arc::new(tokio::sync::Mutex::new(())),
            space: self.space(mock, 65_536),
            image_budget: 0,
        }
    }

    pub(super) fn space(&self, cache: Arc<dyn Cache>, free_pool: u64) -> Arc<dyn WorkloadSpace> {
        Arc::new(MachineWorkloadSpace {
            state: Arc::new(tokio::sync::Mutex::new(MachineState::default())),
            host: Arc::new(
                Unimock::new(
                    HostMock::hardware
                        .some_call(matching!())
                        .answers_arc(Arc::new(move |_| {
                            Ok(HardwareReport {
                                platform: Platform::LinuxX64,
                                processor: "Fixture CPU".to_owned(),
                                threads: 4,
                                memory_bytes: 16_000_000_000,
                                virtualization: Virtualization::Available,
                                disks: vec![DiskReport {
                                    name: "data".to_owned(),
                                    capacity_bytes: (free_pool * 4).div_ceil(3),
                                    free_bytes: free_pool,
                                }],
                            })
                        }))
                        .at_least_times(0),
                )
                .no_verify_in_drop(),
            ),
            cache,
        })
    }

    pub(super) fn lease_path(&self, vm: &VmRecord) -> PathBuf {
        self.layout.data.join("docker-leases").join(&vm.local_id)
    }

    pub(super) fn base(&self, repository: &str) -> PathBuf {
        self.layout
            .data
            .join("docker")
            .join(repository)
            .join("base.ext4")
    }

    pub(super) async fn repository(&self) -> String {
        let repository = Arc::new(Mutex::new(None));
        let captured = repository.clone();
        let layout = self.layout.clone();
        let adapter = self.adapter(Unimock::new(
            CacheMock::budget
                .some_call(matching!(_))
                .answers_arc(Arc::new(move |_, _| {
                    let leases = docker_files::leases(&layout).unwrap();
                    *captured.lock().unwrap() = Some(leases[0].1.repository.clone());
                    Err(Error::CacheUnavailable)
                })),
        ));
        let vm = vm("repository-key");
        assert!(
            adapter
                .prepare(&vm, &facts(), &scope(), 4096, 65536)
                .await
                .is_err()
        );
        repository.lock().unwrap().take().unwrap()
    }
}

impl Drop for TemporaryLayout {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.layout.data).unwrap();
    }
}

pub(super) fn vm(name: &str) -> VmRecord {
    let size = VmSize {
        vcpu: 1,
        memory_bytes: 4096,
        disk_bytes: 4096,
    };
    VmRecord {
        preparation: PreparationState::Started,
        cache_authority: CacheAuthority::Waiting,
        job_facts: None,
        local_id: format!("local-{name}"),
        network_index: 1,
        report: RunnerReport {
            runner_id: RunnerId(name.to_owned()),
            organization_id: OrganizationId("org-1".to_owned()),
            label: LabelName("ciproxy".to_owned()),
            requested_size: size,
            size,
            slot_indices: vec![0],
            image_id: ImageId("image-1".to_owned()),
            state: RunnerState::Warm,
            configuration_lost: false,
        },
        pool: Default::default(),
        refusal: None,
    }
}

pub(super) fn facts() -> JobFacts {
    JobFacts {
        organization_id: OrganizationId("org-1".to_owned()),
        repository: Repository {
            id: RepositoryId("repo-1".to_owned()),
            full_name: "first/project".to_owned(),
        },
        assignment: JobAssignment {
            run_id: "run-1".to_owned(),
            job_ids: JobIdBinding {
                worker_job_id: JobId("job-1".into()),
                scale_set_job_id: JobId("scale-job-1".into()),
            },
            runner_id: "github-runner-1".to_owned(),
        },
        event: JobEvent("push".to_owned()),
        head_repository: None,
        default_ref: GitRef("refs/heads/main".to_owned()),
        sticky_docker: true,
    }
}

pub(super) fn scope() -> JobScope {
    JobScope::Checked {
        git_ref: facts().default_ref,
        read_refs: Vec::new(),
    }
}

pub(super) fn active_lease(repository: String, writer: bool) -> docker_files::Lease {
    docker_files::Lease {
        repository,
        writer,
        bytes: 8192,
        phase: docker_files::AttachmentPhase::Offered,
    }
}

pub(super) fn metadata(id: &str, root_disk_bytes: u64) -> ImageMetadata {
    ImageMetadata {
        image_id: ImageId(id.to_owned()),
        root_disk_bytes,
        free_job_bytes: None,
    }
}
