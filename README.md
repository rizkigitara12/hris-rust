# Alfa HRIS

HRIS server-rendered dengan **Rust + Axum + Askama + HTMX**, **PostgreSQL 19**,
tampilan monokrom korporat, dwibahasa Indonesia/Inggris, dan audit trail.
Satu database PostgreSQL per modul.

## Status modul

| Modul | Cakupan | Database | Status |
|---|---|---|---|
| M0 Fondasi | Auth, sesi, CSRF, i18n, layout, health, audit | `alrust46_adm` | ✅ |
| M1 Organisasi | Departemen & jabatan | `alrust46_org` | ✅ |
| M2 Karyawan | CRUD + soft delete, atasan, filter, RBAC | `alrust46_emp` | ✅ |
| M3 Kehadiran | Absen masuk/pulang, terlambat, rekap | `alrust46_att` | ✅ |
| M4 Cuti | Saldo, pengajuan, approval, pembatalan | `alrust46_lve` | ✅ |
| M5 Dasbor & Audit | Statistik lintas database, audit viewer | semua | ✅ |
| M6 Table + Organisasi lengkap | 24 master, struktur pohon | ⏳ |
| M7 Payroll | Komponen gaji, run payroll, slip | ⏳ |

## Tiga karyawan demo

| NIK | Nama | Peran | Akun | Password |
|---|---|---|---|---|
| EMP-0001 | Rizky Aditya | Frontend Developer | `rizky@alfahris.local` | `Dummy#2026` |
| EMP-0002 | Bagas Pratama | Programmer (manager) | `bagas@alfahris.local` | `Dummy#2026` |
| EMP-0003 | Siti Rahma | QA / Tester | `siti@alfahris.local` | `Dummy#2026` |

Akun HR: `admin@alfahris.local` / `Dummy#2026` (bukan karyawan).

## Database

PostgreSQL berjalan di `127.0.0.1:5432`. Login aplikasi: **`alrust`** /
**`Albil12#`**. Database yang dipakai:

| Database | Isi |
|---|---|
| `alrust46_adm` | user, role, audit log |
| `alrust46_org` | departemen, jabatan |
| `alrust46_emp` | karyawan, atasan, kontrak |
| `alrust46_att` | kehadiran harian |
| `alrust46_lve` | jenis cuti, saldo, pengajuan |

Setup ulang dari nol (butuh akses superuser `postgres`):

```sql
CREATE ROLE alrust LOGIN PASSWORD 'Albil12#' CREATEDB;
CREATE DATABASE alrust46_adm OWNER alrust;
CREATE DATABASE alrust46_org OWNER alrust;
CREATE DATABASE alrust46_emp OWNER alrust;
CREATE DATABASE alrust46_att OWNER alrust;
CREATE DATABASE alrust46_lve OWNER alrust;
```

Migrasi dan seed berjalan otomatis saat aplikasi pertama dijalankan.

## Menjalankan

Prasyarat: Rust stable, PostgreSQL aktif, dan role/database di atas.

```powershell
cd D:\newhris\hris-rush
.\run.ps1
# buka http://127.0.0.1:8080
```

Linux/macOS:

```sh
./pandacode-run.sh
```

Konfigurasi environment (opsional, default sudah sesuai):

| Variabel | Default |
|---|---|
| `PORT` | `8080` |
| `HRIS_DB_HOST` | `127.0.0.1` |
| `HRIS_DB_PORT` | `5432` |
| `HRIS_DB_USER` | `alrust` |
| `HRIS_DB_PASSWORD` | `Albil12#` |
| `HRIS_DB_PREFIX` | `alrust46` |

Reset data demo: hentikan server, lalu kosongkan tabel di kelima database
(atau buat ulang database), jalankan ulang aplikasi.

## Perintah QA

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

## Arsitektur

```
crates/
  hris-domain/   aturan bisnis murni (tanpa Axum/SQLx) + unit test
  hris-db/       repository PostgreSQL multi-database, migrasi, seed, audit
  hris-web/      Axum, sesi/CSRF, Askama templates, i18n, CSS
```

Prinsip:

- Handler tipis: parse → panggil domain/repository → render.
- Tidak ada join lintas database. Data dari `org`/`emp`/`att`/`lve` dirakit
  di `hris-db`, bukan di template.
- Default deny; permission HR/manager/employee eksplisit.
- Password `argon2`, sesi HttpOnly + SameSite=Lax, CSRF per sesi.
- Audit untuk login, perubahan karyawan, absensi, dan cuti.
- Catatan trade-off multi-database: `docs/adr/0003-postgresql-multi-database.md`.

## Remote

`https://github.com/rizkigitara12/hris-rust.git`
