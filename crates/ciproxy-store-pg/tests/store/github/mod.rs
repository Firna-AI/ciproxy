//! Durable GitHub job UUIDs and atomic App registration against PostgreSQL.

mod demand_tests;
mod fixtures;
mod installation_association_tests;
mod lease_tests;
mod lifecycle_atomic_tests;
mod lifecycle_retention_tests;
mod own_job_binding_tests;
mod own_observation_tests;
mod own_routing_tests;
mod public_repositories_tests;
mod public_routing_tests;
mod reconcile_tests;
mod registration_tests;
mod timing_concurrent_tests;
mod timing_support;
mod timing_tests;
