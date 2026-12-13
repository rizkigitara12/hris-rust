# ADR-0001 — SQLite untuk demo lokal F0–M4

- Status: **Superseded oleh [ADR-0003](0003-postgresql-multi-database.md)**
- Tanggal: 2026-12-13
- Konteks: PRD `01-arsitektur-teknologi.md` menetapkan PostgreSQL 16.

## Keputusan

Fase fondasi dan vertical slice (M0–M4) memakai **SQLite** melalui SQLx.
Skema ditulis dengan tipe dan konvensi yang dapat dipetakan ke PostgreSQL
(`TEXT` tanggal ISO, `INTEGER` id, indeks eksplisit, soft delete, audit).

## Alasan

1. Lingkungan pengembangan saat ini tidak memiliki PostgreSQL/psql.
2. Demo harus bisa dijalankan satu perintah tanpa instalasi server database.
3. Seluruh SQL terisolasi di `hris-db`; domain dan web tidak tahu dialek DB.
4. Memungkinkan pengujian alur cuti/absen end-to-end lebih cepat.

## Konsekuensi

- Fitur khusus PostgreSQL (`jsonb`, `numeric`, `FOR UPDATE`, schema) belum bisa
  dipakai. Saldo cuti dijaga dengan transaksi + pengecekan bersyarat.
- Sebelum payroll (uang `numeric(18,2)`) dan API mobile produksi, wajib pindah
  ke PostgreSQL 16.
- Migrasi ke PostgreSQL: buat set migrasi `postgres/`, ganti connection pool,
  port query repository, jalankan uji paralel dengan data demo.

## Kriteria keluar

- [ ] PostgreSQL 16 tersedia di lingkungan target.
- [ ] Seluruh repository punya implementasi PostgreSQL.
- [ ] `cargo test` + uji alur hijau di PostgreSQL.
- [ ] Dokumen PRD/versi diperbarui dan ADR ini ditandai **Superseded**.
