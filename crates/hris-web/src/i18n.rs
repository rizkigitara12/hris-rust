//! Kamus dwibahasa. `id` adalah sumber kebenaran; `en` wajib lengkap.
//! Tidak ada teks UI yang ditulis langsung di template.

use chrono::NaiveDate;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    Id,
    En,
}

impl Lang {
    pub fn parse(value: &str) -> Self {
        match value {
            "en" => Self::En,
            _ => Self::Id,
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Self::Id => "id",
            Self::En => "en",
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct I18n {
    pub lang: Lang,
}

impl I18n {
    pub fn new(lang: Lang) -> Self {
        Self { lang }
    }
    pub fn is_id(&self) -> bool {
        self.lang == Lang::Id
    }

    pub fn t(&self, key: &str) -> &'static str {
        tr(self.lang, key)
    }

    /// Label status karyawan.
    pub fn employee_status(&self, status: &str) -> String {
        match status {
            "active" => self.t("emp.status_active").to_string(),
            "inactive" => self.t("emp.status_inactive").to_string(),
            "terminated" => self.t("emp.status_terminated").to_string(),
            _ => status.to_string(),
        }
    }

    /// Label status cuti/kehadiran.
    pub fn status(&self, status: &str) -> String {
        match status {
            "pending" => self.t("status.pending").to_string(),
            "approved" => self.t("status.approved").to_string(),
            "rejected" => self.t("status.rejected").to_string(),
            "cancelled" => self.t("status.cancelled").to_string(),
            "present" => self.t("status.present").to_string(),
            "late" => self.t("status.late").to_string(),
            "absent" => self.t("status.absent").to_string(),
            "on_leave" => self.t("status.on_leave").to_string(),
            _ => status.to_string(),
        }
    }

    pub fn role(&self, role: &str) -> String {
        match role {
            "hr_admin" => self.t("role.hr_admin").to_string(),
            "manager" => self.t("role.manager").to_string(),
            "employee" => self.t("role.employee").to_string(),
            _ => role.to_string(),
        }
    }

    pub fn employment(&self, value: &str) -> String {
        match value {
            "permanent" => self.t("emp.perm").to_string(),
            "contract" => self.t("emp.contract").to_string(),
            "intern" => self.t("emp.intern").to_string(),
            _ => value.to_string(),
        }
    }

    pub fn action(&self, action: &str) -> String {
        match action {
            "create" => self.t("audit.action.create").to_string(),
            "update" => self.t("audit.action.update").to_string(),
            "delete" => self.t("audit.action.delete").to_string(),
            "clock_in" => self.t("audit.action.clock_in").to_string(),
            "clock_out" => self.t("audit.action.clock_out").to_string(),
            "leave_request" => self.t("audit.action.leave_request").to_string(),
            "leave_approve" => self.t("audit.action.leave_approve").to_string(),
            "leave_reject" => self.t("audit.action.leave_reject").to_string(),
            "leave_cancel" => self.t("audit.action.leave_cancel").to_string(),
            "seed" => self.t("audit.action.seed").to_string(),
            "login" => self.t("audit.action.login").to_string(),
            "config" => self.t("audit.action.config").to_string(),
            _ => action.to_string(),
        }
    }

    pub fn entity(&self, entity: &str) -> String {
        match entity {
            "employee" => self.t("audit.entity.employee").to_string(),
            "attendance" => self.t("audit.entity.attendance").to_string(),
            "leave" => self.t("audit.entity.leave").to_string(),
            "system" => self.t("audit.entity.system").to_string(),
            "user" => self.t("audit.entity.user").to_string(),
            _ => entity.to_string(),
        }
    }

    pub fn source(&self, source: &str) -> String {
        match source {
            "web" => self.t("att.source.web").to_string(),
            "seed" => self.t("att.source.seed").to_string(),
            "mobile" => self.t("att.source.mobile").to_string(),
            _ => source.to_string(),
        }
    }

    /// Pesan flash dari kode query string (aman: hanya kode yang dikenal).
    pub fn flash(&self, code: &str) -> Option<String> {
        let key = match code {
            "employee_created" => "flash.employee_created",
            "employee_updated" => "flash.employee_updated",
            "employee_deleted" => "flash.employee_deleted",
            "clock_in_ok" => "flash.clock_in_ok",
            "clock_out_ok" => "flash.clock_out_ok",
            "already_in" => "flash.already_in",
            "not_clocked_in" => "flash.not_clocked_in",
            "already_out" => "flash.already_out",
            "leave_created" => "flash.leave_created",
            "leave_cancelled" => "flash.leave_cancelled",
            "leave_approved" => "flash.leave_approved",
            "leave_rejected" => "flash.leave_rejected",
            "insufficient_balance" => "flash.insufficient_balance",
            "invalid_date" => "flash.invalid_date",
            "invalid_range" => "flash.invalid_range",
            "reason_short" => "flash.reason_short",
            "cannot_delete_self" => "flash.cannot_delete_self",
            "email_exists" => "flash.email_exists",
            "forbidden" => "flash.forbidden",
            "not_found" => "flash.not_found",
            _ => return None,
        };
        Some(self.t(key).to_string())
    }

    pub fn date(&self, ymd: &str) -> String {
        let parsed = NaiveDate::parse_from_str(ymd, "%Y-%m-%d");
        match parsed {
            Ok(date) => {
                let months = if self.is_id() {
                    [
                        "Jan", "Feb", "Mar", "Apr", "Mei", "Jun", "Jul", "Agu", "Sep", "Okt",
                        "Nov", "Des",
                    ]
                } else {
                    [
                        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct",
                        "Nov", "Dec",
                    ]
                };
                let month = months[(date.month0() as usize).min(11)];
                format!("{:02} {} {}", date.day(), month, date.year())
            }
            Err(_) => ymd.to_string(),
        }
    }

    pub fn date_long(&self, ymd: &str) -> String {
        let parsed = NaiveDate::parse_from_str(ymd, "%Y-%m-%d");
        match parsed {
            Ok(date) => {
                let days = if self.is_id() {
                    [
                        "Senin", "Selasa", "Rabu", "Kamis", "Jumat", "Sabtu", "Minggu",
                    ]
                } else {
                    [
                        "Monday",
                        "Tuesday",
                        "Wednesday",
                        "Thursday",
                        "Friday",
                        "Saturday",
                        "Sunday",
                    ]
                };
                let day = days[date.weekday().num_days_from_monday() as usize];
                format!("{day}, {}", self.date(ymd))
            }
            Err(_) => ymd.to_string(),
        }
    }

    pub fn datetime(&self, value: &str) -> String {
        match value.split_once(' ') {
            Some((date, time)) => format!("{} · {}", self.date(date), &time[..5.min(time.len())]),
            None => self.date(value),
        }
    }

    pub fn month_label(&self, ymd: &str) -> String {
        let months = if self.is_id() {
            [
                "Januari",
                "Februari",
                "Maret",
                "April",
                "Mei",
                "Juni",
                "Juli",
                "Agustus",
                "September",
                "Oktober",
                "November",
                "Desember",
            ]
        } else {
            [
                "January",
                "February",
                "March",
                "April",
                "May",
                "June",
                "July",
                "August",
                "September",
                "October",
                "November",
                "December",
            ]
        };
        match NaiveDate::parse_from_str(ymd, "%Y-%m-%d")
            .or_else(|_| NaiveDate::parse_from_str(&format!("{ymd}-01"), "%Y-%m-%d"))
        {
            Ok(date) => format!(
                "{} {}",
                months[(date.month0() as usize).min(11)],
                date.year()
            ),
            Err(_) => ymd.to_string(),
        }
    }
}

use chrono::Datelike;

fn tr(lang: Lang, key: &str) -> &'static str {
    match lang {
        Lang::Id => id(key),
        Lang::En => en(key),
    }
}

fn id(key: &str) -> &'static str {
    match key {
        "app.name" => "Alfa HRIS",
        "app.tagline" => "Human Capital Platform",
        "app.version" => "2.0",
        "common.save" => "Simpan",
        "common.cancel" => "Batal",
        "common.edit" => "Ubah",
        "common.delete" => "Hapus",
        "common.search" => "Cari",
        "common.reset" => "Reset",
        "common.filter" => "Filter",
        "common.all" => "Semua",
        "common.actions" => "Aksi",
        "common.back" => "Kembali",
        "common.confirm" => "Konfirmasi",
        "common.yes" => "Ya",
        "common.no" => "Tidak",
        "common.none" => "—",
        "common.logout" => "Keluar",
        "common.language" => "Bahasa",
        "common.welcome" => "Selamat datang",
        "common.today" => "Hari ini",
        "common.status" => "Status",
        "common.active" => "Aktif",
        "common.view" => "Lihat",
        "common.create" => "Tambah",
        "common.from" => "Dari",
        "common.to" => "Sampai",
        "common.days" => "hari",
        "common.reason" => "Alasan",
        "common.employee" => "Karyawan",
        "common.department" => "Departemen",
        "common.position" => "Jabatan",
        "common.role" => "Peran",
        "common.email" => "Email",
        "common.phone" => "Telepon",
        "common.join_date" => "Tanggal masuk",
        "common.supervisor" => "Atasan",
        "common.employee_no" => "NIK Karyawan",
        "common.employment_type" => "Jenis kontrak",
        "common.present" => "Hadir",
        "common.late" => "Terlambat",
        "common.absent" => "Tidak hadir",
        "common.on_leave" => "Cuti",
        "common.clock_in" => "Masuk",
        "common.clock_out" => "Pulang",
        "common.not_clocked" => "Belum absen",
        "common.balance" => "Saldo",
        "common.used" => "Terpakai",
        "common.remaining" => "Sisa",
        "common.pending" => "Menunggu",
        "common.approved" => "Disetujui",
        "common.rejected" => "Ditolak",
        "common.cancelled" => "Dibatalkan",
        "common.request" => "Ajukan",
        "common.approve" => "Setujui",
        "common.reject" => "Tolak",
        "common.audit" => "Audit",
        "common.dashboard" => "Dasbor",
        "common.total" => "Total",
        "common.this_month" => "Bulan ini",
        "common.no_data" => "Belum ada data",
        "common.optional" => "opsional",
        "common.required" => "wajib",
        "common.menu" => "Menu",
        "common.export" => "Ekspor",
        "common.notes" => "Catatan",
        "common.edit_profile" => "Profil",
        "nav.dashboard" => "Dasbor",
        "nav.employees" => "Karyawan",
        "nav.attendance" => "Kehadiran",
        "nav.leave" => "Cuti & Izin",
        "nav.approvals" => "Persetujuan",
        "nav.audit" => "Audit Log",
        "nav.master" => "Master Data",
        "auth.title" => "Masuk ke ruang kerja",
        "auth.subtitle" => "Kelola tim, kehadiran, dan cuti dalam satu tempat.",
        "auth.email" => "Email kerja",
        "auth.password" => "Kata sandi",
        "auth.sign_in" => "Masuk",
        "auth.invalid" => "Email atau kata sandi tidak sesuai.",
        "auth.rate_limited" => "Terlalu banyak percobaan. Coba lagi dalam beberapa menit.",
        "auth.demo_title" => "Akun demo",
        "auth.demo_hint" => "Gunakan salah satu akun di bawah untuk mencoba peran berbeda.",
        "auth.session_expired" => "Sesi berakhir, silakan masuk kembali.",
        "auth.secure_note" => "Sesi HttpOnly · CSRF protection · Audit trail",
        "auth.feature_1" => "Data karyawan dan kontrak yang rapi",
        "auth.feature_2" => "Absensi harian dengan jejak audit",
        "auth.feature_3" => "Cuti, saldo, dan persetujuan berjenjang",
        "role.hr_admin" => "HR Admin",
        "role.manager" => "Manager",
        "role.employee" => "Karyawan",
        "dash.greeting" => "Halo",
        "dash.subtitle" => "Ringkasan tim dan aktivitas hari ini.",
        "dash.total_employees" => "Karyawan aktif",
        "dash.present_today" => "Hadir hari ini",
        "dash.pending_leave" => "Cuti menunggu",
        "dash.active_contracts" => "Kontrak aktif",
        "dash.recent_team" => "Tim terbaru",
        "dash.view_all" => "Lihat semua",
        "dash.today_attendance" => "Absensi hari ini",
        "dash.clock_hint" => "Catat kehadiran Anda sebelum memulai hari.",
        "dash.clock_in_success" => "Absen masuk tercatat.",
        "dash.clock_out_success" => "Absen pulang tercatat.",
        "dash.already_in" => "Anda sudah absen masuk hari ini.",
        "dash.not_in" => "Absen masuk belum tercatat.",
        "dash.activity" => "Aktivitas terbaru",
        "dash.pending_approvals" => "Menunggu persetujuan",
        "dash.no_pending" => "Tidak ada pengajuan menunggu.",
        "dash.balance" => "Saldo cuti",
        "dash.remaining_days" => "hari tersisa",
        "dash.quick_leave" => "Ajukan cuti",
        "dash.shift_start" => "Shift 08:00",
        "dash.late" => "Terlambat",
        "dash.on_time" => "Tepat waktu",
        "dash.working_hours" => "Jam kerja",
        "dash.team_subtitle" => "Tiga peran inti pengembangan produk.",
        "dash.personnel_info" => "Informasi Personalia",
        "dash.attendance_panel" => "Kehadiran",
        "dash.pending_requests" => "Pengajuan Menunggu",
        "dash.employee_alerts" => "Peringatan Karyawan",
        "dash.company" => "Perusahaan",
        "dash.division" => "Divisi",
        "dash.photo" => "FOTO",
        "dash.example_profile" => "Contoh profil",
        "dash.leave_info" => "Informasi Cuti",
        "dash.absent" => "Tidak Hadir",
        "dash.record_missing" => "Data Tidak Ditemukan",
        "dash.total_hours" => "Total Jam Kerja",
        "dash.working_days" => "hari kerja",
        "dash.contract_ending" => "Kontrak akan/sudah berakhir",
        "dash.birthday" => "Ulang tahun (7 hari ke depan)",
        "dash.pension" => "Pensiun (usia 56 tahun)",
        "dash.ess_pending" => "Data ESS menunggu",
        "dash.not_clocked_today" => "Belum absen hari ini",
        "dash.total_pending" => "Total pengajuan",
        "dash.req_out_office" => "Izin Keluar",
        "dash.req_early_out" => "Pulang Cepat",
        "dash.req_late_permit" => "Izin Terlambat",
        "dash.req_overtime" => "Lembur",
        "dash.req_bonus_leave" => "Bonus Cuti",
        "dash.req_loan" => "Pinjaman",
        "dash.req_reimburse" => "Reimburse",
        "dash.req_correction" => "Koreksi Absensi",
        "dash.period" => "Periode",
        "dash.hr_control" => "Kontrol HR",
        "dash.hr_control_sub" => "Pusat kendali data karyawan dan persetujuan.",
        "emp.title" => "Karyawan",
        "emp.subtitle" => "Data induk karyawan, kontrak, dan atasan langsung.",
        "emp.add" => "Tambah karyawan",
        "emp.search_placeholder" => "Cari nama, NIK, atau email…",
        "emp.filter_department" => "Departemen",
        "emp.all_departments" => "Semua departemen",
        "emp.all_status" => "Semua status",
        "emp.new_title" => "Karyawan baru",
        "emp.new_subtitle" => "Lengkapi data induk. Email akan menjadi akun login.",
        "emp.edit_title" => "Ubah karyawan",
        "emp.edit_subtitle" => "Perubahan tercatat di audit log.",
        "emp.detail_title" => "Detail karyawan",
        "emp.personal" => "Data pribadi",
        "emp.employment" => "Data kepegawaian",
        "emp.no" => "NIK",
        "emp.created" => "Karyawan baru ditambahkan.",
        "emp.updated" => "Data karyawan diperbarui.",
        "emp.deleted" => "Karyawan dihapus (soft delete).",
        "emp.not_found" => "Karyawan tidak ditemukan.",
        "emp.empty" => "Tidak ada karyawan yang cocok dengan filter.",
        "emp.confirm_delete" => "Hapus karyawan ini? Data tetap tersimpan untuk audit.",
        "emp.delete_hint" => "Soft delete: riwayat tetap utuh.",
        "emp.supervisor_none" => "Tidak ada atasan",
        "emp.subordinates" => "Bawahan langsung",
        "emp.no_subordinates" => "Tidak ada bawahan langsung.",
        "emp.status_active" => "Aktif",
        "emp.status_inactive" => "Nonaktif",
        "emp.status_terminated" => "Berhenti",
        "emp.perm" => "PKWTT / Tetap",
        "emp.contract" => "PKWT / Kontrak",
        "emp.intern" => "Magang",
        "emp.recent_activity" => "Riwayat perubahan",
        "emp.leave_balance" => "Saldo cuti",
        "emp.this_month" => "Bulan ini",
        "emp.present_days" => "Hari hadir",
        "emp.late_days" => "Terlambat",
        "emp.leave_days" => "Hari cuti",
        "emp.login_account" => "Akun login",
        "emp.no_login" => "Belum memiliki akun login.",
        "att.title" => "Kehadiran",
        "att.subtitle" => "Catat absen masuk dan pulang, lihat rekap bulan ini.",
        "att.today" => "Absensi hari ini",
        "att.history" => "Riwayat kehadiran",
        "att.date" => "Tanggal",
        "att.in" => "Masuk",
        "att.out" => "Pulang",
        "att.empty" => "Belum ada catatan kehadiran bulan ini.",
        "att.summary" => "Rekap bulan ini",
        "att.clocked_at" => "Tercatat pukul",
        "att.not_yet" => "Belum tercatat",
        "att.weekend" => "Akhir pekan — absensi tetap dapat dicatat.",
        "att.live" => "Waktu server",
        "att.office_note" => {
            "Absensi web dicatat dari perangkat Anda. Validasi radius tersedia untuk aplikasi mobile."
        }
        "att.source.web" => "Web",
        "att.source.seed" => "Data demo",
        "att.source.mobile" => "Mobile",
        "leave.title" => "Cuti & Izin",
        "leave.subtitle" => "Saldo, pengajuan, dan persetujuan dalam satu alur.",
        "leave.new" => "Ajukan cuti",
        "leave.new_title" => "Pengajuan cuti",
        "leave.new_subtitle" => "Hari kerja dihitung otomatis (Senin–Jumat).",
        "leave.my_requests" => "Pengajuan saya",
        "leave.balance" => "Saldo cuti",
        "leave.type" => "Jenis",
        "leave.start" => "Tanggal mulai",
        "leave.end" => "Tanggal selesai",
        "leave.days" => "Hari kerja",
        "leave.reason" => "Alasan",
        "leave.subject" => "Ringkasan pengajuan",
        "leave.submit" => "Kirim pengajuan",
        "leave.submitted" => "Pengajuan cuti terkirim.",
        "leave.insufficient" => "Saldo cuti tidak mencukupi.",
        "leave.invalid_range" => "Rentang tanggal tidak valid.",
        "leave.reason_short" => "Alasan minimal 5 karakter.",
        "leave.no_balance" => "Saldo belum tersedia untuk tahun ini.",
        "leave.no_requests" => "Belum ada pengajuan cuti.",
        "leave.cancel" => "Batalkan",
        "leave.cancelled" => "Pengajuan dibatalkan.",
        "leave.cannot_cancel" => "Pengajuan ini tidak dapat dibatalkan.",
        "leave.approvals" => "Persetujuan cuti",
        "leave.approvals_subtitle" => "Pengajuan dari anggota tim yang menunggu keputusan.",
        "leave.approve" => "Setujui",
        "leave.reject" => "Tolak",
        "leave.approved_msg" => "Pengajuan disetujui.",
        "leave.rejected_msg" => "Pengajuan ditolak.",
        "leave.no_pending" => "Tidak ada pengajuan yang menunggu.",
        "leave.pending_hint" => "Keputusan tercatat di audit log dan mengubah saldo karyawan.",
        "leave.requested_by" => "Diajukan oleh",
        "leave.created" => "Diajukan",
        "leave.decided_by" => "Diputuskan oleh",
        "leave.remaining_days" => "Sisa",
        "leave.used_of" => "terpakai dari",
        "leave.quota" => "Kuota",
        "leave.cancel_confirm" => "Batalkan pengajuan ini?",
        "leave.weekend_hint" => "Akhir pekan tidak dihitung sebagai hari cuti.",
        "audit.title" => "Audit Log",
        "audit.subtitle" => "Jejak perubahan data sensitif dan aktivitas pengguna.",
        "audit.time" => "Waktu",
        "audit.actor" => "Pelaku",
        "audit.action" => "Aksi",
        "audit.entity" => "Entitas",
        "audit.detail" => "Detail",
        "audit.empty" => "Belum ada aktivitas tercatat.",
        "audit.hr_only" => "Hanya HR Admin yang dapat melihat audit log.",
        "audit.action.create" => "Tambah",
        "audit.action.update" => "Ubah",
        "audit.action.delete" => "Hapus",
        "audit.action.clock_in" => "Absen masuk",
        "audit.action.clock_out" => "Absen pulang",
        "audit.action.leave_request" => "Ajukan cuti",
        "audit.action.leave_approve" => "Setujui cuti",
        "audit.action.leave_reject" => "Tolak cuti",
        "audit.action.leave_cancel" => "Batalkan cuti",
        "audit.action.seed" => "Seed data",
        "audit.action.login" => "Login",
        "audit.action.config" => "Konfigurasi",
        "audit.entity.employee" => "Karyawan",
        "audit.entity.attendance" => "Kehadiran",
        "audit.entity.leave" => "Cuti",
        "audit.entity.system" => "Sistem",
        "audit.entity.user" => "Pengguna",
        "status.present" => "Hadir",
        "status.late" => "Terlambat",
        "status.absent" => "Tidak hadir",
        "status.on_leave" => "Cuti",
        "status.pending" => "Menunggu",
        "status.approved" => "Disetujui",
        "status.rejected" => "Ditolak",
        "status.cancelled" => "Dibatalkan",
        "flash.employee_created" => "Karyawan baru berhasil ditambahkan.",
        "flash.employee_updated" => "Data karyawan berhasil diperbarui.",
        "flash.employee_deleted" => "Karyawan berhasil dihapus.",
        "flash.clock_in_ok" => "Absen masuk tercatat.",
        "flash.clock_out_ok" => "Absen pulang tercatat.",
        "flash.already_in" => "Anda sudah absen masuk hari ini.",
        "flash.not_clocked_in" => "Absen masuk belum tercatat.",
        "flash.already_out" => "Anda sudah absen pulang hari ini.",
        "flash.leave_created" => "Pengajuan cuti berhasil dikirim.",
        "flash.leave_cancelled" => "Pengajuan cuti dibatalkan.",
        "flash.leave_approved" => "Pengajuan cuti disetujui.",
        "flash.leave_rejected" => "Pengajuan cuti ditolak.",
        "flash.insufficient_balance" => "Saldo cuti tidak mencukupi.",
        "flash.invalid_date" => "Format tanggal tidak valid.",
        "flash.invalid_range" => "Rentang tanggal tidak valid.",
        "flash.reason_short" => "Alasan minimal 5 karakter.",
        "flash.cannot_delete_self" => "Anda tidak dapat menghapus akun sendiri.",
        "flash.email_exists" => "Email sudah dipakai karyawan lain.",
        "flash.forbidden" => "Anda tidak memiliki izin untuk aksi ini.",
        "flash.not_found" => "Data tidak ditemukan.",
        "flash.name_required" => "Nama lengkap minimal 3 karakter.",
        "flash.invalid_email" => "Format email tidak valid.",
        "flash.invalid_employee_no" => "NIK karyawan tidak valid (contoh: EMP-0001).",
        "flash.invalid_phone" => "Nomor telepon tidak valid.",
        "flash.future_join_date" => "Tanggal masuk tidak boleh di masa depan.",
        "err.403_title" => "Akses ditolak",
        "err.403_body" => "Peran Anda tidak memiliki izin untuk halaman ini.",
        "err.404_title" => "Halaman tidak ditemukan",
        "err.404_body" => "Tautan mungkin sudah berubah atau data telah dihapus.",
        "err.500_title" => "Terjadi kesalahan",
        "err.500_body" => "Permintaan tidak dapat diproses. Silakan coba lagi.",
        "err.back_home" => "Kembali ke dasbor",
        _ => "??",
    }
}

