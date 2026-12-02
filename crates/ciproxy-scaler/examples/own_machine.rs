//! A no-secret smoke test that starts one runner on free own capacity.

use std::time::Duration;

use ciproxy_agent::root_sizing::RootSizing;
use ciproxy_protocol::identifiers::{LabelName, MachineId, OrganizationId, WorkspaceId};
use ciproxy_protocol::platform::Platform;
use ciproxy_protocol::resources::{GIGABYTE, Slots, VmSize};
use ciproxy_protocol::runners::RunnerPool;
use ciproxy_scaler::actions::{Action, Destination, StartReason, StartRunner};
use ciproxy_scaler::boat::{BoatAccount, MonthlySpend};
use ciproxy_scaler::decision::decide;
use ciproxy_scaler::registration::RegistrationTarget;
use ciproxy_scaler::snapshot::{Destinations, Label, Machine, NothingFits, Snapshot, WaitingJob};

fn main() {
    let size = VmSize {
        vcpu: 2,
        memory_bytes: 8 * GIGABYTE,
        disk_bytes: 20 * GIGABYTE,
    };
    let target = RegistrationTarget {
        organization_id: OrganizationId("example-org".into()),
        label_id: "example-label".into(),
        scale_set_id: "example-binding".into(),
        github_id: 53,
        pool: RunnerPool::Private,
    };
    let snapshot = Snapshot {
        root_sizing: RootSizing::default(),
        workspace_id: WorkspaceId("example-workspace".into()),
        now: Duration::from_secs(100),
        control_plane_available: true,
        organizations: vec![OrganizationId("example-org".into())],
        public_on_machines: Vec::new(),
        labels: vec![Label {
            platform: Platform::LinuxX64,
            targets: vec![target.clone()],
            name: LabelName("ciproxy".into()),
            size,
            destinations: Destinations {
                own_machines: true,
                boat: true,
            },
            nothing_fits: NothingFits::Wait,
        }],
        queue: vec![WaitingJob {
            target: target.clone(),
            queued_at: Duration::from_secs(100),
        }],
        machines: vec![Machine {
            platform: Platform::LinuxX64,
            id: MachineId("example-machine".into()),
            selected_image: None,
            connected: true,
            draining: false,
            capacity: Slots(1),
            disk_budget_bytes: 82_500_000_000,
            docker_leased_bytes: Some(0),
            free_bytes: None,
            warm_count: 0,
            warm_allocation: Vec::new(),
            runners: Vec::new(),
        }],
        boat: BoatAccount {
            enabled: false,
            connected: false,
            spend: MonthlySpend {
                spent: 0,
                limit: 100,
            },
            sizes: Vec::new(),
            largest_size: None,
            refusals: Vec::new(),
        },
        sandboxes: Vec::new(),
        overflow_wait: Duration::from_secs(30),
    };
    let actions = decide(&snapshot);
    assert_eq!(
        actions,
        vec![Action::StartRunner(Box::new(StartRunner {
            platform: Platform::LinuxX64,
            target,
            organization_id: OrganizationId("example-org".into()),
            label: LabelName("ciproxy".into()),
            requested_size: size,
            size: VmSize {
                disk_bytes: 80_899_612_672,
                ..size
            },
            destination: Destination::Machine(MachineId("example-machine".into())),
            reason: StartReason::OwnMachineCapacity,
        }))]
    );
    println!("{actions:#?}");
}
