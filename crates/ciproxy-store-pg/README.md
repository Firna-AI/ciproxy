# ciproxy-store-pg

The Diesel and PostgreSQL adapter for the hosted ciproxy store.
Composition roots construct its factory.
Services consume the resulting dyn Store.
This crate has no open licence.

## Responsibilities

Implement database queries and private row mappings.
Integrate the shared schema and migrations.
Return the error contract of ciproxy-store-interface.

## What This Crate Does

Scopes resource reads and writes to a workspace.
Keeps GitHub installations and repository access per organization.
Keeps the public switch and the public placement beside the access.
Registration and reinstall do not change the saved values.
Keeps each scale set, runner, and job attached to its organization.
Keeps one scale set for each organization, label, and pool. An unknown
saved pool or placement fails the row read.
A scale-set binding drains when its label is deleted, or when it is in the
public pool and the public switch of its organization is off. The retired
label discovery of maintenance also finds such a public binding. A save of
a scale set clears its remote removal, because the public switch can turn
on again after a removal.
Shared machines can serve every organization of their own workspace.
Stores only caller-supplied token hashes and Boat key ciphertext.
Keeps retired Boat key versions while their sandbox runners are live.
Key erasure waits for concurrent runner inserts before it checks references.
Removing one organization preserves live sandbox-end tokens.
It preserves shared execution resources while another organization remains.
Removal of the last App revokes machine and install credentials.
It retires Boat keys and erases those that no live sandbox needs.
Live sandbox-end tokens stay usable after App removal.
They name one workspace, organization, and runner.
They stop working after that runner reaches its stopped state.
These mutations run in one transaction under a workspace row lock.
The last removal also deletes pending Boat connection grants.
Install, removal, and purge queries serialize on that workspace lock.
Retention queries delete finished jobs after 90 days.
They delete removed organization data after 30 days.
The workspace purge deletes one empty workspace after its 30-day deadline.
A reinstall clears that deadline without restoring execution credentials.
It preserves labels, settings, and job resource history.
Dashboard jobs read current label requests only while queued.
Executed jobs read the retained own-machine or Boat request by runner identity.
Missing retained requests stay unknown, including their vCPUs and decimal-GB
memory and free job disk. Actual allocation stays separate.
Dashboard jobs and metering facts derive the refusal of the fork rule in
SQL, from the pool of the scale set and the saved run facts.
[src/fork_rule_sql.rs](src/fork_rule_sql.rs) holds the one expression. It
is true for a public-pool job whose facts are absent, or whose head
repository ID is absent or differs from the repository ID.
Job rows map machine-handled entry and byte measurements as one optional bundle.
The content source stays independent of measurement presence.
Measured GitHub-only and zero-entry restores both round-trip.
Direct GitHub use and fallback keep no measured counts.
Global GitHub-ID reads return current and retained registrations.
A partial unique index permits only one current registration.
An install into another workspace creates a separate registration.
It transfers no history or shared resource from the old workspace.
Individual and workspace removal preserve each machine's first removal time.

One helper gives workspace usage, savings, and Boat accounting read-only
repeatable-read snapshots.
Boat source costs and cost cursors share one repeatable-read snapshot.
Savings registrations, range totals, and monthly costs share one
repeatable-read read-only snapshot.
The savings read includes removed registrations without loading retained
jobs, start counts, or accounting cursors.
Daily aggregates keep VM sizes and Boat costs without job identifiers.
Each daily size total also keeps `public_starts`, the trusted public-pool
jobs that the savings report leaves out. The Boat cost read for savings
leaves out the runners of public-pool scale sets.
Timestamp aggregates keep exact starts without organization identifiers.
Cursor writes apply caller-supplied signed corrections atomically.
They return false for a stale cursor or a deleted source record.
Accounting and Boat history writes lock the workspace before its children.
Deleting organization data preserves anonymous workspace totals.
The metering service computes the rules and supplies the retention cutoff.
Call its refresh before deleting retained job or organization data.
The saved retention cutoff prevents stale refreshes from restoring old dates.

Atomic GitHub registration creates the workspace, defaults, organization,
and pending initial Admin together. A failed registration rolls back all
of them. GitHub repository refresh atomically replaces one snapshot.
Workspace creation and first GitHub registration share one transaction
helper. It inserts the workspace, initial Free billing, and settings.
It also records the trusted creation time and zero-dollar Free cost from
the same billing creation anchor. BillingState supplies the current Free
or Stripe period.
GitHub labels, pending Admin, and lifecycle events remain in the enclosing
registration transaction.

Gateway registration records the first machine registration time with the
machine, credential, and report. Later contacts preserve it.
Direct machine creation records its database transaction time.

The [GitHub job guide](github-jobs.md) gives job demand and timing writes.

The [execution query guide](execution.md) gives the gateway queries, the
own-machine reservations and routing snapshot, observations, retirement,
immutable Worker job bindings, and guarded result writes.

