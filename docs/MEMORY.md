# MEMORY — Catatan Keputusan & Progres

## 2026-12-13 — Inisialisasi proyek

- Proyek dibuat di `D:\newhris\hris-rush` tanpa mengubah dokumen PRD di root.
- Workspace: `hris-domain`, `hris-db`, `hris-web`.
- Toolchain lokal: Rust 1.100.1 GNU + w64devkit (GCC 16.2) karena MSVC tidak ada.
- Modul selesai: fondasi, karyawan, kehadiran, cuti, dasbor, audit.
- 3 karyawan demo: Frontend, Programmer, QA/Tester.

## Keputusan

1. **SQLite untuk demo** (ADR-0001). Target produksi tetap PostgreSQL 16.
2. **UI monokrom** (ADR-0002), menggantikan aksen biru PRD.
3. Sesi in-memory + token CSRF per sesi; produksi harus memakai store
   PostgreSQL/Redis dan cookie `Secure`.
4. Seed idempoten berdasarkan jumlah karyawan aktif; reset = hapus `data/`.
5. Cuti dihitung hari kerja Senin–Jumat; akhir pekan tidak dihitung.
6. Saldo dipotong saat approval, dikembalikan saat pembatalan yang sudah
   disetujui.

## Bug yang ditemukan QA dan diperbaiki

- Seed: `weekday_before` menghasilkan tanggal ganda pada hari Minggu
  (UNIQUE constraint absensi).
- Route `POST /employees` dan `POST /employees/{id}` belum terdaftar (405).
- Label bulan `YYYY-MM` tampil mentah; kini dilokalkan.
- Kartu absensi HR admin kosong; diganti panel kontrol HR.

## Berikutnya

- M5 Table + Organisasi, lalu Payroll dengan `rust_decimal`.
- Migrasi PostgreSQL sebelum payroll produksi.
- Tambah integration test HTTP (tower::ServiceExt) untuk regresi route.
