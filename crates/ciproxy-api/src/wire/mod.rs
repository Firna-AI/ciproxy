//! Rust-owned dashboard request, response, query, and path contract.

pub mod access;
pub mod facts;
mod facts_deserialize;
pub mod links;
pub mod machine_statistics;
pub mod machines;
pub mod repositories;
pub mod settings;

pub mod billing;
pub mod job_fit;
pub mod job_overflow;
pub mod jobs;
pub mod money;
pub mod overflow;
pub mod pages;
pub mod savings;
