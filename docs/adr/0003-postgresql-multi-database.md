# ADR-0003 — PostgreSQL, satu database per modul

- Status: **Superseded oleh [ADR-0004](0004-satu-database-banyak-schema.md)**
- Tanggal: 2026-12-13
- Menggantikan: ADR-0001 (SQLite untuk demo)

## Konteks

Pemilik produk meminta PostgreSQL dengan database terpisah per modul:
`alrust46_adm`, `alrust46_org`, `alrust46_emp`, `alrust46_att`,
`alrust46_lve`, dan seterusnya. Login database `alrust`, port `5432`.

## Keputusan

1. Aplikasi memakai PostgreSQL 19 dengan lima pool koneksi (satu per database).
2. Setiap database memiliki folder migrasi sendiri di `hris-db/migrations/`.
3. Tidak ada join lintas database. Repository mengambil data per database,
   lalu merakitnya di Rust (contoh: nama departemen/jabatan untuk daftar
   karyawan, nama karyawan untuk daftar cuti).
4. Operasi lintas database (audit setelah transaksi modul) bersifat
   **eventual**: transaksi utama commit lebih dulu, audit ditulis setelahnya.
5. `department_id`, `position_id`, `employee_id`, dan `approver_id` adalah
   referensi logis tanpa foreign key lintas database.

## Alasan

- Permintaan eksplisit pemilik produk.
- Isolasi modul: database dapat di-backup, dipulihkan, atau dipindah terpisah.
- Hak akses database bisa dibatasi per modul di masa depan.

## Konsekuensi

- Tidak bisa `JOIN` lintas modul; semua penggabungan data ada di `hris-db`.
- Konsistensi audit tidak satu transaksi dengan perubahan data. Bila audit
  gagal, perubahan data tetap tersimpan; error dicatat di log aplikasi.
- Query daftar melakukan beberapa round-trip (employees → org → emp).
  Untuk volume besar, perlu cache atau materialized view per modul.
- Backup/restore harus mencakup kelima database secara konsisten.
- Migrasi PostgreSQL harus dijalankan untuk setiap database.

## Kredensial

Default pengembangan (dapat dioverride environment):

- host `127.0.0.1`, port `5432`
- user `alrust`, password `Albil12#`
- prefix `alrust46`

Kredensial ini **tidak boleh** dipakai apa adanya di produksi; gunakan secret
manager dan role dengan hak minimum.
