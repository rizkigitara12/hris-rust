//! Registry navigasi: modul global, submenu kontekstual, dan penentuan modul aktif.

use crate::i18n::I18n;
use hris_domain::Role;

pub struct MenuNode {
    pub label_id: &'static str,
    pub label_en: &'static str,
    pub path: &'static str,
}

pub struct ModuleDef {
    pub key: &'static str,
    pub label_id: &'static str,
    pub label_en: &'static str,
    pub home: &'static str,
    pub nodes: &'static [MenuNode],
}

const EMPLOYEE_MENU: &[MenuNode] = &[
    MenuNode {
        label_id: "Dasbor Karyawan",
        label_en: "Employee Dashboard",
        path: "/dashboard",
    },
    MenuNode {
        label_id: "Master Karyawan",
        label_en: "Master Employee",
        path: "/employees",
    },
    MenuNode {
        label_id: "Kontrak Kerja",
        label_en: "Employment Contracts",
        path: "/modules/employee/contracts",
    },
    MenuNode {
        label_id: "Mutasi & Riwayat",
        label_en: "Mutations & History",
        path: "/modules/employee/mutations",
    },
    MenuNode {
        label_id: "Keluarga",
        label_en: "Family",
        path: "/modules/employee/family",
    },
    MenuNode {
        label_id: "Pendidikan",
        label_en: "Education",
        path: "/modules/employee/education",
    },
    MenuNode {
        label_id: "Dokumen",
        label_en: "Documents",
        path: "/modules/employee/documents",
    },
    MenuNode {
        label_id: "Riwayat Cuti",
        label_en: "Leave History",
        path: "/modules/employee/leave-history",
    },
    MenuNode {
        label_id: "Transfer Karyawan",
        label_en: "Employee Transfer",
        path: "/modules/employee/transfers",
    },
    MenuNode {
        label_id: "Riwayat KPI",
        label_en: "KPI History",
        path: "/modules/employee/kpi",
    },
];

const ORGANIZATION_MENU: &[MenuNode] = &[
    MenuNode {
        label_id: "Dasbor Organisasi",
        label_en: "Organization Dashboard",
        path: "/organization",
    },
    MenuNode {
        label_id: "Departemen",
        label_en: "Departments",
        path: "/organization/departments",
    },
    MenuNode {
        label_id: "Jabatan",
        label_en: "Positions",
        path: "/organization/positions",
    },
    MenuNode {
        label_id: "Perusahaan",
        label_en: "Companies",
        path: "/modules/organization/companies",
    },
    MenuNode {
        label_id: "Divisi",
        label_en: "Divisions",
        path: "/modules/organization/divisions",
    },
    MenuNode {
        label_id: "Lokasi Kerja",
        label_en: "Work Locations",
        path: "/modules/organization/locations",
    },
    MenuNode {
        label_id: "Struktur Organisasi",
        label_en: "Org Structure",
        path: "/modules/organization/structure",
    },
    MenuNode {
        label_id: "Kebijakan Perusahaan",
        label_en: "Company Policies",
        path: "/modules/organization/policies",
    },
];

const ATTENDANCE_MENU: &[MenuNode] = &[
    MenuNode {
        label_id: "Dasbor Kehadiran",
        label_en: "Attendance Dashboard",
        path: "/attendance",
    },
    MenuNode {
        label_id: "Cuti & Izin",
        label_en: "Leave & Permits",
        path: "/leave",
    },
    MenuNode {
        label_id: "Persetujuan",
        label_en: "Approvals",
        path: "/approvals",
    },
    MenuNode {
        label_id: "Raw Scan",
        label_en: "Raw Scans",
        path: "/modules/attendance/scans",
    },
    MenuNode {
        label_id: "Shift & Roster",
        label_en: "Shift & Roster",
        path: "/modules/attendance/shifts",
    },
    MenuNode {
        label_id: "Hari Libur",
        label_en: "Holidays",
        path: "/modules/attendance/holidays",
    },
    MenuNode {
        label_id: "Lembur",
        label_en: "Overtime",
        path: "/modules/attendance/overtime",
    },
    MenuNode {
        label_id: "Koreksi Absensi",
        label_en: "Attendance Correction",
        path: "/modules/attendance/corrections",
    },
    MenuNode {
        label_id: "Saldo Cuti",
        label_en: "Leave Balance",
        path: "/leave",
    },
];

