# ADR-0004 — Satu database, banyak schema (alr46_*)

- Status: **Accepted**
- Tanggal: 2026-12-13
- Menggantikan: ADR-0003 (PostgreSQL multi-database)

## Konteks

Dokumen `03b-struktur-database.md` yang disertakan pemilik produk menetapkan
struktur fisik baru:

- satu database `alr46_hris`
- schema per domain: `alr46_tbl`, `alr46_org`, `alr46_emp`, `alr46_adm`,
  `alr46_att`, `alr46_pay`, dst.
- alasan: join, foreign key, transaksi, dan backup tetap satu unit.

Implementasi sebelumnya memakai database terpisah (`alrust46_*`) sesuai
instruksi awal; itu tidak dapat join/FK/transaksi lintas modul.

## Keputusan

1. Aplikasi memakai satu pool PostgreSQL ke `alr46_hris`.
2. Semua tabel diberi schema eksplisit (`alr46_emp.employees`,
   `alr46_att.daily_attendance`, dst.).
3. Nama tabel mengikuti dokumen: `employees`, `departments`, `positions`,
   `daily_attendance`, `leave_requests`, `leave_balances`, `leave_history`,
   `leave_types`, `users`, `audit_log`.
4. Foreign key lintas schema dipakai untuk relasi stabil
   (`att.daily_attendance.employee_id → emp.employees.id`).
5. Migrasi menjadi satu folder `migrations/` (bukan per database).
6. Seed, audit, dan perubahan saldo berjalan dalam satu transaksi.
7. Database dibuat otomatis bila belum ada; role `alrust` memiliki `CREATEDB`.

## Konsekuensi

- Database lama `alrust46_adm/org/emp/att/lve` tidak dipakai lagi dan dapat
  diarsipkan/dihapus setelah verifikasi.
- Skema lengkap (±310 tabel) belum semuanya dibuat; modul yang sudah berjalan
  memakai subset tabel yang diperlukan. Tabel master lain menyusul per fase.
- Beberapa kolom aplikasi (mis. `full_name` generated, `clock_in`/`clock_out`
  sebagai alias `time_in`/`time_out`) adalah adaptasi tampilan, bukan
  duplikasi data.
- `audit_log` memakai kolom tambahan `actor_name`/`detail` agar UI audit tetap
  informatif tanpa join ke tabel lain.

## Kredensial

- host `127.0.0.1`, port `5432`
- user `alrust`, password `Albil12#`
- database `alr46_hris`

Kredensial ini hanya untuk pengembangan; produksi wajib memakai secret manager
dan role terpisah (`alr46_app`, `alr46_read`, `alr46_migrate`).
