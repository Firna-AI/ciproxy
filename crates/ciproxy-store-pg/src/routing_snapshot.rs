//! One repeatable-read view of every persisted routing input.

use ciproxy_schema::github::github_jobs;
use ciproxy_schema::labels::labels;
use ciproxy_schema::organizations::organizations;
use ciproxy_schema::runners::runners;
use ciproxy_schema::scale_sets::scale_sets;
use ciproxy_schema::settings::settings;
use ciproxy_store_interface::error::{Result, ResultExt};
use ciproxy_store_interface::organizations::Organization;
use ciproxy_store_interface::own_runners::RoutingSnapshot;
use ciproxy_store_interface::scale_sets::{RunnerPool, ScaleSet};
use diesel::prelude::*;
use uuid::Uuid;

use crate::error::QueryResultExt;
use crate::gateway_transaction::read_snapshot;
use crate::labels::LabelRow;
use crate::machine_reads::load_snapshots;
use crate::organization_rows::OrganizationRow;
use crate::own_runners::load;
use crate::runners::RunnerRow;
use crate::scale_sets::ScaleSetRow;
use crate::settings::SettingsRow;

pub(crate) fn snapshot(
    connection: &mut PgConnection,
    workspace_id: Uuid,
) -> Result<RoutingSnapshot> {
    read_snapshot(connection, |connection| {
        let organizations = organizations::table
            .filter(organizations::workspace_id.eq(workspace_id))
            .order(organizations::id)
            .select(OrganizationRow::as_select())
            .load::<OrganizationRow>(connection)
            .store()?
            .into_iter()
            .map(OrganizationRow::into_record)
            .collect::<Result<Vec<_>>>()?;
        let labels = labels::table
            .filter(labels::workspace_id.eq(workspace_id))
            .filter(labels::deleted_at.is_null())
            .order(labels::name)
            .select(LabelRow::as_select())
            .load::<LabelRow>(connection)
            .store()?
            .into_iter()
            .map(LabelRow::into_record)
            .collect::<Result<Vec<_>>>()?;
        let jobs = github_jobs::table
            .filter(github_jobs::workspace_id.eq(workspace_id))
            .order((github_jobs::assigned_at, github_jobs::job_id))
            .select(github_jobs::body)
            .load::<serde_json::Value>(connection)
            .store()?
            .into_iter()
            .map(|body| serde_json::from_value(body).internal())
            .collect::<Result<Vec<_>>>()?;
        let settings = settings::table
            .find(workspace_id)
            .select(SettingsRow::as_select())
            .first::<SettingsRow>(connection)
            .store()?
            .into_record()?;
        Ok(RoutingSnapshot {
            scale_sets: scale_sets::table
                .filter(scale_sets::workspace_id.eq(workspace_id))
                .filter(scale_sets::remote_removed_at.is_null())
                .filter(scale_sets::label_id.eq_any(labels.iter().map(|label| label.id)))
                .order(scale_sets::id)
                .select(ScaleSetRow::as_select())
                .load::<ScaleSetRow>(connection)
                .store()?
                .into_iter()
                .map(ScaleSet::from)
                .filter(|set| live(set, &organizations))
                .collect(),
            overflow: crate::overflow::rows::load(connection, workspace_id)?,
            boat_intents: crate::boat_runtime::load(connection, workspace_id)?,
            boat_runners: runners::table
                .filter(runners::workspace_id.eq(workspace_id))
                .filter(runners::sandbox_id.is_not_null())
                .order(runners::id)
                .select(RunnerRow::as_select())
                .load::<RunnerRow>(connection)
                .store()?
                .into_iter()
                .map(RunnerRow::into_record)
                .collect::<Result<Vec<_>>>()?,
            workspace_id,
            organizations,
            labels,
            jobs,
            settings,
            machines: load_snapshots(connection, workspace_id)?,
            runners: load(connection, workspace_id)?,
        })
    })
}

/// A public-pool binding drains while the public switch of its organization
/// is off, as a binding of a deleted label does. Neither gets a new runner.
fn live(set: &ScaleSet, organizations: &[Organization]) -> bool {
    set.pool == RunnerPool::Private
        || organizations.iter().any(|organization| {
            organization.id == set.organization_id && organization.public_repositories.allowed
        })
}