const PAYROLL_MENU: &[MenuNode] = &[
    MenuNode {
        label_id: "Dasbor Payroll",
        label_en: "Payroll Dashboard",
        path: "/modules/payroll",
    },
    MenuNode {
        label_id: "Komponen Gaji",
        label_en: "Salary Components",
        path: "/modules/payroll/components",
    },
    MenuNode {
        label_id: "Gaji Karyawan",
        label_en: "Employee Salary",
        path: "/modules/payroll/salaries",
    },
    MenuNode {
        label_id: "Proses Payroll",
        label_en: "Payroll Run",
        path: "/modules/payroll/runs",
    },
    MenuNode {
        label_id: "Slip Gaji",
        label_en: "Payslips",
        path: "/modules/payroll/payslips",
    },
    MenuNode {
        label_id: "Pajak & BPJS",
        label_en: "Tax & BPJS",
        path: "/modules/payroll/tax",
    },
    MenuNode {
        label_id: "Pembayaran Bank",
        label_en: "Bank Payment",
        path: "/modules/payroll/bank",
    },
];

const PHK_MENU: &[MenuNode] = &[
    MenuNode {
        label_id: "Dasbor PHK",
        label_en: "Termination Dashboard",
        path: "/modules/phk",
    },
    MenuNode {
        label_id: "Pengajuan PHK",
        label_en: "Termination Requests",
        path: "/modules/phk/requests",
    },
    MenuNode {
        label_id: "Perhitungan Pesangon",
        label_en: "Severance Calculation",
        path: "/modules/phk/calculations",
    },
    MenuNode {
        label_id: "Dokumen PHK",
        label_en: "Termination Documents",
        path: "/modules/phk/documents",
    },
    MenuNode {
        label_id: "Exit Interview",
        label_en: "Exit Interview",
        path: "/modules/phk/exit-interviews",
    },
];

const BENEFIT_MENU: &[MenuNode] = &[
    MenuNode {
        label_id: "Dasbor Benefit",
        label_en: "Benefit Dashboard",
        path: "/modules/benefit",
    },
    MenuNode {
        label_id: "Pinjaman",
        label_en: "Loans",
        path: "/modules/benefit/loans",
    },
    MenuNode {
        label_id: "Angsuran",
        label_en: "Installments",
        path: "/modules/benefit/installments",
    },
    MenuNode {
        label_id: "Reimburse",
        label_en: "Reimbursements",
        path: "/modules/benefit/reimbursements",
    },
    MenuNode {
        label_id: "Medical",
        label_en: "Medical",
        path: "/modules/benefit/medical",
    },
];

const REIMBURSE_MENU: &[MenuNode] = &[
    MenuNode {
        label_id: "Dasbor Reimburse",
        label_en: "Reimburse Dashboard",
        path: "/modules/reimburse",
    },
    MenuNode {
        label_id: "Pengajuan",
        label_en: "Requests",
        path: "/modules/reimburse/requests",
    },
    MenuNode {
        label_id: "Persetujuan",
        label_en: "Approvals",
        path: "/modules/reimburse/approvals",
    },
    MenuNode {
        label_id: "Pembayaran",
        label_en: "Payments",
        path: "/modules/reimburse/payments",
    },
];

const APPRAISAL_MENU: &[MenuNode] = &[
    MenuNode {
        label_id: "Dasbor Penilaian",
        label_en: "Appraisal Dashboard",
        path: "/modules/appraisal",
    },
    MenuNode {
        label_id: "Periode",
        label_en: "Periods",
        path: "/modules/appraisal/periods",
    },
    MenuNode {
        label_id: "Indikator",
        label_en: "Indicators",
        path: "/modules/appraisal/indicators",
    },
    MenuNode {
        label_id: "Matriks",
        label_en: "Matrix",
        path: "/modules/appraisal/matrix",
    },
    MenuNode {
        label_id: "Penilaian",
        label_en: "Assessments",
        path: "/modules/appraisal/assessments",
    },
    MenuNode {
        label_id: "Hasil",
        label_en: "Results",
        path: "/modules/appraisal/results",
    },
];

const TRAINING_MENU: &[MenuNode] = &[
    MenuNode {
        label_id: "Dasbor Training",
        label_en: "Training Dashboard",
        path: "/modules/training",
    },
    MenuNode {
        label_id: "Program",
        label_en: "Programs",
        path: "/modules/training/programs",
    },
    MenuNode {
        label_id: "Sesi",
        label_en: "Sessions",
        path: "/modules/training/sessions",
    },
    MenuNode {
        label_id: "Peserta",
        label_en: "Participants",
        path: "/modules/training/participants",
    },
    MenuNode {
        label_id: "Evaluasi",
        label_en: "Evaluation",
        path: "/modules/training/evaluations",
    },
];

