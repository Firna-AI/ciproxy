# Host preparation

`ciproxy-agent install --token TOKEN` prepares the host before registration.
It also repairs setup before it returns for an existing machine.
It keeps that machine's registration, drain state, and active jobs.
It does not require another install token for an existing registration.

## Distribution and kernel support

Install first checks each host tool that the agent needs. It installs only
the packages of missing tools, so it never replaces a present variant, such
as `iptables-legacy` or `coreutils-single`. A host with every tool present
needs no package manager and no known distribution.

To install missing tools, it selects a package manager by the `ID` of
`/etc/os-release`, then by each `ID_LIKE` entry:

| IDs                                                | Package manager |
| -------------------------------------------------- | --------------- |
| `debian`, `ubuntu`                                 | `apt-get`       |
| `fedora`, `rhel`, `centos`, `rocky`, `almalinux`   | `dnf`           |
| `opensuse-*`, `opensuse`, `suse`, `sles`           | `zypper`        |
| `arch`                                             | `pacman`        |

Real hosts tested on 23 November 2026: CentOS Stream 9 and 10, openSUSE
Leap 16.1, and Arch Linux, each with nested KVM on Google Compute Engine.
Containers also checked the tool installation on Debian 12, Ubuntu 24.04,
Fedora 43, and openSUSE Tumbleweed.
The adapter does not assert a distribution version. Another distribution
works when it has the tools, or when its `ID_LIKE` names a listed ID.
Missing tools on another distribution get a repair that lists the tools.
64-bit Raspberry Pi OS uses the Debian package path.

The checked commands are `ip`, `nft`, `iptables`, `sysctl`, `modprobe`,
`mkfs.xfs`, `xfs_info`, `xfs_growfs`, `resize2fs`, `e2fsck`, `losetup`,
`blkid`, and `findmnt`. Install also checks for a CA bundle.
The packages are `iproute2` or `iproute`, `nftables`, `iptables`, `procps`
or `procps-ng`, `kmod`, `xfsprogs`, `e2fsprogs`, `util-linux`, and
`ca-certificates`. Debian and Ubuntu take `losetup` from `mount`. openSUSE
takes `findmnt` from `util-linux-systemd`. Coreutils is part of each base
system, so install does not check it.

APT refreshes package indexes and installs with `--no-upgrade`. DNF
installs with `-y`. Zypper installs without recommended packages.
Pacman installs with `--needed` and does not refresh its databases,
because Arch does not support a refresh without a full upgrade.
A pacman failure tells the user to run `pacman -Syu`, reboot if the
kernel changed, and rerun install.
Package-manager failures name the component and a repair action.
XFS and loop module failures also give their `modprobe` repair. When the
running kernel has no `/lib/modules` directory, the repair says to reboot
into the installed kernel. A kernel upgrade without a reboot causes this.

Run the agent as root on x64 or arm64 Linux with systemd and cgroup v2.
Its kernel must support XFS with reflinks and loop devices.
VMs also need KVM, network namespaces, nftables, and vsock.
Missing KVM permits registration and reports zero slots.
Enable virtualization in firmware or in the outer VM to run job VMs.
Install does not change firmware or nested-virtualization settings.

## Firecracker and jailer pins

