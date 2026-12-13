//! Lapisan akses data HRIS (SQLx + SQLite untuk demo lokal).

pub mod models;
pub mod repos;
pub mod seed;

pub use models::*;
pub use repos::{Actor, Db, DbError, NewEmployeeInput};
pub use seed::{DEMO_PASSWORD, SeedReport, seed};
