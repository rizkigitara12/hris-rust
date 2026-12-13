//! Lapisan akses data HRIS — PostgreSQL multi-database per modul.

pub mod models;
pub mod repos;
pub mod seed;

pub use models::*;
pub use repos::{Actor, Db, DbConfig, DbError, NewEmployeeInput};
pub use seed::{DEMO_PASSWORD, SeedReport, seed};
