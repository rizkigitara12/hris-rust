# MEMORY — Catatan Keputusan & Progres

## 2026-12-13 — Inisialisasi proyek

- Proyek dibuat di `D:\newhris\hris-rush` tanpa mengubah dokumen PRD di root.
- Workspace: `hris-domain`, `hris-db`, `hris-web`.
- Toolchain lokal: Rust 1.100.1 GNU + w64devkit (GCC 16.2).
- 3 karyawan demo: Frontend, Programmer, QA/Tester.

## Revisi 2026-12-13 — Alfa HRIS + PostgreSQL multi-database

- Nama aplikasi menjadi **Alfa HRIS**; domain akun `@alfahris.local`.
- PostgreSQL 19 terpasang dan berjalan di port `5432`.
- Role `alrust` / `Albil12#`; lima database: `alrust46_adm`, `alrust46_org`,
  `alrust46_emp`, `alrust46_att`, `alrust46_lve`.
- ADR-0001 (SQLite) **superseded** oleh ADR-0003 (PostgreSQL per modul).
- Repository diubah: tidak ada join lintas database; data dirakit di `hris-db`.
- Audit lintas database bersifat eventual (transaksi utama lalu audit).

## Keputusan

1. **PostgreSQL multi-database** (ADR-0003), sesuai permintaan produk.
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
