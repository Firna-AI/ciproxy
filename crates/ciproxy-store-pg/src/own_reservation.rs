//! Recheck mutable execution authority while reserving a new own-machine runner.

use ciproxy_schema::installation_links::organization_activation;
use ciproxy_schema::labels::labels;
use ciproxy_schema::machines::machines;
use ciproxy_schema::organizations::organizations;
use ciproxy_schema::scale_sets::scale_sets;
use ciproxy_schema::workspaces::workspaces;
use ciproxy_store_interface::error::{Error, Result};
use ciproxy_store_interface::organizations::PublicPlacement;
use ciproxy_store_interface::own_runners::OwnRunner;
use ciproxy_store_interface::runners::{RunnerPlace, RunnerState};
use ciproxy_store_interface::scale_sets::RunnerPool;
use diesel::prelude::*;
use uuid::Uuid;

use crate::error::QueryResultExt;
use crate::labels::LabelRow;
use crate::platform_text::parse_platform;
use crate::runner_pool::pool_text;

pub(crate) fn require_authority(
    connection: &mut PgConnection,
    workspace_id: Uuid,
    intent: &OwnRunner,
) -> Result<()> {
    if intent.runner.state != RunnerState::Starting {
        return Ok(());
    }
    let RunnerPlace::Machine { machine_id, .. } = intent.runner.place else {
        return Err(Error::InvalidReference);
    };
    workspaces::table
        .find(workspace_id)
        .select(workspaces::id)
        .for_update()
        .first::<Uuid>(connection)
        .store()?;
    let Some(machine_platform) = machines::table
        .find(machine_id)
        .filter(machines::workspace_id.eq(workspace_id))
        .filter(machines::removed_at.is_null())
        .filter(machines::draining.eq(false))
        .select(machines::platform)
        .for_update()
        .first::<String>(connection)
        .optional()
        .store()?
    else {
        return Err(Error::InvalidReference);
    };
    let Some((public_allowed, public_placement)) = organizations::table
        .find(intent.runner.organization_id)
        .filter(organizations::workspace_id.eq(workspace_id))
        .filter(organizations::app_state.eq("active"))
        .select((
            organizations::public_repositories,
            organizations::public_placement,
        ))
        .for_update()
        .first::<(bool, String)>(connection)
        .optional()
        .store()?
    else {
        return Err(Error::InvalidReference);
    };
    let pool = scale_sets::table
        .find(intent.runner.scale_set_id)
        .filter(scale_sets::workspace_id.eq(workspace_id))
        .filter(scale_sets::organization_id.eq(intent.runner.organization_id))
        .select(scale_sets::pool)
        .first::<String>(connection)
        .optional()
        .store()?
        .ok_or(Error::InvalidReference)?;
    // A public-pool binding drains while the public switch is off, and
    // "Boat only" starts no public runner on an own machine.
    let machines: &str = PublicPlacement::Machines.into();
    if pool != pool_text(RunnerPool::Private) && !(public_allowed && public_placement == machines) {
        return Err(Error::InvalidReference);
    }
    let admitted = organization_activation::table
        .find(intent.runner.organization_id)
        .filter(organization_activation::workspace_id.eq(workspace_id))
        .filter(organization_activation::admitted.eq(true))
        .select(organization_activation::organization_id)
        .for_update()
        .first::<Uuid>(connection)
        .optional()
        .store()?;
    if admitted.is_none() {
        return Err(Error::InvalidReference);
    }
    let label = labels::table
        .find(intent.runner.label_id)
        .filter(labels::workspace_id.eq(workspace_id))
        .filter(labels::deleted_at.is_null())
        .select(LabelRow::as_select())
        .for_update()
        .first::<LabelRow>(connection)
        .store()?
        .into_record()?;
    if !label.allow_machines
        || label.size != intent.requested_size
        || label.platform != parse_platform(&machine_platform)?
    {
        return Err(Error::InvalidValue);
    }
    Ok(())
}
