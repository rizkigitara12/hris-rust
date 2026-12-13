# ADR-0002 — Design system monokrom

- Status: **Accepted**
- Tanggal: 2026-12-13

## Keputusan

Tampilan memakai putih (`#ffffff`), hitam (`#111111`), dan abu netral sebagai
satu-satunya aksen. Status memakai titik warna tipis (hijau/amber/merah) plus
teks agar tetap terbaca tanpa mengandalkan warna.

## Alasan

1. Permintaan produk: minimalis korporat, dominan putih–hitam.
2. PRD `19-i18n-dan-ui.md` masih memakai aksen biru `#1F4E79`; skill
   `hris-ui-monochrome` menjadi sumber kebenaran tampilan terbaru.
3. Titik status tipis menjaga aksesibilitas (bukan satu-satunya pembeda).

## Konsekuensi

- Tidak ada gradien, bayangan tebal, atau warna merek tambahan.
- Semua halaman memakai token di `crates/hris-web/static/css/app.css`.
- Perubahan design system harus lewat ADR baru dan review QA aksesibilitas.
