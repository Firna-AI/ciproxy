# Repository access and scale sets

This guide describes how the GitHub App integration keeps repository
access, runner groups, scale sets, and their workspace ownership. The
[crate README](README.md) gives the rest of the integration.

## Repository access

Repository refresh reads every installation page and saves the default
branches. Each organization has two pools, and each pool has its own
managed runner group:

- The private group holds the visible private repositories that the
  customer's choice allows. Its `allows_public_repositories` stays false.
- The public group holds the visible public repositories that the choice
  allows. Its `allows_public_repositories` is true. ciproxy syncs it only
  while the switch "Also allow public repositories" is on.

`AllPrivate` includes each new visible repository of an allowed
visibility on refresh: private, and public while the switch is on.
`Selected` IDs can name public repositories, which count only while the
switch is on. A repository that turns public leaves the private group at
the next refresh. GitHub already refuses its jobs in the private group,
because that group does not allow public repositories.
The runtime refreshes repository visibility at startup and every five minutes.
This needs no optional webhook subscription.
Verified `repository` and `installation_repositories` deliveries also trigger
refresh when a provider sends them.

## Runner groups

Managed group names use the stable GitHub organization ID:
`ciproxy-<id>` for the private group and `ciproxy-<id>-public` for the
public group. Reconcile first reads a saved managed group ID of the same
pool, including retained registrations, so an owner rename does not create
another group. It restores the managed name and repository policy on that
same group. After local data is purged, the
stable name finds the retained GitHub group again.
GitHub supports self-hosted runner groups on its Free plan, as its
[Free runner-group announcement][free-groups] confirms.
The live selected-group probe verified the selected-repository policy on
GitHub Free. GitHub runs the job of a selected repository on a runner of
the group. It keeps the job of another private repository queued with no
runner.

Runner group sync creates or updates the managed name and the
public-access policy of the pool. It sets selected repositories through the
separate repository access endpoint after either operation. The create and
update bodies omit repository IDs, so repeated syncs use GitHub's supported
update fields.

## Scale sets

The adapter uses `scaleset` 0.2.0. The foundation live spike used 0.1.0.
The integration tests check the current version with the spike's wire
format and nanosecond timestamps.
Scale-set creation uses GitHub's label acceptance and disables runner
updates. The image release process controls runner versions.
Each label has one scale set in each active pool. The private pool is
always active. The public pool is active only while the public switch is
on. The scale set of the public pool has the name of its label, as the
private one has, but it is in the public group. Reconcile finds a saved
binding by label and pool, so a binding of one pool never serves the other.
The App service reconciles label creation and retirement together. Label
create and delete, maintenance, resume, and reinstall use that service.
Each reconcile upserts current remote IDs while preserving the
internal UUID, advisory lock key, and retained job/runner references.
A saved live set that reports a different group returns
ScaleSetGroupChanged. The adapter makes no unproven remote move and deletes
no unknown or retained resource. That case needs live move proof before
automatic repair can be enabled. It does not erase retained job history.

Before preparing active bindings, reconciliation releases the names of
deleted labels by their exact remote IDs. It also retires each binding of
the public pool while the public switch is off. The store drains such a
binding, so its listener takes no new job, and maintenance retries its
cleanup. The public group stays on GitHub with no scale set, so no runner
takes a job through it. A binding of an active pool with a current label
stays unchanged. Reconciliation renames a retired binding while tracked
work, pending delivery, or a listener lease remains. Otherwise it owns that
listener lease, checks tracked work again, removes the remote resource, and
records cleanup. It retains the binding and its job history. A missing old
remote resource counts as released. Authentication and provider failures
stay errors.

New label validation uses this same reconciler before the API saves the
label. Later reconciliation saves the prepared binding with activation.
Scheduler snapshots read those saved bindings. They use no unsaved remote
preparation result.

`RegistrationService::create` captures the context used by its remote
request. Its `RegisteredRunner` response returns that exact target with
the JIT configuration and runner ID. Runtime callers save the returned
target before delivering the configuration. A later binding read cannot
reconstruct the registration target.

[Binding reconciliation](src/app/bindings.rs) owns creation and retirement.
[Registration storage](../ciproxy-store-interface/registration-targets.md)
describes capture and older records.

## Workspace ownership

All workspaces of one GitHub organization share its two managed runner
groups, so the scale sets of two workspaces can claim the same label name.
Foreign ownership depends on the workspace, not on the name. The public
scale set of a label in the selected workspace is never foreign. A scale
set therefore serves one workspace at most. The selected workspace is the
workspace that a preparation serves.

Before preparation, reconcile reads the current and retained registrations
of the GitHub organization in every workspace. It renames each saved scale
set of another workspace to a stable retired name and label. Unlike the
release of a deleted label, this path never removes such a set. Its running
jobs and retained idle runners stay, and they take no new job. A failed
rename fails that preparation.

Reconcile restores the name and the labels of each saved set of the
selected workspace to its label name. A saved remote ID that another
workspace also claims is foreign. Reconcile gives that shared set a durable
quarantine name and marker label on GitHub. Later retirement renames keep
the quarantine state. A saved-ID ensure never adopts a marked set. It
creates or recovers a fresh current set for that label, so a later return
cannot restore the shared set. A started job on the old remote ID gets its
real completion from
[job completion recovery](run-metadata.md#job-completion-recovery).
GitHub keeps the marker, so the store keeps no extra record. This path
removes no runner.

Before each remote mutation, reconcile chooses the final retirement name
and marker label. One selector checks the provider's existing resources
and every requested customer label. It keeps the chosen name and marker
off the requested labels, also when a collision needs a suffix. A label
that uses an internal prefix remains valid.
[App removal](../../docs/protocol/app-removal.md#removing-the-app) gives
the workspace rule.

## The fork rule

`ciproxy_store_interface::fork_rule` holds the fork rule as pure
functions. `public_job_trusted` trusts a job only when its run facts have a
head repository with the ID of the repository of the run. `job_refusal`
applies it to the public pool only. `AssignmentService` reads the pool of
the listener target's scale set from the assignment snapshot. For a job of
the public pool it returns `Refused` with the reason `Fork` when the rule
does not trust the job, or when the snapshot lacks its repository. A job of
the private pool keeps `TrustedFacts` or `GitHubOnly`.
[Run facts](run-metadata.md#run-facts) gives the case of unreadable run
facts.

[free-groups]: https://github.blog/changelog/2024-10-17-actions-runner-groups-now-available-for-organizations-on-free-plan/