const RECRUITMENT_MENU: &[MenuNode] = &[
    MenuNode {
        label_id: "Dasbor Rekrutmen",
        label_en: "Recruitment Dashboard",
        path: "/modules/recruitment",
    },
    MenuNode {
        label_id: "Permintaan Staf",
        label_en: "Staff Requests",
        path: "/modules/recruitment/staff-requests",
    },
    MenuNode {
        label_id: "Lowongan",
        label_en: "Vacancies",
        path: "/modules/recruitment/vacancies",
    },
    MenuNode {
        label_id: "Kandidat",
        label_en: "Candidates",
        path: "/modules/recruitment/candidates",
    },
    MenuNode {
        label_id: "Wawancara",
        label_en: "Interviews",
        path: "/modules/recruitment/interviews",
    },
    MenuNode {
        label_id: "Penawaran",
        label_en: "Offers",
        path: "/modules/recruitment/offers",
    },
];

const NOTIFICATION_MENU: &[MenuNode] = &[
    MenuNode {
        label_id: "Dasbor Notifikasi",
        label_en: "Notification Dashboard",
        path: "/modules/notification",
    },
    MenuNode {
        label_id: "Template",
        label_en: "Templates",
        path: "/modules/notification/templates",
    },
    MenuNode {
        label_id: "Outbox",
        label_en: "Outbox",
        path: "/modules/notification/outbox",
    },
    MenuNode {
        label_id: "Pengumuman",
        label_en: "Announcements",
        path: "/modules/notification/announcements",
    },
    MenuNode {
        label_id: "Jadwal",
        label_en: "Schedules",
        path: "/modules/notification/schedules",
    },
];

const TABLE_MENU: &[MenuNode] = &[
    MenuNode {
        label_id: "Dasbor Master",
        label_en: "Master Dashboard",
        path: "/modules/table",
    },
    MenuNode {
        label_id: "Bank",
        label_en: "Banks",
        path: "/modules/table/banks",
    },
    MenuNode {
        label_id: "Mata Uang",
        label_en: "Currencies",
        path: "/modules/table/currencies",
    },
    MenuNode {
        label_id: "Jenis Kelamin",
        label_en: "Genders",
        path: "/modules/table/genders",
    },
    MenuNode {
        label_id: "Pendidikan",
        label_en: "Educations",
        path: "/modules/table/educations",
    },
    MenuNode {
        label_id: "Jenis Cuti",
        label_en: "Leave Types",
        path: "/modules/table/leave-types",
    },
    MenuNode {
        label_id: "Shift",
        label_en: "Shifts",
        path: "/modules/table/shifts",
    },
    MenuNode {
        label_id: "Komponen Gaji",
        label_en: "Salary Components",
        path: "/modules/table/salary-components",
    },
    MenuNode {
        label_id: "Jenis Dokumen",
        label_en: "Document Types",
        path: "/modules/table/document-types",
    },
];

const ADMIN_MENU: &[MenuNode] = &[
    MenuNode {
        label_id: "Dasbor Admin",
        label_en: "Admin Dashboard",
        path: "/modules/admin",
    },
    MenuNode {
        label_id: "Pengguna",
        label_en: "Users",
        path: "/modules/admin/users",
    },
    MenuNode {
        label_id: "Role",
        label_en: "Roles",
        path: "/modules/admin/roles",
    },
    MenuNode {
        label_id: "Permission",
        label_en: "Permissions",
        path: "/modules/admin/permissions",
    },
    MenuNode {
        label_id: "Akses Menu",
        label_en: "Menu Access",
        path: "/modules/admin/menu-access",
    },
    MenuNode {
        label_id: "Konfigurasi Approval",
        label_en: "Approval Config",
        path: "/modules/admin/approval-config",
    },
    MenuNode {
        label_id: "Data Scope",
        label_en: "Data Scope",
        path: "/modules/admin/data-scope",
    },
    MenuNode {
        label_id: "Audit Log",
        label_en: "Audit Log",
        path: "/audit",
    },
];

const MAINTENANCE_MENU: &[MenuNode] = &[
    MenuNode {
        label_id: "Dasbor Maintenance",
        label_en: "Maintenance Dashboard",
        path: "/modules/maintenance",
    },
    MenuNode {
        label_id: "Backup",
        label_en: "Backup",
        path: "/modules/maintenance/backup",
    },
    MenuNode {
        label_id: "Restore",
        label_en: "Restore",
        path: "/modules/maintenance/restore",
    },
    MenuNode {
        label_id: "Job Terjadwal",
        label_en: "Scheduled Jobs",
        path: "/modules/maintenance/jobs",
    },
    MenuNode {
        label_id: "Kesehatan Tabel",
        label_en: "Table Health",
        path: "/modules/maintenance/health",
    },
];