PgStoreFactory connects and applies pending migrations.
One connector opens every store connection with a 10-second connection timeout
per host or IP address. It enables TCP keepalives after 10 idle seconds, with
5-second probe intervals and three lost probes. A 30-second TCP user timeout
limits unacknowledged transmitted data where the operating system supports it.
Ordinary queries and dedicated sessions have a 30-second statement timeout,
a 5-second lock timeout, and a 30-second idle transaction timeout.
Migrations have separate limits of 10 minutes per statement, 30 seconds per
lock wait, and 60 seconds per idle transaction. The connector sets these
limits before it returns each connection. Other startup parameters stay in
effect. DNS resolution and a live proxy can still prevent timely progress.
One connection serializes ordinary queries across clones of the store.
Each scale set lock owns a separate PostgreSQL connection.
The database releases its advisory lock when that connection closes.
The handle checks the connection so a listener can detect a lost session.
Each scale set has a distinct sequence key, without hashing its identifier.
Organization mutations use waiting leases on other dedicated connections.
Waiting leases return a storage error when their finite lock wait expires.
Two signed 32-bit keys preserve all 64 GitHub organization-ID bits.
Their advisory namespace is separate from one-key scale-set locks.
Waiting takes no ordinary shared-query connection and creates no key row.
Trusted run-facts lookups use a tenant/organization/run index.
Remote scale-set upserts retain internal UUIDs, lock keys, and history.
Managed-group lookup can reuse a retained organization registration.
A verified installation-state update saves the current login and App state
in one statement and returns the saved organization. Workspace, account,
installation, and non-removed state guards prevent stale identity writes.
The original suspension-only API stays available to its existing callers.
The GitHub App uses one transactional lifecycle path for registration,
verified state, removal, and notification insertion. Prepared repository
snapshots and scale-set bindings commit with activation. Removal captures
credential revocation, the last-organization result, and the required
removal cause in the same commit.
Registration uses the same admission predicate as GitHub preparation.
Retained admission takes precedence over the initial holds of a new Add.
Outbox events keep immutable metadata snapshots and sequence order. They
have no cascading workspace or organization reference. Pending cleanup
survives row reuse and retention purge. Confirmation deletes an accepted
event. Pending-organization discovery supports replay after restart.

The [billing query guide](src/billing/README.md) gives the session lock,
quotes, transfer journals, receipts, renewals, and cancellation requests.

Queries are synchronous.
Async services must call them from blocking workers.
This crate contains no scheduler, listener, gateway, KMS client, Boat
client, or runtime composition.

The [overflow store guide](overflow.md) gives the Boat execution sessions,
delivery authority, dispatch, callbacks, runtime registration identities,
and Boat accounting reads.

The dashboard area stores verified GitHub memberships, workspace roles,
access requests, opaque session digests, and encrypted OAuth grants.
Session establishment commits the exact claim continuation, the consumption of
its pending results, and session rotation together. The continuation uses the
existing browser session ID and fixed expiry.
It survives person pruning without a person reference, profile, or OAuth grant.
Authentication expiry cleanup deletes expired continuations.
A claim save writes its pending result in the same transaction. Consumption
deletes only the exact revisions that the session read, so a later write
survives. A pending result stays until a successful session consumes it or its
claim is deleted.
A person record stays only with a role or an open request. Intentional
organization removal keeps a separate durable marker and no owner-removal
retention deadline. Retired labels preserve history while active names
remain unique.
Maintenance discovers workspaces with unfinished retired bindings, then
reads each organization's bindings for cleanup.

Credential-only rotation writes preserve membership freshness. Current-cost
writes read the supplied clock after locking the workspace and machine rows.
They use that time for both price interval boundaries.

Retired scale-set bindings keep completion context and durable cleanup state.
Listener discovery includes unfinished work and pending notification revisions.
Confirmed remote removal excludes the old binding from later cleanup and
discovery without deleting job history.

## Quick Start

```rust
use ciproxy_store_interface::store::StoreFactory;
use ciproxy_store_pg::factory::PgStoreFactory;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let database_url = std::env::var("DATABASE_URL")?;
    let factory: &dyn StoreFactory = &PgStoreFactory;
    let store = factory.connect(&database_url)?;
    let _ = store;
    Ok(())
}
```

Keep the database URL in runtime configuration.
Use the returned store through `Arc<dyn Store>`.
Keep a returned scale set lock handle alive until the listener stops.

## Dashboard fact provenance

Forward migration `202611090000_dashboard_facts` adds nullable public profile,
request, grant, registration, and repository observation metadata. Legacy rows
keep unknown facts empty. Future organization inserts record transaction time.
Reinstall keeps that first observation. A complete repository replacement
records its observation in the same transaction.

Access requests capture the organization identities and logins observed in
their exact workspace. Changed role grants record their supplied event time.
Repeated identical role saves preserve the previous grant date. The existing
identity pruning also removes public names and profile images.

Dashboard jobs expose exact runner identities and report aliases through the
same scoped Actions/attempt projection. Workspace and organization predicates
stay on every alias, placement, and profile-provenance query.

## Development

