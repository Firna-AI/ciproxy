# Cache and Docker integration

The agent connects each job VM to the machine cache of its host and to a
checked Docker disk. It also relays the trusted cache entry facts of the
control plane to the machine cache. This guide gives that integration
boundary. The [agent README](README.md) gives the rest of the agent.

## Runner handoff

The source-built runner hook reads its original GitHub assignment before
any action setup. The guest measures the actual Docker bridge proxy URL and
the preloaded Docker bytes before the runner can take the job.
It sends the original runtime credentials and permissions over vsock.
The hosted control plane receives only the runner and job identities.
Trusted facts from the hosted `JobPreparation` message then permit
machine-cache registration.
The machine verifies the runtime token outside the VM.
No administration credential enters a VM.

Action setup waits for the agent's decision, with no time limit in the
runner. GitHub's job cancellation and time limit stay the backstop.
The agent saves its decision before it sends it: `MachineCache` with the
sealed original handoff, or `GitHubOnly` for the whole job.
The agent seals a first handoff only when it arrives on the connection that
carried the fresh runner configuration. A boot connection that failed before
configuration does not use up that chance. A lost configuration connection
does.
A first handoff after a reconnect, a configuration retry, or an agent
restart gets `GitHubOnly`. That job uses only GitHub's cache, so it misses
the entries that only the machine cache keeps.
When a received private-pool job cannot get its facts after a
control-plane loss, a drain, a removal, or a stop request, the agent
releases it with `GitHubOnly`. A stop request does not stop that received job.
The hosted side also sends `GitHubOnly` when its App snapshot lacks the
job's repository. The agent applies it only to the matching running job
that has no facts and whose preparation still waits. It saves `GitHubOnly`
before it releases the Worker, and that decision is final. A repeated
delivery sends the same decision again.
For a job that already has facts, or whose preparation started or ended,
that message changes nothing. Later facts cannot restore the machine cache.
The hosted side sends `Refused` for a job that the fork rule refuses. The
agent saves the refusal on the VM record, then sends
`JobDecision::Refused` to the guest of the matching running job. A saved
refusal is final. The agent replays it after a guest reconnect and after
an agent restart, and sends it in place of each later decision. The guest
also keeps the refusal over every later decision.

The start command of each runner names its runner group, `private` or
`public`. The agent saves this pool on the VM record. A start command
without a pool is private. A job of the public pool waits before its first
step until the hosted side sends its trusted facts or a refusal. A
control-plane loss, a drain, a removal, a stop request, a first handoff
without the machine cache, or a hosted `GitHubOnly` does not release it.
The agent logs a warning and keeps the job waiting. Reason: `GitHubOnly`
would run the steps of a fork job. After the trusted facts arrive, the job
can use `GitHubOnly` as a private job does. GitHub's job cancellation and
time limit stay the backstop for a job that waits.

The seal keeps the rights and the URL origins of the first handoff, with a
host-decision marker. An origin is the scheme, host, and port of a URL.
The token, the URL paths, and the queries stay in memory.
A seal without that marker fails to decode, so no older seal is trusted.
A later replay must match both saved origins and cannot add an absent
endpoint. The saved rights replace the rights of the replay.
A sealed replay can recover its cache session, also from saved facts while
the control plane is unavailable.
A mismatch, or a running VM without a seal, uses GitHub's cache.

## Job identity

