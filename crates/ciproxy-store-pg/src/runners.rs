//! Runner insertion, lifecycle updates, and private placement mappings.

use ciproxy_protocol::resources::VmSize;
use ciproxy_schema::runners::runners;
use ciproxy_schema::scale_sets::scale_sets;
use ciproxy_store_interface::error::{Error, Result, ResultExt};
use ciproxy_store_interface::runners::{Runner, RunnerPlace, RunnerState, RunnerStore};
use ciproxy_store_interface::scale_sets::RegistrationTarget;
use diesel::prelude::*;
use uuid::Uuid;

use crate::connection::PgStore;
use crate::error::{InternalCause, QueryResultExt, require_record};
use crate::runner_pool::PoolColumn;

#[derive(Queryable, Selectable, Insertable)]
#[diesel(table_name = runners)]
pub(crate) struct RunnerRow {
    id: Uuid,
    workspace_id: Uuid,
    organization_id: Uuid,
    label_id: Uuid,
    scale_set_id: Uuid,
    github_id: Option<i64>,
    pub(crate) registration_scale_set_id: Option<i64>,
    state: String,
    vcpus: i32,
    memory_bytes: i64,
    disk_bytes: i64,
    machine_id: Option<Uuid>,
    first_slot: Option<i32>,
    boat_key_id: Option<Uuid>,
    sandbox_id: Option<String>,
    boat_size_name: Option<String>,
}

impl RunnerRow {
    pub(crate) fn from_record(workspace_id: Uuid, runner: &Runner) -> Result<Self> {
        let (machine_id, first_slot, boat_key_id, sandbox_id, boat_size_name) = match &runner.place
        {
            RunnerPlace::Machine {
                machine_id,
                first_slot,
            } => (Some(*machine_id), Some(*first_slot), None, None, None),
            RunnerPlace::Boat {
                key_id,
                sandbox_id,
                size_name,
            } => (
                None,
                None,
                *key_id,
                Some(sandbox_id.clone()),
                Some(size_name.clone()),
            ),
        };
        let state: &str = runner.state.into();
        Ok(Self {
            id: runner.id,
            workspace_id,
            organization_id: runner.organization_id,
            label_id: runner.label_id,
            scale_set_id: runner.scale_set_id,
            github_id: runner.github_id,
            registration_scale_set_id: None,
            state: state.to_owned(),
            vcpus: i32::try_from(runner.size.vcpu).internal()?,
            memory_bytes: i64::try_from(runner.size.memory_bytes).internal()?,
            disk_bytes: i64::try_from(runner.size.disk_bytes).internal()?,
            machine_id,
            first_slot,
            boat_key_id,
            sandbox_id,
            boat_size_name,
        })
    }

    pub(crate) fn into_record(self) -> Result<Runner> {
        let place = match (
            self.machine_id,
            self.first_slot,
            self.sandbox_id,
            self.boat_size_name,
        ) {
            (Some(machine_id), Some(first_slot), None, None) => RunnerPlace::Machine {
                machine_id,
                first_slot,
            },
            (None, None, Some(sandbox_id), Some(size_name)) => RunnerPlace::Boat {
                key_id: self.boat_key_id,
                sandbox_id,
                size_name,
            },
            _ => return Err(Error::internal(InternalCause::InvalidRow)),
        };
        Ok(Runner {
            id: self.id,
            organization_id: self.organization_id,
            label_id: self.label_id,
            scale_set_id: self.scale_set_id,
            github_id: self.github_id,
            state: self.state.parse().internal()?,
            size: VmSize {
                vcpu: u32::try_from(self.vcpus).internal()?,
                memory_bytes: u64::try_from(self.memory_bytes).internal()?,
                disk_bytes: u64::try_from(self.disk_bytes).internal()?,
            },
            place,
        })
    }
}