Install libpq development files.
Start PostgreSQL 15 with the commands in
[AGENTS.md](../../AGENTS.md#commands).
Set DATABASE_URL before store tests or the complete repository gate:

```sh
export DATABASE_URL=postgresql://ciproxy:ciproxy@127.0.0.1:5432/ciproxy_test
cargo build --package ciproxy-store-pg
cargo test --package ciproxy-store-pg --test store_tests
cargo fmt --all -- --check
cargo clippy --package ciproxy-store-pg --all-targets -- -D warnings
```

Tests fail when DATABASE_URL is missing.
Each test creates and removes a unique database on the same server.
The database user needs CREATEDB or superuser rights.
The provided database serves as the maintenance connection.
The fixture removes only the database that it created.
Separate databases isolate sequence keys and advisory locks.
Lock tests terminate only their own lock session.
Metering concurrency tests coordinate tagged sessions through exact database
lock dependencies. They check production cursor writes and report snapshots.
GitHub timing overlap tests use the same signals for competing writes.
CI starts the database for the existing workspace test phase.

### Key Code

- [Installation queries](src/installation_links/README.md) retain exact claims,
  pending authorization results, and local execution admission.
- [src/dashboard](src/dashboard) owns dashboard identity and access queries.
- [src/own_runners.rs](src/own_runners.rs) stores exact execution intents.
- [src/own_observation.rs](src/own_observation.rs) saves one scoped runner
  observation and its first confirmation.
- [src/own_job_bindings.rs](src/own_job_bindings.rs) binds one Worker job ID
  under the exact registered machine runner scope.
- [src/routing_snapshot.rs](src/routing_snapshot.rs) reads coherent routing.
- [src/own_results.rs](src/own_results.rs) and
  [src/boat_results.rs](src/boat_results.rs) apply guarded remote results.

- [src/billing/session.rs](src/billing/session.rs) commits billing state.
- [src/billing/payments.rs](src/billing/payments.rs) reads and saves
  workspace payment journals.
- [src/billing/quotes.rs](src/billing/quotes.rs) reads, saves, and consumes
  paid quotes.
- [src/billing/renewals.rs](src/billing/renewals.rs) stores owned renewal
  outcomes.
- [src/factory.rs](src/factory.rs) opens stores and applies migrations.
- [src/connection.rs](src/connection.rs) owns the private query connection.
- [src/connector.rs](src/connector.rs) bounds all PostgreSQL connections.
- [src/workspaces.rs](src/workspaces.rs) creates shared customer tenants.
- [src/organizations.rs](src/organizations.rs) updates App installation state.
- [src/error.rs](src/error.rs) maps database failures to interface errors.
- [src/scale_sets.rs](src/scale_sets.rs) owns advisory lock sessions.
- [src/job_views.rs](src/job_views.rs) reads tier-visible dashboard jobs,
  preserves trusted alias metadata and retained requests, and keeps actual
  runner dimensions.
- [src/scale_set_tracking.rs](src/scale_set_tracking.rs) owns retired binding
  context, listener discovery, and exact remote cleanup confirmation.
- [src/boat.rs](src/boat.rs) rotates and erases encrypted keys.
- [src/boat_runtime.rs](src/boat_runtime.rs) stores Boat registration
  identities.
- [src/overflow](src/overflow) owns durable Boat execution transactions.
- [src/overflow/authority.rs](src/overflow/authority.rs) reads current
  startup authority for one saved delivery.
- [src/overflow/connections.rs](src/overflow/connections.rs) issues pending
  connection grants under the workspace removal lock.
- [src/github](src/github) owns atomic installation setup, repository
  snapshots, durable job revisions, demand retention, and timing writes.
- [src/machine_removal.rs](src/machine_removal.rs) preserves removal times.
- [src/metering](src/metering) stores cost histories and accounting deltas.
- [src/metering/snapshot.rs](src/metering/snapshot.rs) configures shared
  metering read transactions.
- [src/gateway.rs](src/gateway.rs) owns atomic gateway persistence.
- [src/machine_reads.rs](src/machine_reads.rs) loads coherent machine views.
- [src/machine_observation.rs](src/machine_observation.rs) limits contact
  writes to observed columns.
- [tests/store](tests/store) tests the public API against PostgreSQL.

### Related Docs

- [Store interface](../ciproxy-store-interface/README.md) owns the API.
- [Schema](../ciproxy-schema/README.md) owns migrations and table definitions.
- [Architecture](../../docs/architecture.md) gives the hosted boundaries.
- [Security](../../docs/protocol/security.md) defines key custody.
- [Isolation](../../docs/protocol/security-isolation.md#tenant-isolation)
  defines tenant isolation.
- [Data retention](../../docs/protocol/security-data.md#data-retention)
  defines how long the store keeps each kind of data.
- [Cache](../../docs/protocol/cache.md#cache-tiers) defines handling and counts.
- [App removal](../../docs/protocol/app-removal.md) defines removal.
- [Workspaces](../../docs/protocol/workspaces.md) defines organization joins.
- [Metering](../ciproxy-metering/README.md) documents trusted producer calls.
