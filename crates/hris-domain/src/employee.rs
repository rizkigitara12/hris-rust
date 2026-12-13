//! Aturan data induk karyawan: validasi identitas dasar dan status.

use chrono::NaiveDate;
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EmployeeStatus {
    Active,
    Inactive,
    Terminated,
}

impl EmployeeStatus {
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "active" => Some(Self::Active),
            "inactive" => Some(Self::Inactive),
            "terminated" => Some(Self::Terminated),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Inactive => "inactive",
            Self::Terminated => "terminated",
        }
    }

    pub fn is_active(self) -> bool {
        matches!(self, Self::Active)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EmploymentType {
    Permanent,
    Contract,
    Intern,
}

impl EmploymentType {
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "permanent" => Some(Self::Permanent),
            "contract" => Some(Self::Contract),
            "intern" => Some(Self::Intern),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Permanent => "permanent",
            Self::Contract => "contract",
            Self::Intern => "intern",
        }
    }
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum EmployeeError {
    #[error("nama lengkap wajib diisi")]
    EmptyName,
    #[error("email tidak valid")]
    InvalidEmail,
    #[error("nomor karyawan tidak valid (contoh: EMP-0001)")]
    InvalidEmployeeNo,
    #[error("tanggal masuk tidak boleh di masa depan")]
    FutureJoinDate,
    #[error("nomor telepon tidak valid")]
    InvalidPhone,
}

/// Validasi email sederhana namun ketat: satu `@`, ada titik di domain,
/// tanpa spasi, panjang wajar.
pub fn validate_email(email: &str) -> bool {
    let email = email.trim();
    if email.len() < 5 || email.len() > 120 || email.contains(char::is_whitespace) {
        return false;
    }
    let mut parts = email.split('@');
    let (Some(local), Some(domain), None) = (parts.next(), parts.next(), parts.next()) else {
        return false;
    };
    if local.is_empty() || domain.is_empty() || !domain.contains('.') {
        return false;
    }
    if domain.starts_with('.') || domain.ends_with('.') {
        return false;
    }
    domain
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-')
}

pub fn normalize_email(email: &str) -> String {
    email.trim().to_ascii_lowercase()
}

pub fn validate_employee_no(value: &str) -> bool {
    let value = value.trim();
    value.len() >= 3
        && value.len() <= 24
        && value
            .chars()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '-')
}

pub fn validate_phone(value: &str) -> bool {
    let value = value.trim();
    !value.is_empty()
        && value.len() <= 24
        && value
            .chars()
            .all(|c| c.is_ascii_digit() || c == '+' || c == '-' || c == ' ')
}

/// Validasi gabungan saat karyawan dibuat.
pub fn validate_new_employee(
    full_name: &str,
    email: &str,
    employee_no: &str,
    phone: &str,
    join_date: NaiveDate,
    today: NaiveDate,
) -> Result<(), EmployeeError> {
    if full_name.trim().len() < 3 {
        return Err(EmployeeError::EmptyName);
    }
    if !validate_email(email) {
        return Err(EmployeeError::InvalidEmail);
    }
    if !validate_employee_no(employee_no) {
        return Err(EmployeeError::InvalidEmployeeNo);
    }
    if !validate_phone(phone) {
        return Err(EmployeeError::InvalidPhone);
    }
    if join_date > today {
        return Err(EmployeeError::FutureJoinDate);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn email_rules() {
        assert!(validate_email("rizky@axioma.local"));
        assert!(validate_email("qa.team@sub.example.co.id"));
        assert!(!validate_email("tanpa-at"));
        assert!(!validate_email("a@b"));
        assert!(!validate_email("spasi @example.com"));
        assert!(!validate_email("a@@b.com"));
    }

    #[test]
    fn employee_number_rules() {
        assert!(validate_employee_no("EMP-0001"));
        assert!(!validate_employee_no("emp-1"));
        assert!(!validate_employee_no(""));
    }

    #[test]
    fn join_date_cannot_be_future() {
        let today = NaiveDate::from_ymd_opt(2026, 12, 13).unwrap();
        let future = NaiveDate::from_ymd_opt(2027, 1, 1).unwrap();
        let result = validate_new_employee(
            "Rizky Aditya",
            "rizky@axioma.local",
            "EMP-0001",
            "+62 812 0000 0000",
            future,
            today,
        );
        assert_eq!(result, Err(EmployeeError::FutureJoinDate));
    }
}