fn en(key: &str) -> &'static str {
    match key {
        "app.name" => "Alfa HRIS",
        "app.tagline" => "Human Capital Platform",
        "app.version" => "2.0",
        "common.save" => "Save",
        "common.cancel" => "Cancel",
        "common.edit" => "Edit",
        "common.delete" => "Delete",
        "common.search" => "Search",
        "common.reset" => "Reset",
        "common.filter" => "Filter",
        "common.all" => "All",
        "common.actions" => "Actions",
        "common.back" => "Back",
        "common.confirm" => "Confirm",
        "common.yes" => "Yes",
        "common.no" => "No",
        "common.none" => "—",
        "common.logout" => "Sign out",
        "common.language" => "Language",
        "common.welcome" => "Welcome",
        "common.today" => "Today",
        "common.status" => "Status",
        "common.active" => "Active",
        "common.view" => "View",
        "common.create" => "Create",
        "common.from" => "From",
        "common.to" => "To",
        "common.days" => "days",
        "common.reason" => "Reason",
        "common.employee" => "Employee",
        "common.department" => "Department",
        "common.position" => "Position",
        "common.role" => "Role",
        "common.email" => "Email",
        "common.phone" => "Phone",
        "common.join_date" => "Join date",
        "common.supervisor" => "Supervisor",
        "common.employee_no" => "Employee ID",
        "common.employment_type" => "Employment type",
        "common.present" => "Present",
        "common.late" => "Late",
        "common.absent" => "Absent",
        "common.on_leave" => "On leave",
        "common.clock_in" => "Clock in",
        "common.clock_out" => "Clock out",
        "common.not_clocked" => "Not clocked",
        "common.balance" => "Balance",
        "common.used" => "Used",
        "common.remaining" => "Remaining",
        "common.pending" => "Pending",
        "common.approved" => "Approved",
        "common.rejected" => "Rejected",
        "common.cancelled" => "Cancelled",
        "common.request" => "Request",
        "common.approve" => "Approve",
        "common.reject" => "Reject",
        "common.audit" => "Audit",
        "common.dashboard" => "Dashboard",
        "common.total" => "Total",
        "common.this_month" => "This month",
        "common.no_data" => "No data yet",
        "common.optional" => "optional",
        "common.required" => "required",
        "common.menu" => "Menu",
        "common.export" => "Export",
        "common.notes" => "Notes",
        "common.edit_profile" => "Profile",
        "nav.dashboard" => "Dashboard",
        "nav.employees" => "Employees",
        "nav.attendance" => "Attendance",
        "nav.leave" => "Leave",
        "nav.approvals" => "Approvals",
        "nav.audit" => "Audit Log",
        "nav.master" => "Master Data",
        "auth.title" => "Sign in to your workspace",
        "auth.subtitle" => "Manage your team, attendance, and leave in one place.",
        "auth.email" => "Work email",
        "auth.password" => "Password",
        "auth.sign_in" => "Sign in",
        "auth.invalid" => "Email or password is incorrect.",
        "auth.rate_limited" => "Too many attempts. Try again in a few minutes.",
        "auth.demo_title" => "Demo accounts",
        "auth.demo_hint" => "Use one of the accounts below to try different roles.",
        "auth.session_expired" => "Session expired, please sign in again.",
        "auth.secure_note" => "HttpOnly session · CSRF protection · Audit trail",
        "auth.feature_1" => "Employee and contract data in order",
        "auth.feature_2" => "Daily attendance with an audit trail",
        "auth.feature_3" => "Leave, balances, and tiered approvals",
        "role.hr_admin" => "HR Admin",
        "role.manager" => "Manager",
        "role.employee" => "Employee",
        "dash.greeting" => "Hello",
        "dash.subtitle" => "Your team and today's activity at a glance.",
        "dash.total_employees" => "Active employees",
        "dash.present_today" => "Present today",
        "dash.pending_leave" => "Pending leave",
        "dash.active_contracts" => "Active contracts",
        "dash.recent_team" => "Recent team",
        "dash.view_all" => "View all",
        "dash.today_attendance" => "Today's attendance",
        "dash.clock_hint" => "Log your attendance before starting the day.",
        "dash.clock_in_success" => "Clock-in recorded.",
        "dash.clock_out_success" => "Clock-out recorded.",
        "dash.already_in" => "You already clocked in today.",
        "dash.not_in" => "Clock-in has not been recorded.",
        "dash.activity" => "Recent activity",
        "dash.pending_approvals" => "Awaiting approval",
        "dash.no_pending" => "No pending requests.",
        "dash.balance" => "Leave balance",
        "dash.remaining_days" => "days left",
        "dash.quick_leave" => "Request leave",
        "dash.shift_start" => "Shift 08:00",
        "dash.late" => "Late",
        "dash.on_time" => "On time",
        "dash.working_hours" => "Working hours",
        "dash.team_subtitle" => "Three core product roles.",
        "dash.personnel_info" => "Personnel Information",
        "dash.attendance_panel" => "Attendance",
        "dash.pending_requests" => "Pending Requests",
        "dash.employee_alerts" => "Employee Alerts",
        "dash.company" => "Company",
        "dash.division" => "Division",
        "dash.photo" => "PHOTO",
        "dash.example_profile" => "Example profile",
        "dash.leave_info" => "Leave Information",
        "dash.absent" => "Absent",
        "dash.record_missing" => "Record Not Found",
        "dash.total_hours" => "Total Working Hours",
        "dash.working_days" => "working days",
        "dash.contract_ending" => "Contracts ending/ended",
        "dash.birthday" => "Birthday (next 7 days)",
        "dash.pension" => "Pension (age 56)",
        "dash.ess_pending" => "ESS data pending",
        "dash.not_clocked_today" => "Not clocked in today",
        "dash.total_pending" => "Total requests",
        "dash.req_out_office" => "Out Office",
        "dash.req_early_out" => "Early Out",
        "dash.req_late_permit" => "Late Permit",
        "dash.req_overtime" => "Overtime",
        "dash.req_bonus_leave" => "Bonus Leave",
        "dash.req_loan" => "Loan",
        "dash.req_reimburse" => "Reimburse",
        "dash.req_correction" => "Attendance Correction",
        "dash.period" => "Period",
        "dash.hr_control" => "HR control",
        "dash.hr_control_sub" => "Command center for people data and approvals.",
        "emp.title" => "Employees",
        "emp.subtitle" => "Master data, contracts, and direct supervisors.",
        "emp.add" => "Add employee",
        "emp.search_placeholder" => "Search name, ID, or email…",
        "emp.filter_department" => "Department",
        "emp.all_departments" => "All departments",
        "emp.all_status" => "All statuses",
        "emp.new_title" => "New employee",
        "emp.new_subtitle" => "Complete the master data. Email becomes the login account.",
        "emp.edit_title" => "Edit employee",
        "emp.edit_subtitle" => "Changes are recorded in the audit log.",
        "emp.detail_title" => "Employee detail",
        "emp.personal" => "Personal data",
        "emp.employment" => "Employment data",
        "emp.no" => "Employee ID",
        "emp.created" => "Employee added.",
        "emp.updated" => "Employee updated.",
        "emp.deleted" => "Employee deleted (soft delete).",
        "emp.not_found" => "Employee not found.",
        "emp.empty" => "No employees match the filter.",
        "emp.confirm_delete" => "Delete this employee? The record is retained for audit.",
        "emp.delete_hint" => "Soft delete: history remains intact.",
        "emp.supervisor_none" => "No supervisor",
        "emp.subordinates" => "Direct reports",
        "emp.no_subordinates" => "No direct reports.",
        "emp.status_active" => "Active",
        "emp.status_inactive" => "Inactive",
        "emp.status_terminated" => "Terminated",
        "emp.perm" => "Permanent",
        "emp.contract" => "Contract",
        "emp.intern" => "Intern",
        "emp.recent_activity" => "Change history",
        "emp.leave_balance" => "Leave balance",
        "emp.this_month" => "This month",
        "emp.present_days" => "Days present",
        "emp.late_days" => "Late",
        "emp.leave_days" => "Leave days",
        "emp.login_account" => "Login account",
        "emp.no_login" => "No login account yet.",
        "att.title" => "Attendance",
        "att.subtitle" => "Clock in and out, and review this month's record.",
        "att.today" => "Today's attendance",
        "att.history" => "Attendance history",
        "att.date" => "Date",
        "att.in" => "In",
        "att.out" => "Out",
        "att.empty" => "No attendance records this month.",
        "att.summary" => "This month's summary",
        "att.clocked_at" => "Recorded at",
        "att.not_yet" => "Not recorded",
        "att.weekend" => "Weekend — attendance can still be recorded.",
        "att.live" => "Server time",
        "att.office_note" => {
            "Web attendance is recorded from your device. Radius validation is available in the mobile app."
        }
        "att.source.web" => "Web",
        "att.source.seed" => "Demo data",
        "att.source.mobile" => "Mobile",
        "leave.title" => "Leave",
        "leave.subtitle" => "Balances, requests, and approvals in one flow.",
        "leave.new" => "Request leave",
        "leave.new_title" => "Leave request",
        "leave.new_subtitle" => "Working days are calculated automatically (Mon–Fri).",
        "leave.my_requests" => "My requests",
        "leave.balance" => "Leave balance",
        "leave.type" => "Type",
        "leave.start" => "Start date",
        "leave.end" => "End date",
        "leave.days" => "Working days",
        "leave.reason" => "Reason",
        "leave.subject" => "Request summary",
        "leave.submit" => "Submit request",
        "leave.submitted" => "Leave request submitted.",
        "leave.insufficient" => "Insufficient leave balance.",
        "leave.invalid_range" => "Invalid date range.",
        "leave.reason_short" => "Reason must be at least 5 characters.",
        "leave.no_balance" => "No balance available for this year.",
        "leave.no_requests" => "No leave requests yet.",
        "leave.cancel" => "Cancel",
        "leave.cancelled" => "Request cancelled.",
        "leave.cannot_cancel" => "This request cannot be cancelled.",
        "leave.approvals" => "Leave approvals",
        "leave.approvals_subtitle" => "Requests from your team awaiting a decision.",
        "leave.approve" => "Approve",
        "leave.reject" => "Reject",
        "leave.approved_msg" => "Request approved.",
        "leave.rejected_msg" => "Request rejected.",
        "leave.no_pending" => "No pending requests.",
        "leave.pending_hint" => {
            "Decisions are recorded in the audit log and adjust the employee's balance."
        }
        "leave.requested_by" => "Requested by",
        "leave.created" => "Requested",
        "leave.decided_by" => "Decided by",
        "leave.remaining_days" => "Remaining",
        "leave.used_of" => "used of",
        "leave.quota" => "Quota",
        "leave.cancel_confirm" => "Cancel this request?",
        "leave.weekend_hint" => "Weekends are not counted as leave days.",
        "audit.title" => "Audit Log",
        "audit.subtitle" => "Trail of sensitive data changes and user activity.",
        "audit.time" => "Time",
        "audit.actor" => "Actor",
        "audit.action" => "Action",
        "audit.entity" => "Entity",
        "audit.detail" => "Detail",
        "audit.empty" => "No activity recorded yet.",
        "audit.hr_only" => "Only HR Admin can view the audit log.",
        "audit.action.create" => "Create",
        "audit.action.update" => "Update",
        "audit.action.delete" => "Delete",
        "audit.action.clock_in" => "Clock in",
        "audit.action.clock_out" => "Clock out",
        "audit.action.leave_request" => "Leave request",
        "audit.action.leave_approve" => "Leave approved",
        "audit.action.leave_reject" => "Leave rejected",
        "audit.action.leave_cancel" => "Leave cancelled",
        "audit.action.seed" => "Seed data",
        "audit.action.login" => "Login",
        "audit.action.config" => "Configuration",
        "audit.entity.employee" => "Employee",
        "audit.entity.attendance" => "Attendance",
        "audit.entity.leave" => "Leave",
        "audit.entity.system" => "System",
        "audit.entity.user" => "User",
        "status.present" => "Present",
        "status.late" => "Late",
        "status.absent" => "Absent",
        "status.on_leave" => "On leave",
        "status.pending" => "Pending",
        "status.approved" => "Approved",
        "status.rejected" => "Rejected",
        "status.cancelled" => "Cancelled",
        "flash.employee_created" => "Employee added successfully.",
        "flash.employee_updated" => "Employee updated successfully.",
        "flash.employee_deleted" => "Employee deleted successfully.",
        "flash.clock_in_ok" => "Clock-in recorded.",
        "flash.clock_out_ok" => "Clock-out recorded.",
        "flash.already_in" => "You already clocked in today.",
        "flash.not_clocked_in" => "Clock-in has not been recorded.",
        "flash.already_out" => "You already clocked out today.",
        "flash.leave_created" => "Leave request submitted.",
        "flash.leave_cancelled" => "Leave request cancelled.",
        "flash.leave_approved" => "Leave request approved.",
        "flash.leave_rejected" => "Leave request rejected.",
        "flash.insufficient_balance" => "Insufficient leave balance.",
        "flash.invalid_date" => "Invalid date format.",
        "flash.invalid_range" => "Invalid date range.",
        "flash.reason_short" => "Reason must be at least 5 characters.",
        "flash.cannot_delete_self" => "You cannot delete your own account.",
        "flash.email_exists" => "Email is already used by another employee.",
        "flash.forbidden" => "You do not have permission for this action.",
        "flash.not_found" => "Data not found.",
        "flash.name_required" => "Full name must be at least 3 characters.",
        "flash.invalid_email" => "Invalid email format.",
        "flash.invalid_employee_no" => "Invalid employee ID (example: EMP-0001).",
        "flash.invalid_phone" => "Invalid phone number.",
        "flash.future_join_date" => "Join date cannot be in the future.",
        "err.403_title" => "Access denied",
        "err.403_body" => "Your role does not have permission for this page.",
        "err.404_title" => "Page not found",
        "err.404_body" => "The link may have changed or the data has been removed.",
        "err.500_title" => "Something went wrong",
        "err.500_body" => "The request could not be processed. Please try again.",
        "err.back_home" => "Back to dashboard",
        _ => "??",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_key_has_both_languages() {
        let keys = [
            "app.name",
            "nav.dashboard",
            "nav.employees",
            "nav.attendance",
            "nav.leave",
            "nav.approvals",
            "nav.audit",
            "auth.title",
            "dash.total_employees",
            "emp.title",
            "att.title",
            "leave.title",
            "audit.title",
            "err.404_title",
            "flash.employee_created",
        ];
        for key in keys {
            assert_ne!(id(key), "??", "kunci id hilang: {key}");
            assert_ne!(en(key), "??", "kunci en hilang: {key}");
        }
    }

    #[test]
    fn status_labels_are_localized() {
        let id_i18n = I18n::new(Lang::Id);
        let en_i18n = I18n::new(Lang::En);
        assert_eq!(id_i18n.status("approved"), "Disetujui");
        assert_eq!(en_i18n.status("approved"), "Approved");
    }

    #[test]
    fn dates_are_localized() {
        let id_i18n = I18n::new(Lang::Id);
        assert_eq!(id_i18n.date("2026-12-13"), "13 Des 2026");
    }
}
