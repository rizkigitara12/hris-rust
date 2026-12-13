# MEMORY — Catatan Keputusan & Progres

## 2026-12-13 — Inisialisasi proyek

- Proyek dibuat di `D:\newhris\hris-rush` tanpa mengubah dokumen PRD di root.
- Workspace: `hris-domain`, `hris-db`, `hris-web`.
- Toolchain lokal: Rust 1.100.1 GNU + w64devkit (GCC 16.2).
- 3 karyawan demo: Frontend, Programmer, QA/Tester.

## Revisi 2026-12-13 — Alfa HRIS + PostgreSQL multi-database

- Nama aplikasi menjadi **Alfa HRIS**; domain akun `@alfahris.local`.
- PostgreSQL 19 terpasang dan berjalan di port `5432`.
- Role `alrust` / `Albil12#`.

## Revisi 2026-12-13 — Satu database, banyak schema (sesuai 03b)

- Dokumen `03b-struktur-database.md` menetapkan **satu database
  `alr46_hris`** dengan schema `alr46_tbl/org/emp/adm/att/...`.
- Implementasi per-database (`alrust46_*`) **diganti**; ADR-0003 superseded
  oleh ADR-0004.
- Tabel mengikuti nama dokumen: `employees`, `departments`, `positions`,
  `daily_attendance`, `leave_requests`, `leave_balances`, `leave_history`,
  `leave_types`, `users`, `audit_log`.
- FK dan transaksi lintas modul aktif; seed/audit satu transaksi.
- Database `alr46_hris` dibuat otomatis + migrasi + seed saat start.

## Keputusan

1. **Satu database `alr46_hris`, banyak schema `alr46_*`** (ADR-0004),
   mengikuti `03b-struktur-database.md`.
2. **UI monokrom** (ADR-0002).
3. Sesi in-memory + CSRF per sesi; produksi harus memakai store
   PostgreSQL/Redis dan cookie `Secure`.
4. Seed idempoten berdasarkan jumlah karyawan aktif.
5. Cuti dihitung hari kerja Senin–Jumat; akhir pekan tidak dihitung.
6. Saldo dipotong saat approval, dikembalikan saat pembatalan yang sudah
   disetujui.

## Bug yang ditemukan QA dan diperbaiki

- Seed: `weekday_before` menghasilkan tanggal ganda pada hari Minggu.
- Route `POST /employees` dan `POST /employees/{id}` belum terdaftar (405).
- Label bulan `YYYY-MM` tampil mentah; kini dilokalkan.
- Kartu absensi HR admin kosong; diganti panel kontrol HR.
- PostgreSQL: `INTEGER` vs `i64` pada kolom cuti → migrasi BIGINT.
- PostgreSQL: `SUM(days)` bertipe NUMERIC → cast `::BIGINT`.

## Berikutnya

- M6 Table + Organisasi lengkap (24 master, struktur pohon).
- Payroll dengan `rust_decimal` (`numeric(18,2)`).
- Integration test HTTP + PostgreSQL di CI.
