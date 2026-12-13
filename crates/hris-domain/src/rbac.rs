//! Peran dan matriks izin. Default deny: setiap kemampuan harus eksplisit.

use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Role {
    HrAdmin,
    Manager,
    Employee,
}

impl Role {
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "hr_admin" => Some(Self::HrAdmin),
            "manager" => Some(Self::Manager),
            "employee" => Some(Self::Employee),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::HrAdmin => "hr_admin",
            Self::Manager => "manager",
            Self::Employee => "employee",
        }
    }

    /// Master data karyawan (tambah/ubah/hapus) hanya HR.
    pub fn can_manage_employees(self) -> bool {
        matches!(self, Self::HrAdmin)
    }

    /// Melihat seluruh karyawan, bukan hanya diri sendiri.
    pub fn can_view_all_employees(self) -> bool {
        matches!(self, Self::HrAdmin | Self::Manager)
    }

    /// Menyetujui pengajuan cuti.
    pub fn can_approve_leave(self) -> bool {
        matches!(self, Self::HrAdmin | Self::Manager)
    }

    pub fn can_view_audit(self) -> bool {
        matches!(self, Self::HrAdmin)
    }

    pub fn can_manage_master(self) -> bool {
        matches!(self, Self::HrAdmin)
    }
}

impl fmt::Display for Role {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn employee_cannot_manage_people_or_audit() {
        let role = Role::Employee;
        assert!(!role.can_manage_employees());
        assert!(!role.can_view_all_employees());
        assert!(!role.can_approve_leave());
        assert!(!role.can_view_audit());
    }

    #[test]
    fn manager_can_approve_but_not_manage_master() {
        let role = Role::Manager;
        assert!(role.can_approve_leave());
        assert!(role.can_view_all_employees());
        assert!(!role.can_manage_employees());
        assert!(!role.can_manage_master());
    }

    #[test]
    fn hr_admin_has_full_access() {
        let role = Role::HrAdmin;
        assert!(role.can_manage_employees());
        assert!(role.can_approve_leave());
        assert!(role.can_view_audit());
    }

    #[test]
    fn unknown_role_is_rejected() {
        assert_eq!(Role::parse("superuser"), None);
        assert_eq!(Role::parse("manager"), Some(Role::Manager));
    }
}
