//! Aturan cuti: rentang tanggal, saldo, dan state machine persetujuan.

use chrono::{Datelike, NaiveDate, Weekday};
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LeaveStatus {
    Pending,
    Approved,
    Rejected,
    Cancelled,
}

impl LeaveStatus {
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "pending" => Some(Self::Pending),
            "approved" => Some(Self::Approved),
            "rejected" => Some(Self::Rejected),
            "cancelled" => Some(Self::Cancelled),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Approved => "approved",
            Self::Rejected => "rejected",
            Self::Cancelled => "cancelled",
        }
    }

    pub fn is_final(self) -> bool {
        !matches!(self, Self::Pending)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LeaveBalance {
    pub entitled: i64,
    pub used: i64,
}

impl LeaveBalance {
    pub fn remaining(self) -> i64 {
        (self.entitled - self.used).max(0)
    }

    pub fn ensure_available(self, requested: i64) -> Result<(), LeaveError> {
        if requested <= 0 {
            return Err(LeaveError::InvalidRange);
        }
        if requested > self.remaining() {
            return Err(LeaveError::InsufficientBalance {
                remaining: self.remaining(),
                requested,
            });
        }
        Ok(())
    }
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum LeaveError {
    #[error("tanggal selesai tidak boleh sebelum tanggal mulai")]
    InvalidRange,
    #[error("alasan minimal 5 karakter")]
    ReasonTooShort,
    #[error("saldo cuti tidak cukup: sisa {remaining} hari, diminta {requested} hari")]
    InsufficientBalance { remaining: i64, requested: i64 },
    #[error("pengajuan tidak berada pada status pending")]
    NotPending,
    #[error("status tujuan tidak valid")]
    InvalidTransition,
}

/// Jumlah hari cuti dihitung sebagai hari kerja (Senin–Jumat), inklusif.
pub fn total_days(start: NaiveDate, end: NaiveDate) -> Result<i64, LeaveError> {
    if end < start {
        return Err(LeaveError::InvalidRange);
    }
    let mut days = 0;
    let mut cursor = start;
    while cursor <= end {
        if !matches!(cursor.weekday(), Weekday::Sat | Weekday::Sun) {
            days += 1;
        }
        cursor = cursor.succ_opt().ok_or(LeaveError::InvalidRange)?;
    }
    Ok(days)
}

pub fn validate_request(start: NaiveDate, end: NaiveDate, reason: &str) -> Result<i64, LeaveError> {
    let days = total_days(start, end)?;
    if days == 0 {
        return Err(LeaveError::InvalidRange);
    }
    if reason.trim().chars().count() < 5 {
        return Err(LeaveError::ReasonTooShort);
    }
    Ok(days)
}

/// Transisi status yang diizinkan. Semua transisi lain ditolak.
pub fn can_transition(from: LeaveStatus, to: LeaveStatus) -> bool {
    matches!(
        (from, to),
        (LeaveStatus::Pending, LeaveStatus::Approved)
            | (LeaveStatus::Pending, LeaveStatus::Rejected)
            | (LeaveStatus::Pending, LeaveStatus::Cancelled)
            | (LeaveStatus::Approved, LeaveStatus::Cancelled)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }

    #[test]
    fn counts_weekdays_only() {
        // Senin 14 Des 2026 s.d. Minggu 20 Des 2026 = 5 hari kerja.
        assert_eq!(total_days(d(2026, 12, 14), d(2026, 12, 20)).unwrap(), 5);
        // Sabtu saja = 0 hari.
        assert_eq!(total_days(d(2026, 12, 19), d(2026, 12, 19)).unwrap(), 0);
    }

    #[test]
    fn rejects_reversed_range_and_short_reason() {
        assert_eq!(
            validate_request(d(2026, 12, 20), d(2026, 12, 14), "acara keluarga"),
            Err(LeaveError::InvalidRange)
        );
        assert_eq!(
            validate_request(d(2026, 12, 14), d(2026, 12, 18), "cuti"),
            Err(LeaveError::ReasonTooShort)
        );
    }

    #[test]
    fn balance_check() {
        let balance = LeaveBalance {
            entitled: 12,
            used: 10,
        };
        assert_eq!(balance.remaining(), 2);
        assert!(balance.ensure_available(2).is_ok());
        assert_eq!(
            balance.ensure_available(3),
            Err(LeaveError::InsufficientBalance {
                remaining: 2,
                requested: 3
            })
        );
    }

    #[test]
    fn state_machine_is_strict() {
        assert!(can_transition(LeaveStatus::Pending, LeaveStatus::Approved));
        assert!(can_transition(
            LeaveStatus::Approved,
            LeaveStatus::Cancelled
        ));
        assert!(!can_transition(
            LeaveStatus::Approved,
            LeaveStatus::Rejected
        ));
        assert!(!can_transition(
            LeaveStatus::Rejected,
            LeaveStatus::Approved
        ));
        assert!(!can_transition(LeaveStatus::Pending, LeaveStatus::Pending));
    }
}
