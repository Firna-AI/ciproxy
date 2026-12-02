//! The fork rule of `ciproxy_store_interface::fork_rule` as one SQL expression.
//!
//! The job views and the metering facts derive a refusal with this
//! expression, so that they agree with the runner path. No table stores a
//! refusal flag.

/// Expand to a SQL boolean that is true when the fork rule refuses a job.
///
/// `$pool` is the text pool column of the scale set of the job. `$facts` is
/// the JSONB run facts of the job, a `RunFacts` value. The expression is
/// true when the pool is `public` and the facts do not prove a trusted job:
/// the facts are absent, the head repository is absent, or the head
/// repository id differs from the repository id. This is
/// `job_refusal(pool, facts).is_some()`.
macro_rules! refused_sql {
    ($pool:literal, $facts:literal) => {
        concat!(
            "(",
            $pool,
            "='public' AND NOT COALESCE((",
            $facts,
            "->'head_repository'->>'id')::bigint=(",
            $facts,
            "->'repository'->>'id')::bigint,false))"
        )
    };
}

pub(crate) use refused_sql;
