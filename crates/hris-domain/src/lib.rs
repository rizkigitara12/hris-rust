//! Aturan bisnis HRIS. Crate ini bebas dari Axum, SQLx, dan I/O sehingga
//! seluruh aturan dapat diuji cepat tanpa database.

pub mod attendance;
pub mod employee;
pub mod leave;
pub mod rbac;

pub use attendance::{ClockDecision, Location, haversine_m, late_minutes};
pub use employee::{
    EmployeeError, EmployeeStatus, EmploymentType, normalize_email, validate_email,
    validate_employee_no, validate_phone,
};
pub use leave::{LeaveBalance, LeaveError, LeaveStatus, total_days, validate_request};
pub use rbac::Role;
