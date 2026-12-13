# Axiopro HRIS 2.0 — Rust

HRIS server-rendered dengan **Rust + Axum + Askama + HTMX**, tampilan
monokrom korporat (putih/hitam), dwibahasa Indonesia/Inggris, dan audit trail.

Repo ini adalah implementasi bertahap dari PRD di `../` (dokumen `00`–`21`).
Pekerjaan dilakukan **per modul**: modul berikutnya baru dimulai setelah modul
aktif lulus gate (fmt, clippy, test, uji alur, audit).

## Status modul

| Modul | Cakupan | Status |
|---|---|---|
| M0 Fondasi | Workspace, config, SQLx, migrasi, sesi, CSRF, i18n, layout, `/health`, audit | ✅ |
| M1 Karyawan | Daftar, detail, tambah, ubah, soft delete, pencarian, filter, RBAC | ✅ |
| M2 Kehadiran | Absen masuk/pulang, deteksi terlambat, rekap bulanan | ✅ |
| M3 Cuti | Saldo, pengajuan, validasi hari kerja, persetujuan atasan/HR, pembatalan | ✅ |
| M4 Dasbor & Audit | Statistik, aktivitas, approval inbox, audit viewer | ✅ |
| M5 Master/Organisasi | Table generik, 24 master organisasi | ⏭ berikutnya |
| M6 Payroll | Komponen gaji, run payroll, slip | ⏳ |
| M7 Mobile API | `/api/v1`, absen radius | ⏳ |

> Fase mengikuti `02-urutan-pembangunan.md`. Vertical slice M0–M4 dibuat agar
> fondasi, keamanan, dan pola UI bisa divalidasi lebih dulu.

## Tiga karyawan demo

| NIK | Nama | Peran | Akun | Password |
|---|---|---|---|---|
| EMP-0001 | Rizky Aditya | Frontend Developer | `rizky@axioma.local` | `Dummy#2026` |
| EMP-0002 | Bagas Pratama | Programmer (manager) | `bagas@axioma.local` | `Dummy#2026` |
| EMP-0003 | Siti Rahma | QA / Tester | `siti@axioma.local` | `Dummy#2026` |

Akun HR: `admin@axioma.local` / `Dummy#2026` (tidak dihitung sebagai karyawan).

## Menjalankan

Prasyarat: Rust stable (edition 2024), Git, dan C toolchain (MSVC atau MinGW).
Database demo dibuat otomatis (SQLite) dan di-seed saat pertama dijalankan.

```sh
# dari folder ini
cargo run -p hris-web
# buka http://127.0.0.1:8080
```

Atau di Windows:

```powershell
.\run.ps1
```

Atau:

```sh
./pandacode-run.sh
```

Konfigurasi environment:

| Variabel | Default | Keterangan |
|---|---|---|
| `PORT` | `8080` | Port HTTP |
| `HRIS_DATABASE_URL` | `sqlite://data/hris.db` | Lokasi database |
| `RUST_LOG` | `hris_web=info` | Level tracing |

Reset data demo: hentikan server, hapus `data/hris.db*`, jalankan ulang.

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
  hris-db/       SQLx, migrasi, repository, seed, audit
  hris-web/      Axum, sesi/CSRF, Askama templates, i18n, CSS
```

- Handler tipis: parse → panggil domain/repository → render.
- Semua SQL ada di `hris-db`, memakai parameter terikat.
- Default deny: route wajib sesi; izin HR/manager/employee eksplisit.
- Password `argon2`, sesi HttpOnly + SameSite=Lax, token CSRF per sesi.
- Audit dicatat untuk login, perubahan karyawan, absensi, dan cuti.
- Uang tidak dipakai di modul ini; saat payroll wajib `rust_decimal`.

Detail keputusan: `docs/adr/`, ringkasan kerja: `docs/MEMORY.md`.

## Catatan database

PRD menargetkan PostgreSQL 16. Lingkungan demo ini belum memiliki PostgreSQL,
sehingga F0–M4 memakai **SQLite** lewat SQLx dengan skema yang kompatibel
konseptual. Keputusan dan jalur pindah ada di
[`docs/adr/0001-sqlite-untuk-demo-lokal.md`](docs/adr/0001-sqlite-untuk-demo-lokal.md).

## Remote

`https://github.com/rizkigitara12/hris-rust.git`