impl RunnerStore for PgStore {
    fn save_runner_registration(
        &self,
        workspace_id: Uuid,
        runner_id: Uuid,
        target: RegistrationTarget,
        github_id: i64,
    ) -> Result<()> {
        let count = diesel::update(
            runners::table
                .find(runner_id)
                .filter(runners::workspace_id.eq(workspace_id))
                .filter(runners::organization_id.eq(target.organization_id))
                .filter(runners::label_id.eq(target.label_id))
                .filter(runners::scale_set_id.eq(target.scale_set_id))
                .filter(
                    runners::registration_scale_set_id
                        .is_null()
                        .or(runners::registration_scale_set_id.eq(target.github_id)),
                ),
        )
        .set((
            runners::github_id.eq(github_id),
            runners::registration_scale_set_id.eq(target.github_id),
        ))
        .execute(&mut *self.connection()?)
        .store()?;
        require_record(count)
    }

    fn runner_registration_target(
        &self,
        workspace_id: Uuid,
        organization_id: Uuid,
        runner_id: Uuid,
    ) -> Result<Option<RegistrationTarget>> {
        let mut connection = self.connection()?;
        let row = runners::table
            .find(runner_id)
            .filter(runners::workspace_id.eq(workspace_id))
            .filter(runners::organization_id.eq(organization_id))
            .select((
                runners::label_id,
                runners::scale_set_id,
                runners::registration_scale_set_id,
            ))
            .first::<(Uuid, Uuid, Option<i64>)>(&mut *connection)
            .store()?;
        let Some(github_id) = row.2 else {
            return Ok(None);
        };
        let pool = scale_sets::table
            .find(row.1)
            .filter(scale_sets::workspace_id.eq(workspace_id))
            .select(scale_sets::pool)
            .first::<PoolColumn>(&mut *connection)
            .store()?;
        Ok(Some(RegistrationTarget {
            organization_id,
            label_id: row.0,
            scale_set_id: row.1,
            github_id,
            pool: pool.0,
        }))
    }

    fn update_runner_size(
        &self,
        workspace_id: Uuid,
        organization_id: Uuid,
        id: Uuid,
        size: VmSize,
    ) -> Result<()> {
        let count = diesel::update(
            runners::table
                .filter(runners::workspace_id.eq(workspace_id))
                .filter(runners::organization_id.eq(organization_id))
                .find(id),
        )
        .set((
            runners::vcpus.eq(i32::try_from(size.vcpu).internal()?),
            runners::memory_bytes.eq(i64::try_from(size.memory_bytes).internal()?),
            runners::disk_bytes.eq(i64::try_from(size.disk_bytes).internal()?),
        ))
        .execute(&mut *self.connection()?)
        .store()?;
        require_record(count)
    }

    fn create_runner(&self, workspace_id: Uuid, runner: &Runner) -> Result<()> {
        diesel::insert_into(runners::table)
            .values(RunnerRow::from_record(workspace_id, runner)?)
            .execute(&mut *self.connection()?)
            .store()?;
        Ok(())
    }

    fn runners(&self, workspace_id: Uuid, organization_id: Uuid) -> Result<Vec<Runner>> {
        runners::table
            .filter(runners::workspace_id.eq(workspace_id))
            .filter(runners::organization_id.eq(organization_id))
            .order(runners::id)
            .select(RunnerRow::as_select())
            .load(&mut *self.connection()?)
            .store()?
            .into_iter()
            .map(RunnerRow::into_record)
            .collect()
    }

    fn update_runner(
        &self,
        workspace_id: Uuid,
        organization_id: Uuid,
        id: Uuid,
        state: RunnerState,
        github_id: Option<i64>,
    ) -> Result<()> {
        let state: &str = state.into();
        let count = diesel::update(
            runners::table
                .filter(runners::workspace_id.eq(workspace_id))
                .filter(runners::organization_id.eq(organization_id))
                .find(id),
        )
        .set((runners::state.eq(state), runners::github_id.eq(github_id)))
        .execute(&mut *self.connection()?)
        .store()?;
        require_record(count)
    }
}