Both executables come from the official
[Firecracker v1.17.0 release](https://github.com/firecracker-microvm/firecracker/releases/tag/v1.17.0).
The agent selects the archive for its build architecture.
The release publishes the archive SHA-256. Each archive contains the
executable checksums in `SHA256SUMS`.

| File | SHA-256 |
| --- | --- |
| `firecracker-v1.17.0-x86_64.tgz` | `06094a1108ae9e82aa4c23a775aa92758f53f1175d422270d9d6162cb9ade558` |
| `firecracker-v1.17.0-x86_64` | `99ad0f5cd0514a88aad0e9ae8cfdb3cc3b4ab9d190e1194602406c786b5de7a5` |
| `jailer-v1.17.0-x86_64`      | `65ef226e96f0ceda55ba643f445801ef2cc0ea667ef67cad8ac4f406c9c8434f` |
| `firecracker-v1.17.0-aarch64.tgz` | `e351ebe4f7a16b5873bbd51005d2e6767103cff4d5ebc829df2d3f95a93e2256` |
| `firecracker-v1.17.0-aarch64` | `fe726e0b43c04363ac07e358be4dee982c3947c65ed3ae10c770fef5e1cd756c` |
| `jailer-v1.17.0-aarch64` | `4d8d2dd4dfc1d47932b2bd261479181dd0c54f0a2f32714421a7e7f9f07ddec8` |

Download and extraction stay in memory with a 32 MiB limit.
The agent checks the archive SHA-256 before it parses members.
It checks each executable SHA-256 before publication.
An atomic rename publishes each checked file from a new staging name.
It never runs rejected bytes.
Each new VM start checks both tool hashes and their ownership.
It fetches a missing or invalid current pair without an install token.
Existing VM restore and stop do not need that pair.
A pending download holds no VM operation lock and does not block reports.
Full package preparation runs during install.
Network use also checks commands after a daemon update or restart.
It installs only missing network packages, without preparing storage or KVM.
The owned tools directory is `/var/lib/ciproxy/tools/v1.17.0`.
It includes a root-only owner marker and the upstream licence notices.
Active VMs keep their existing executable inode during a repair.

## VM network

A separate network namespace permits public IPv4 egress.
It blocks IPv6, private networks, metadata addresses, and host access.
The only host exception is this VM's cache address on TCP port 7887.
The agent opens no inbound TCP port.
The agent owns the `cpxN` namespace, root `cpxN` and `cpxNp` links, and
`inet cpxN` firewall table for each allocated network index `N`.
It also reclaims orphan resources with these reserved names.
Allocation skips active, pending, and occupied host indices.
An overlapping address blocks allocation without granting cleanup ownership.
Reconciliation checks cleanup results and retains ownership until absence
is confirmed. Remove and uninstall wait for that cleanup.
One Controller operation owns terminal completion for startup, the daemon,
and uninstall. It removes the saved identity only after checked cleanup.
Uninstall also finishes area, runtime tools, and service cleanup first.
Removed startup can finish saved jobs without a machine credential.

The owned nftables policy blocks private destinations and spoofed sources
before the IPv4 filter hook. Return packets must have an established or
related connection-tracking state. Those states are a set, not a combined
bitmask comparison.

Each network also owns a `CPXN` chain and a jump from `FORWARD` in every
available nft and legacy iptables backend. The chain accepts only the
network's uplink source and established replies to that uplink.
The agent leaves existing default policies unchanged. Docker can set
`FORWARD` to DROP without stopping these permitted VM flows.
Explicit unrelated host firewall denials still need host configuration.
Allocation and cleanup also inspect these chains. A failed deletion keeps
the network index owned until the jump and chain are gone.
The package preparation installs the required iptables command tools.
The shared network adapter checks `ip`, `nft`, `iptables`, and `sysctl`
before its first inventory or create operation. This also covers uninstall
and an automatic update from an older installation.
If a command is missing, it installs only that command's package and checks
again. It does not run a general package upgrade.
A successful check lasts for this adapter's lifetime.
A failed repair keeps network ownership and retries on the next operation.
It does not stop the daemon's reports or existing VM processes.

## Storage and capacity

Identity and control state stay in `/var/lib/ciproxy` with mode `0700`.
`state.json`, `area.json`, and the backing file have mode `0600`.
The ownership and image locks also stay outside the workload mount.

Every installation uses the same storage form, including on native XFS:

| Path                        | Purpose                                         |
| --------------------------- | ----------------------------------------------- |
| `/var/lib/ciproxy/area.xfs` | One sparse XFS backing file                     |
| `/var/lib/ciproxy/area`     | Workload mount                                  |
| `area/images`               | Verified bases and image downloads              |
| `area/jailer`               | Independent VM jails and disposable root copies |
| `area/cache`                | Machine-cache data                              |
| `area/docker`               | Repository Docker bases and disposable copies   |

The area contains the complete protocol job disk plus its image reserve.
The installed `e2fsprogs` package supplies `resize2fs`. It grows a larger
label's private ext4 root before boot, without changing the base image.
The image budget comes out first, then jobs get three quarters of the rest.
Measured XFS overhead uses only the remaining host reserve.
The [image budget guide](image-budget.md) explains the default setting,
physical write limit, measured sizing, and old-area replacement.
Hardware reports still use the underlying host capacity.
They never apply a second reserve to the mounted loop capacity.
Host growth does not silently increase admission or resize a Ready area.
Free-space health remains bounded by both XFS and parent free space.

The mount unit is `var-lib-ciproxy-area.mount`.
The agent and independent VM units require this mount before they start.
VM units remain independent of the agent service lifetime.
The mount uses `loop,rw,nosuid`. It permits devices and execution for jailer.
It does not use `nodev`, `noexec`, forced unmount, or lazy unmount.

### Combine disks on a machine used only for CI

A machine used only for CI can combine its disks into one filesystem.
Jobs, the machine cache, and Docker disks are disposable.
For example, RAID0 or one LVM volume can combine both disks.
The AX42 calculation uses both 512 GB disks as one 1,024 GB filesystem.
That capacity fits six default jobs after the image budget and host reserve.

Hetzner's `installimage` mirrors two disks by default.
A mirror gives one disk's capacity.
See the [installer's default configuration][installimage-config].

[installimage-config]: https://github.com/hetzneronline/installimage/blob/master/config.sh

## Repair and ownership

Repeated install checks the backing inode, byte count, root ownership,
filesystem kind, XFS UUID, and actual loop backing path.
The host device number can change after a remount.
Each operation uses a fresh device snapshot for replacement checks.
It restores a missing mount unit and enables it for boot.
It mounts an unmounted owned area and repairs missing executable files.
It preserves a mounted area and never restarts that mount for repair.
It does not resize or format a published area.
Fresh Creating areas finish measured growth before they become Ready.
The same install call completes each measured growth pass.
A durable old/target length pair permits interrupted growth to resume.
An interrupted first format can resume only in the unpublished Creating
phase. A matching XFS UUID completes that phase without a second format.

The agent refuses to hide nonempty data under an unmounted mountpoint.
It refuses to adopt an unrecorded backing file or replace a foreign unit.
Restore a damaged backing file and `area.json` together from backup.
Do not create a new ownership record for unknown data.
If creation stopped before an ownership record existed, preserve the
orphan file outside the control directory before another first install.
Never move or replace an area that still has active jobs or other users.

For an old installation with top-level `images` or `jailer` data:

1. Drain the old machine in the dashboard.
2. Wait for its jobs and VMs to finish.
3. Stop the old agent service.
4. Back up `/var/lib/ciproxy`, including `state.json`.
5. Move the stopped top-level `images` and `jailer` directories to that
   backup location outside `/var/lib/ciproxy`.
6. Keep `state.json` in place.
7. Run install again. The new daemon fetches a verified image when needed.

## Uninstall

Uninstall stops the agent service and lets independent VM jobs finish.
Before it reads machine data, it waits for exclusive runtime ownership.
If another agent process still runs, it prints one line.
It then waits for that process to stop.
It holds that ownership through final cleanup, also with no recorded VM.
With no recorded VM, it goes directly to guarded area removal.
It first retries pending network cleanup and finds reserved-name orphans.
It needs no area verification, image recovery, or registration.
This path accepts an interrupted Creating area, an unmounted Ready area,
or an area whose reflink check fails.
It permits a never-formatted file only with matching Creating ownership.
With a recorded VM, uninstall verifies the area before image recovery and
VM restoration. It then starts removal and waits for running jobs.
Guest detach waits for bridge tasks to release their handles.
Final cleanup checks that every owned VM has finished.
Only checked area deletion removes image contents during final cleanup.
Guarded removal records removal intent and stops the mount.
It verifies that the mount is gone before it deletes the backing file.
It preserves the backing file while another loop device still uses it.
It removes the owned mount unit, runtime versions, agent service, and state.
Runtime cleanup uses owner markers and needs no current pin or valid hash.
It preserves unowned runtime directories and files.
An unmount or ownership failure preserves the backing file and identity.
Unknown network inspection or remaining owned resources also preserve them.
It gives a repair action instead of forcing deletion.
Final cleanup retries automatically while this uninstall command runs.
Stop this command before you start another uninstall.
The small control directory and lock files can remain after uninstall.
Distribution packages remain installed because other programs can use them.

## Cache integration

Install starts `ciproxy-cache.service` with `area/cache/data` as its data path.
The unit requires the area mount and stops before that mount.
The `ciproxy-cache` account runs the cache service.
A private mount exposes the cache data child to that account.
The parent cache directory stays root-owned with mode `0700`.
A private runtime credential copy keeps the control directory root-only.
The agent uses authenticated HTTP administration on `127.0.0.1:8229`.
Checked-scope Docker attachments reserve only hosted spare disk.
The [crate guide](README.md#gateway-image-and-cache-integration) gives the
handoff, cache recovery, and Docker ownership rules.

## Ext4 and KVM smoke

Use a fresh disposable x64 host with `/var/lib` on ext4 and usable KVM.
Use systemd, cgroup v2, and the distribution package manager.
Install `gh`, `jq`, `rg`, and Python 3 for the smoke operator.
The agent installs its own VM and storage tools.
The host needs the documented CPU, memory, and disk minimum.
The two jobs run sequentially, so one slot is sufficient.

The staging gateway, guest, and image must first meet the agent contract
in [the crate guide](README.md#gateway-image-and-cache-integration).
Build and deploy matching versions before you run live jobs.
Copy [the workflow fixture](scripts/github-smoke-workflow.yml) to the
private test repository. It includes the `host` mode observation window.
Authenticate `gh` for workflow dispatch and run reads.

Run from the repository root in a root shell:

```sh
export CIPROXY_SMOKE_REPO=owner/private-agent-smoke
export CIPROXY_SMOKE_REF=main
export CIPROXY_AGENT_URL=wss://staging.example/agent/
export CIPROXY_SMOKE_CREDENTIALS=/private/own-smoke-credentials.json
export CIPROXY_SMOKE_BINARY=target/debug/ciproxy-agent
export CIPROXY_SMOKE_INTEGRATION_READY=1
bash crates/ciproxy-agent/scripts/smoke-host.sh
```

Use the readiness value only after the staging components are aligned.
The script sets the WSS URL for install through `CIPROXY_AGENT_URL`.
Registration saves it in the identity, and the service uses that endpoint.
It installs on ext4, writes a data sentinel, removes the owned mount unit
and jailer, and repeats install to prove repair without data loss.
It then dispatches two held real Docker jobs.
It captures each root disk before normal teardown removes it.
It also repeats install during the first held job and checks the VM PID.
The evidence includes distinct VM IDs and source/clone inode identities.
FIEMAP proves shared physical extents at equal logical offsets in each
root disk and its verified base. Copy flags alone cannot pass the check.
The script then uninstalls and checks removal of the area and mount unit.

Evidence stays under `.context/ciproxy-mvp/host-smoke-*`.
It contains no install token or complete credential state.
Missing external resources report `SKIP` and exit 77.
A failed assertion exits 1. The script never substitutes fake jobs.
