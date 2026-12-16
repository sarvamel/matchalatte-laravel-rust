# AGENTS: MATCHALATTE BACKEND

> Instruksi wajib untuk agent yang bekerja di proyek kafe `matchalatte`.
> Spesifikasi produk: `MASTER_BUILD_SPECIFICATION.md` (termasuk arsip desain ex-PLAN di Appendix C).

## 1. Bentuk proyek

> [!CRITICAL]
> **Semua package adalah ekosistem `laravel-rust` dan turunan
> `everything-laravel-rust`.** Setiap package WAJIB tetap berupa package Laravel for Rust
> dengan `ServiceProvider`, `Cargo.toml` yang bergantung pada `laravel-rust`, dan
> `playground/`. DILARANG melepas dependency `laravel-rust`, menghapus provider, atau
> mengubah package menjadi crate murni. Melanggar aturan ini adalah kesalahan fatal.
> Aturan ini berlaku untuk semua proyek Rust masa depan: ekosistem Laravel for Rust adalah
> default, dan stack lain hanya boleh bila operator menyatakannya saat inisiasi.

- Setiap abstraksi adalah **proyek Cargo terpisah** di `/root/project/<nama>-laravel-rust`,
  bukan crate di dalam satu workspace.
- Repository orkestrasi: `matchalatte-laravel-rust`. Ia bergantung pada package lain
  lewat `path` dan memiliki `playground/` sebagai aplikasi integrasi.
- Nama repository WAJIB berakhiran `-laravel-rust`. Nama crate package WAJIB berakhiran
  `-laravel`.

## 2. Wajib: package baru dari `everything-laravel-rust`

Setiap package baru WAJIB dibuat dari template
`https://github.com/sarvamel/everything-laravel-rust`. DILARANG memulai package dari nol
atau dari struktur minimal buatan sendiri.

Langkah wajib:

1. Salin repository template tanpa `.git` dan `target`.
2. Jalankan `scripts/init-package.sh <nama>-laravel` di salinan tersebut.
3. Port ke `laravel-rust` 0.3.0:
   - dependency di `Cargo.toml` dan `playground/Cargo.toml`;
   - migrasi memakai makro level modul
     `laravel::db::migrations!(fn package_migrations = "database/migrations");`;
   - signature migrasi memakai `laravel::db::Transaction`, bukan `AnyTransaction`.
4. Hapus fitur contoh template: greeting, command `*:greet`, route, view, asset,
   `ExampleRecord`, dan migrasi `example_records`.
5. Sesuaikan `description`, `repository`, `keywords`, dan `include` di `Cargo.toml`.
6. Tambahkan dependency internal sesuai DAG di `MASTER_BUILD_SPECIFICATION.md` section 5.
7. Pertahankan `playground/`; ia harus mendaftarkan provider package.
8. Jalankan gate package sebelum menyatakan selesai.

## 3. Penamaan

- Nama package tidak boleh menyiratkan fungsi. Tipe publik tetap fungsional
  (`Money`, `Unit`, `Contact`, `Order`).
- Package domain memakai nama buah Indonesia + varietas/kondisi alami, disambung
  (`dukupalembang`, `sawomatang`). Orkestrasi memakai nama minuman (`matchalatte`)
  agar tidak menyiratkan fungsi domain.
- Jangan memakai kembali nama yang sudah dipakai: `jambubiji`, `nanasmuda`.

## 4. Dependency

- Arah dependency hanya dari lapisan atas ke lapisan bawah; DAG ada di `MASTER_BUILD_SPECIFICATION.md` section 5.
- DILARANG membuat siklus antar-package.
- DILARANG memakai foreign key antar-package. Gunakan ID/opaque key dan validasi service.
- Prefix tabel, kolom rujukan, nama migrasi, index, key idempotency, cache, event, command,
  env, dan namespace memakai nama package penuh (`dukupalembang_`, `nanasmadu_`,
  `lecibangkok:`), bukan singkatan.

## 5. Gate kualitas

Tugas hanya dianggap selesai bila lulus di package yang diubah:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
RUST_MIN_STACK=16777216 cargo test --workspace --features sqlite
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --all-features
```

Untuk perubahan lintas package, jalankan gate yang sama di repository orkestrasi.
Jangan mengklaim lulus untuk perintah yang tidak dijalankan.
`RUST_MIN_STACK=16777216` wajib pada perintah test: chain test melintasi transaksi
bersarang yang melebihi stack thread uji default 2 MiB pada build workspace.

## 6. Rilis

- Jangan publish ke crates.io, membuat tag, atau membuat GitHub release tanpa persetujuan
  operator.
- Urutan publish mengikuti `MASTER_BUILD_SPECIFICATION.md` section 15.

## 7. Kebenaran dokumen

- `MASTER_BUILD_SPECIFICATION.md` adalah spesifikasi produk tunggal dan
  arsip desain (Appendix C memuat bekas isi `PLAN.md`, yang sudah digabung
  dan dihapus sebagai file terpisah). Perubahan nama, DAG, layout, atau
  fitur wajib memperbarui file yang sama dalam perubahan yang sama.
