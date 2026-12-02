//! Workspace intent and history-preserving label removal queries.

use crate::scale_sets::ScaleSetRow;
use chrono::{DateTime, Utc};
use ciproxy_schema::labels::labels;
use ciproxy_schema::scale_sets::scale_sets;
use ciproxy_schema::workspaces::workspaces;
use ciproxy_store_interface::error::{Error, Result};
use ciproxy_store_interface::scale_sets::ScaleSet;
use diesel::prelude::*;
use uuid::Uuid;

use crate::connection::PgStore;
use crate::error::{QueryResultExt, require_record};

pub(super) fn rename(store: &PgStore, workspace: Uuid, name: &str) -> Result<()> {
    require_record(
        diesel::update(workspaces::table.find(workspace))
            .set(workspaces::name.eq(name))
            .execute(&mut *store.connection()?)
            .store()?,
    )
}

pub(super) fn retire(
    store: &PgStore,
    workspace: Uuid,
    label: Uuid,
    at: DateTime<Utc>,
) -> Result<()> {
    let name = labels::table
        .find(label)
        .filter(labels::workspace_id.eq(workspace))
        .select(labels::name)
        .first::<String>(&mut *store.connection()?)
        .store()?;
    if name == "ciproxy" {
        return Err(Error::InvalidValue);
    }
    require_record(
        diesel::update(
            labels::table
                .find(label)
                .filter(labels::workspace_id.eq(workspace)),
        )
        .set((
            labels::deleted_at.eq(at),
            labels::allow_machines.eq(false),
            labels::allow_boat.eq(false),
        ))
        .execute(&mut *store.connection()?)
        .store()?,
    )
}

pub(super) fn sets(store: &PgStore, workspace: Uuid, organization: Uuid) -> Result<Vec<ScaleSet>> {
    Ok(scale_sets::table
        .filter(scale_sets::workspace_id.eq(workspace))
        .filter(scale_sets::organization_id.eq(organization))
        .filter(scale_sets::remote_removed_at.is_null())
        .select(ScaleSetRow::as_select())
        .load::<ScaleSetRow>(&mut *store.connection()?)
        .store()?
        .into_iter()
        .map(ScaleSet::from)
        .collect())
}

/// The workspaces with a live remote scale set of a deleted label, or of a
/// public pool whose organization has the public switch off.
pub(super) fn retired_workspaces(store: &PgStore) -> Result<Vec<Uuid>> {
    #[derive(QueryableByName)]
    struct Row {
        #[diesel(sql_type = diesel::sql_types::Uuid)]
        workspace_id: Uuid,
    }
    Ok(diesel::sql_query(
        "SELECT DISTINCT s.workspace_id FROM scale_sets s \
         JOIN labels l ON l.id = s.label_id AND l.workspace_id = s.workspace_id \
         JOIN organizations o ON o.id = s.organization_id AND o.workspace_id = s.workspace_id \
         WHERE s.remote_removed_at IS NULL AND (l.deleted_at IS NOT NULL \
         OR (s.pool = 'public' AND NOT o.public_repositories))",
    )
    .load::<Row>(&mut *store.connection()?)
    .store()?
    .into_iter()
    .map(|row| row.workspace_id)
    .collect())
}