const EQUIPMENT_MENU: &[MenuNode] = &[
    MenuNode {
        label_id: "Dasbor Aset",
        label_en: "Equipment Dashboard",
        path: "/modules/equipment",
    },
    MenuNode {
        label_id: "Daftar Aset",
        label_en: "Equipment Items",
        path: "/modules/equipment/items",
    },
    MenuNode {
        label_id: "Permintaan",
        label_en: "Requests",
        path: "/modules/equipment/requests",
    },
    MenuNode {
        label_id: "Peminjaman",
        label_en: "Assignments",
        path: "/modules/equipment/assignments",
    },
    MenuNode {
        label_id: "Perawatan",
        label_en: "Maintenance",
        path: "/modules/equipment/maintenance",
    },
];

pub const MODULES: &[ModuleDef] = &[
    ModuleDef {
        key: "employee",
        label_id: "Karyawan",
        label_en: "Employee",
        home: "/dashboard",
        nodes: EMPLOYEE_MENU,
    },
    ModuleDef {
        key: "organization",
        label_id: "Organisasi",
        label_en: "Organization",
        home: "/organization",
        nodes: ORGANIZATION_MENU,
    },
    ModuleDef {
        key: "attendance",
        label_id: "Kehadiran",
        label_en: "Attendance",
        home: "/attendance",
        nodes: ATTENDANCE_MENU,
    },
    ModuleDef {
        key: "payroll",
        label_id: "Payroll",
        label_en: "Payroll",
        home: "/modules/payroll",
        nodes: PAYROLL_MENU,
    },
    ModuleDef {
        key: "phk",
        label_id: "PHK",
        label_en: "Termination",
        home: "/modules/phk",
        nodes: PHK_MENU,
    },
    ModuleDef {
        key: "benefit",
        label_id: "Benefit",
        label_en: "Benefit",
        home: "/modules/benefit",
        nodes: BENEFIT_MENU,
    },
    ModuleDef {
        key: "reimburse",
        label_id: "Reimburse",
        label_en: "Reimburse",
        home: "/modules/reimburse",
        nodes: REIMBURSE_MENU,
    },
    ModuleDef {
        key: "appraisal",
        label_id: "Penilaian",
        label_en: "Appraisal",
        home: "/modules/appraisal",
        nodes: APPRAISAL_MENU,
    },
    ModuleDef {
        key: "training",
        label_id: "Training",
        label_en: "Training",
        home: "/modules/training",
        nodes: TRAINING_MENU,
    },
    ModuleDef {
        key: "recruitment",
        label_id: "Rekrutmen",
        label_en: "Recruitment",
        home: "/modules/recruitment",
        nodes: RECRUITMENT_MENU,
    },
    ModuleDef {
        key: "notification",
        label_id: "Notifikasi",
        label_en: "Notification",
        home: "/modules/notification",
        nodes: NOTIFICATION_MENU,
    },
    ModuleDef {
        key: "table",
        label_id: "Table",
        label_en: "Table",
        home: "/modules/table",
        nodes: TABLE_MENU,
    },
    ModuleDef {
        key: "admin",
        label_id: "Admin",
        label_en: "Admin",
        home: "/modules/admin",
        nodes: ADMIN_MENU,
    },
    ModuleDef {
        key: "maintenance",
        label_id: "Maintenance",
        label_en: "Maintenance",
        home: "/modules/maintenance",
        nodes: MAINTENANCE_MENU,
    },
    ModuleDef {
        key: "equipment",
        label_id: "Equipment",
        label_en: "Equipment",
        home: "/modules/equipment",
        nodes: EQUIPMENT_MENU,
    },
];

#[derive(Debug, Clone)]
pub struct ModuleLink {
    pub label: String,
    pub path: String,
    pub active: bool,
}

#[derive(Debug, Clone)]
pub struct SubmenuLink {
    pub label: String,
    pub path: String,
    pub active: bool,
}

