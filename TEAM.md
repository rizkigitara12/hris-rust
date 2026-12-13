# Tim & Alur Kerja Modul

Peran proyek (sekaligus menjadi 3 karyawan demo di aplikasi):

| Peran | Karyawan | Tanggung jawab |
|---|---|---|
| Frontend | Rizky Aditya | Template Askama, design system monokrom, aksesibilitas, i18n |
| Programmer | Bagas Pratama | Domain Rust, repository SQLx, handler Axum, migrasi, keamanan |
| QA / Tester | Siti Rahma | Test plan, unit/integration test, uji alur, RBAC, regresi |

Project manager mengatur urutan modul, menjaga definisi selesai, dan mencatat
keputusan di `docs/adr/` serta `docs/MEMORY.md`.

## Siklus satu modul

1. **Plan** — baca dokumen PRD modul + konfirmasi fase.
2. **Programmer** — domain + migrasi + repository + handler + audit.
3. **Frontend** — halaman list/form/detail, state kosong, error, responsif,
   kunci i18n `id` & `en`.
4. **QA** — unit test aturan, uji alur nyata (login per peran), cek 403 default
   deny, cek audit, cek saldo/perhitungan.
5. **Gate** — `fmt`, `clippy -D warnings`, `test`, uji manual, review tampilan.
6. **Catat** — update README status, MEMORY, ADR bila ada penyimpangan.

## Definition of Done

- [x] Migrasi berjalan dari database kosong.
- [x] Aturan bisnis di `hris-domain` + unit test.
- [x] Halaman daftar/tambah/ubah/hapus (soft delete), cari, filter.
- [x] Label ID & EN untuk semua teks UI.
- [x] Permission teruji minimal 3 peran.
- [x] Audit untuk perubahan penting.
- [x] Data demo idempoten dan bisa di-reset.
- [x] `cargo fmt`, `clippy -D warnings`, `cargo test` hijau.

## Backlog berikutnya

1. **M5 Table + Organisasi** — master generik, struktur pohon, lokasi + radius.
2. **M6 Payroll** — `rust_decimal`, komponen gaji, run periode, slip.
3. **M7 Mobile API** — `/api/v1`, token, absen radius memakai
   `hris_domain::evaluate_clock`.
4. **M8 Notifikasi** — outbox + worker (kontrak habis, cuti, ulang tahun).
5. Migrasi PostgreSQL sebelum payroll produksi (ADR-0001).
