//! The text column of a scale-set pool, checked when a row is read.

use ciproxy_store_interface::scale_sets::RunnerPool;
use diesel::deserialize::{self, FromSql, FromSqlRow};
use diesel::pg::{Pg, PgValue};
use diesel::sql_types::Text;

/// A saved pool value. An unknown text fails the row read.
#[derive(Clone, Copy, Debug, FromSqlRow)]
pub(crate) struct PoolColumn(pub(crate) RunnerPool);

impl FromSql<Text, Pg> for PoolColumn {
    fn from_sql(bytes: PgValue<'_>) -> deserialize::Result<Self> {
        let text = <String as FromSql<Text, Pg>>::from_sql(bytes)?;
        Ok(Self(text.parse()?))
    }
}

/// The saved text of a pool.
pub(crate) fn pool_text(pool: RunnerPool) -> &'static str {
    pool.into()
}