pub fn active_key(path: &str) -> &'static str {
    if path == "/dashboard" || path.starts_with("/employees") || path.starts_with("/employee") {
        return "employee";
    }
    if path.starts_with("/organization") {
        return "organization";
    }
    if path.starts_with("/attendance")
        || path.starts_with("/leave")
        || path.starts_with("/approvals")
    {
        return "attendance";
    }
    if path.starts_with("/audit") {
        return "admin";
    }
    if let Some(rest) = path.strip_prefix("/modules/") {
        let key = rest.split('/').next().unwrap_or("employee");
        if MODULES.iter().any(|module| module.key == key) {
            return MODULES
                .iter()
                .find(|module| module.key == key)
                .map(|module| module.key)
                .unwrap_or("employee");
        }
    }
    "employee"
}

pub fn module_by_key(key: &str) -> &'static ModuleDef {
    MODULES
        .iter()
        .find(|module| module.key == key)
        .unwrap_or(&MODULES[0])
}

pub fn module_links(i18n: &I18n, active: &str, role: Role) -> Vec<ModuleLink> {
    MODULES
        .iter()
        .filter(|module| can_access(role, module.key))
        .map(|module| ModuleLink {
            label: if i18n.is_id() {
                module.label_id.to_string()
            } else {
                module.label_en.to_string()
            },
            path: module.home.to_string(),
            active: module.key == active,
        })
        .collect()
}

pub fn can_access(role: Role, key: &str) -> bool {
    match role {
        Role::HrAdmin => true,
        Role::Manager => !matches!(
            key,
            "payroll" | "phk" | "table" | "admin" | "maintenance" | "equipment"
        ),
        Role::Employee => matches!(key, "employee" | "attendance" | "notification" | "training"),
    }
}

pub fn submenu_links(i18n: &I18n, key: &str, current: &str) -> Vec<SubmenuLink> {
    let module = module_by_key(key);
    module
        .nodes
        .iter()
        .map(|node| SubmenuLink {
            label: if i18n.is_id() {
                node.label_id.to_string()
            } else {
                node.label_en.to_string()
            },
            path: node.path.to_string(),
            active: is_active(node.path, current),
        })
        .collect()
}

pub fn module_title(i18n: &I18n, key: &str) -> String {
    let module = module_by_key(key);
    if i18n.is_id() {
        module.label_id.to_string()
    } else {
        module.label_en.to_string()
    }
}

pub fn module_subtitle(i18n: &I18n, key: &str) -> String {
    let id = match key {
        "employee" => "Data induk, kontrak, dan riwayat karyawan",
        "organization" => "Struktur perusahaan, unit kerja, dan lokasi",
        "attendance" => "Absensi, cuti, izin, lembur, dan koreksi",
        "payroll" => "Komponen gaji, proses payroll, pajak, dan slip",
        "phk" => "Pengajuan, perhitungan, dan dokumen PHK",
        "benefit" => "Pinjaman, reimburse, dan fasilitas karyawan",
        "reimburse" => "Pengajuan dan pembayaran reimburse",
        "appraisal" => "Periode, indikator, dan penilaian kinerja",
        "training" => "Program, sesi, peserta, dan evaluasi",
        "recruitment" => "Permintaan staf, lowongan, dan seleksi",
        "notification" => "Template, outbox, dan pengumuman",
        "table" => "Pusat data master seluruh modul",
        "admin" => "Pengguna, role, akses, dan audit",
        "maintenance" => "Backup, restore, dan kesehatan sistem",
        "equipment" => "Aset, peminjaman, dan perawatan",
        _ => "Modul Alfa HRIS",
    };
    let en = match key {
        "employee" => "Employee master data, contracts, and history",
        "organization" => "Company structure, units, and locations",
        "attendance" => "Attendance, leave, permits, overtime, corrections",
        "payroll" => "Salary components, payroll runs, tax, payslips",
        "phk" => "Termination requests, calculations, documents",
        "benefit" => "Loans, reimbursements, employee benefits",
        "reimburse" => "Reimbursement requests and payments",
        "appraisal" => "Periods, indicators, and performance reviews",
        "training" => "Programs, sessions, participants, evaluation",
        "recruitment" => "Staff requests, vacancies, and selection",
        "notification" => "Templates, outbox, and announcements",
        "table" => "Central master data for every module",
        "admin" => "Users, roles, access, and audit",
        "maintenance" => "Backup, restore, and system health",
        "equipment" => "Assets, assignments, and maintenance",
        _ => "Alfa HRIS module",
    };
    if i18n.is_id() { id } else { en }.to_string()
}

fn is_active(node_path: &str, current: &str) -> bool {
    current == node_path
        || (node_path.len() > 1
            && current.starts_with(node_path)
            && current.as_bytes().get(node_path.len()) == Some(&b'/'))
}
