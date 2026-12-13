# Alfa HRIS

HRIS server-rendered dengan **Rust + Axum + Askama + HTMX**, **PostgreSQL 19**,
tampilan monokrom korporat, dwibahasa Indonesia/Inggris, dan audit trail.
Struktur database mengikuti `03b-struktur-database.md`: **satu database
`alr46_hris` dengan banyak schema `alr46_*`**.

## Status modul

| Modul | Cakupan | Schema | Status |
|---|---|---|---|
| M0 Fondasi | Auth, sesi, CSRF, i18n, layout, health, audit | `alr46_adm` | ✅ |
| Shell HRIS | Menu 15 modul + submenu kontekstual + dasbor karyawan | semua | ✅ |
| M1 Organisasi | Dasbor, daftar departemen/jabatan, struktur organisasi | `alr46_org` | ✅ |
| M2 Karyawan | CRUD + soft delete, atasan, filter, RBAC | `alr46_emp` | ✅ |
| M3 Kehadiran | Absen masuk/pulang, terlambat, rekap, overview tim | `alr46_att` | ✅ |
| M4 Cuti | Saldo, pengajuan, approval, pembatalan, history | `alr46_att` + `alr46_tbl` | ✅ |
| M5 Dasbor & Audit | Profil, kehadiran, pengajuan, alert, audit viewer | semua schema | ✅ |
| M6–M14 | Navigasi + kerangka halaman (Payroll, PHK, Benefit, Reimburse, Penilaian, Training, Rekrutmen, Notifikasi, Table, Admin, Maintenance, Equipment) | schema menyusul | 🟡 |

## Shell HRIS

- **Menu modul global** di atas: Karyawan, Organisasi, Kehadiran, Payroll, PHK,
  Benefit, Reimburse, Penilaian, Training, Rekrutmen, Notifikasi, Table, Admin,
  Maintenance, Equipment.
- **Submenu kontekstual** di kiri mengikuti modul aktif.
- **Dasbor karyawan** multi-panel: Informasi Personalia, Kehadiran, Pengajuan
  Menunggu, Peringatan Karyawan, dan Tim terbaru.
- Menu disaring sesuai peran: karyawan hanya melihat modul yang relevan,
  manager melihat modul operasional, HR Admin melihat semua.
- Modul yang belum masuk fase transaksi tetap dapat dibuka sebagai halaman
  kerangka (navigasi, status, dan submenu aktif).

## Tiga karyawan demo

| NIK | Nama | Peran | Akun | Password |
|---|---|---|---|---|
| EMP-0001 | Rizky Aditya | Frontend Developer | `rizky@alfahris.local` | `Dummy#2026` |
| EMP-0002 | Bagas Pratama | Programmer (manager) | `bagas@alfahris.local` | `Dummy#2026` |
| EMP-0003 | Siti Rahma | QA / Tester | `siti@alfahris.local` | `Dummy#2026` |

Akun HR: `admin@alfahris.local` / `Dummy#2026` (bukan karyawan).

## Database

PostgreSQL berjalan di `127.0.0.1:5432`. Login aplikasi: **`alrust`** /
**`Albil12#`**. Database: **`alr46_hris`**.

| Schema | Isi |
|---|---|
| `alr46_tbl` | master: `leave_types` (menyusul 90+ master lain) |
| `alr46_org` | `departments`, `positions` |
| `alr46_emp` | `employees` |
| `alr46_adm` | `users`, `audit_log` |
| `alr46_att` | `daily_attendance`, `leave_balances`, `leave_requests`, `leave_history` |

Setup awal:

```sql
CREATE ROLE alrust LOGIN PASSWORD 'Albil12#' CREATEDB;
CREATE DATABASE alr46_hris OWNER alrust;
```

Aplikasi membuat database bila belum ada, lalu menjalankan migrasi dan seed
secara otomatis. Relasi memakai FK lintas schema (mis. `alr46_att → alr46_emp`),
sehingga join dan transaksi lintas modul tetap atomik.

## Menjalankan

Prasyarat: Rust stable dan PostgreSQL aktif.

```powershell
cd D:\newhris\hris-rush
.\run.ps1
# buka http://127.0.0.1:8080
```

Linux/macOS:

```sh
./pandacode-run.sh
```

### Server tetap hidup (Windows)

Agar tidak mati saat terminal/sesi ditutup, proyek memakai **Windows Scheduled
Task** `AlfaHRIS` yang menjalankan `serve.ps1` saat logon.

```powershell
Get-ScheduledTask AlfaHRIS      # cek status
Start-ScheduledTask AlfaHRIS    # nyalakan
Stop-ScheduledTask AlfaHRIS     # matikan
```

Log server: `logs\app.log`.

Konfigurasi environment (opsional, default sudah sesuai):

| Variabel | Default |
|---|---|
| `PORT` | `8080` |
| `HRIS_DB_HOST` | `127.0.0.1` |
| `HRIS_DB_PORT` | `5432` |
| `HRIS_DB_USER` | `alrust` |
| `HRIS_DB_PASSWORD` | `Albil12#` |
| `HRIS_DB_NAME` | `alr46_hris` |

Reset data demo: hentikan server, hapus database `alr46_hris`, jalankan ulang
(migrasi + seed otomatis).

## Perintah QA

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Test integrasi membuat database sementara `alr46_it*`, menjalankan migrasi +
seed, lalu menghapusnya.

## Arsitektur

```
crates/
  hris-domain/   aturan bisnis murni (tanpa Axum/SQLx) + unit test
  hris-db/       repository PostgreSQL, 1 database + schema alr46_*, seed, audit
  hris-web/      Axum, sesi/CSRF, Askama templates, i18n, CSS
```

- Handler tipis: parse → panggil domain/repository → render.
- SQL hanya di `hris-db`, memakai query terikat dan schema eksplisit.
- Default deny; permission HR/manager/employee eksplisit.
- Password `argon2`, sesi HttpOnly + SameSite=Lax, CSRF per sesi.
- Audit dan perubahan data berada dalam transaksi yang sama untuk modul yang
  memang satu database.
- Uang wajib `numeric(18,2)` saat payroll.

Keputusan struktur: `docs/adr/0004-satu-database-banyak-schema.md`.

## Remote

`https://github.com/rizkigitara12/hris-rust.git`