The job ID of the handoff is the Worker job ID: the `JobId` of the job
request that the runner's Worker gets. The agent records it as the running
job of the VM and reports it in `JobStarted`. `JobPreparation` names that
Worker job ID. Its `TrustedFacts` carry the `JobIdBinding` of the job: the
Worker job ID and the scale-set job ID. The agent applies a preparation only
to the runner whose running job has that Worker job ID. Cache registration,
session recovery, fallback, and cleanup compare only the Worker job ID of
the binding with the handoff. The machine cache accepts a signed
runtime-token `job_id` equal to either ID of the binding, as the
[cache sidecar README](../ciproxy-cache-sidecar/README.md#runtime-token-job-identity)
says.

Saved VM state from an earlier agent holds one `job_id` in its facts. The
agent reads it as a binding of two equal IDs, so that job keeps its
single-ID checks after an update.

Saved VM state from agent 0.1.2 can also hold facts with an explicit null
`job_id` and no `job_ids`. That agent saved them from a preparation that
carried only `job_ids`, and then it chose GitHub's cache for that job.
When the agent reads such saved facts, it logs a warning and drops only
those facts. The VM and its preparation state stay, so the job keeps
GitHub's cache. No trusted job ID or scope comes from the dropped facts.
This recovery applies only to saved VM state. A malformed or partial pair
still fails to load, and a message with a null `job_id` still fails to
decode.

## Machine cache service

Install obtains the checked `ciproxy-cache-sidecar` release and creates
`ciproxy-cache.service`. The unit requires the XFS area mount.
Its stop order closes cache handles before unmount.
The service runs as the dedicated `ciproxy-cache` system user.
The root-owned `/var/lib/ciproxy/area/cache` directory stays private.
Its `data` child holds the cache files and belongs to that user.
The unit binds only that child at `/run/ciproxy-cache/data` for the service.
Before the service starts, its root helper copies the administration
credential into `/run/ciproxy-cache-auth/admin-token`.
That file has root ownership, the cache group, and mode `0640`.
Its root-owned parent has mode `0710` and permits cache-group traversal.
The service can read the copy. It cannot write or replace it.
The unit removes the copy after it stops, including a failed start.
Ordinary firewall repair does not copy the credential.
The original credential and the agent state stay private to root.
The service has no kernel capabilities and cannot gain privileges.
The unit omits `--capacity-bytes`. A restarted service therefore keeps its
entries and writes no new archive until the agent sets its budget.
Its administration endpoint is `127.0.0.1:8229`.
Its private credential is `/var/lib/ciproxy/cache-admin-token`.
VMs can reach only the job listener on port 7887.
The host firewall excludes other inbound interfaces from that listener.

The output firewall applies only to the cache user's sockets.
It blocks host-local addresses, non-public IPv4 ranges, and IPv6.
This includes metadata addresses and the host's public IPv4 addresses.
Only DNS to the current `/etc/resolv.conf` resolvers bypasses those blocks.
Both UDP and TCP DNS work, including an IPv6 resolver.
Public upstream HTTPS stays available.
The service can reply to established VM cache and host administration
connections. That exception applies only in the reply direction.
An established connection that the cache started cannot bypass the blocks.

The private files `/etc/ciproxy-cache.nft` and
`/etc/ciproxy-cache-firewall` hold the policy and its loader.
The unit runs the loader as root before each listener start.
This includes boot and each automatic restart.
The loader reads the current resolvers and applies the rules in one nftables
transaction. A failed load keeps the listener stopped.
The loader passes the rules to `nft` on standard input. SELinux denies
`nft` a direct read of the temporary file in `/run`.
Install and hourly repair create the system user and restore these files.
They apply the policy before they download a release.
Install and repair check the actual cache process before they move data.
The unit supplies a SHA-256 fingerprint through its process environment.
The fingerprint covers the unit definition without its own line.
The agent checks the main process, independently of the published file.
A missing, stale, unreadable, or invalid proof requires protected activation.
The agent stops that process before the loader can move its files.
It tries to start under the protected unit before the release download.
This also repairs an installation interrupted after file publication.
An active process with the current proof keeps running during hourly repair.
If that protected start fails, checked release repair continues.
A failed download cannot leave that old service running as root.
Uninstall stops the service before it removes both private files and rules.
It also removes an interrupted start's transient credential.
The inactive system account remains to avoid reusing its UID.

## Cache metadata relay

The machine cache orders its entries and the GitHub cache entries with
trusted entry facts, as
[Restore order](../../docs/protocol/cache.md#restore-order) requires.
The cache service holds no hosted credential. A root task in the agent
therefore relays its requests for entry facts to the control plane.

A registered agent derives the hosted URL from the endpoint of its identity.
The URL keeps the host and the port, uses `https`, and has the path
`/agent/cache-metadata`. The default route gives
`https://app.ciproxy.dev/agent/cache-metadata`. An agent without a machine
identity starts no relay.

The task uses the private admin listener and its token:

- It turns the relay on with `PUT /metadata-relay` before each long poll.
- It takes one queued request from `GET /metadata-requests`.
- It posts a `CacheMetadataRequest` with the job ID of that request to the
  hosted URL. The machine credential is its bearer token. The control plane
  answers only for a job that runs on this machine.
- It returns the entry list with `POST /metadata-responses`. After a
  hosted failure, it returns no metadata.

The agent also turns the relay on before it recovers or registers a cache
session. So a restarted cache service relays before its sessions restore.
The hosted request times out after 90 seconds. The cache service waits up
to 95 seconds for an answer. Without one, that restore has no entry facts.
The machine credential and the hosted URL stay in the root agent. The admin
messages, the cache service, and the guest never hold them. The cache
service sends no request to the control plane, so its output firewall
stays unchanged.

## Cache budgets and recovery

Before a VM starts or a Docker disk takes space, the cache acknowledges its
smaller byte budget.
Both reservations first release idle Docker bases that exceed the free pool.
Docker preparation keeps its selected source until the attachment owns
its blocks.
Each filesystem growth step releases space before it extends the disk.
Root admission, Docker leases, and the first report budget share one
allocation lock.
The cache waits for active file reads and writes before that acknowledgement.
If administration fails, the agent stops the service and removes its
occupied cache files. The job then uses GitHub or sees a cache miss.
Offline recovery reclaims both the parent cache directory and its `data`
child. This also releases bytes after an interrupted data move.
If the host cannot close handles or release files, admission waits for repair.
A Docker disk is then not attached, and its job uses the root disk.
A missing service alone does not block admission.
The periodic budget refresh allocates no space. When it fails, the agent
starts the service if necessary and tries again later.
This failure recovery does not run the offline cache clear.
Job exit revokes sessions by the persisted trusted assignment.
This also applies after restart.
The assignment holds the organization, repository, run, job IDs, and runner.
Reconnect recovers that assignment's live credential before registering again.
When the service lost that session, a replay with the saved origins
registers again with the saved rights.
Runtime credentials remain in memory.
The persisted setup phase prevents another Docker attachment after setup starts.
A failed revoke stops the service to invalidate its sessions.
ClearCache still requires confirmed deletion.

## Docker disks

Checked-scope Docker ownership, copies, drive switching, and guest setup
share a bounded attachment path.
Each active Docker lease persists its repository, writer access, and
reserved logical bytes. The lease is the only Docker ownership record.
A repository has at most one writer lease at a time.
The agent counts the leased bytes before it admits a new VM root.
Cleanup removes the job's Docker disk before its lease, so a failed cleanup
keeps the reservation. A file that is already gone counts as removed.
Each lease also records drive handoff and failed attachment recovery.
A failed mount first waits for Firecracker to close the drive.
Recovery discards a failed writer's base and the failed job attachment.
It keeps the reserved bytes until that job exits.
A failed copy cannot discard a source held by a running writer.
Offline checks discard an unusable idle source before another job uses it.
A failed Firecracker switch preserves the source because it proves no
filesystem failure. Reconnect and periodic reconciliation retry pending
drive closure. Repeated guest outcomes cannot discard a replacement base.
Disposable Docker disks use the same reflink copy as VM roots.
Only hosted spare disk can grant a new lease. A no-fit disk uses root Docker.
Filesystem growth checks actual free blocks before it acknowledges readiness.
The hosted spare adapter uses each machine's selected image.
Live KVM proof remains required.

## Related docs

- [Cache](../../docs/protocol/cache.md) defines the cache rules and the
  job ID pair. [Cache handoff](../../docs/protocol/cache-handoff.md) defines
  the cache handoff.
- [Isolation](../../docs/protocol/security-isolation.md) defines job isolation.
- [Cache sidecar](../ciproxy-cache-sidecar/README.md) gives the admin
  listener routes and the restore result without entry facts.
- [Smoke checks](smoke-checks.md) give the live cache and Docker checks.
