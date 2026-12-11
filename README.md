# kedondongmasam-laravel-rust

Backend orkestrasi sistem kafe yang disusun dari package Laravel for Rust terpisah.
Repository ini adalah pintu masuk: `kedondongmasam-laravel` mendaftarkan provider semua
package dan menyediakan `playground/` sebagai aplikasi integrasi.

- Arsitektur, DAG, kontrak, schema, dan roadmap: `PLAN.md`.
- Aturan wajib untuk agent dan kontributor: `AGENTS.md`.
- Target: Rust 1.99, edition 2024, `laravel-rust` 0.3.0.
- Cakupan: package abstraksi dan orkestrasi backend. HTTP, UI, auth, dan otorisasi
  berada di proyek konsumen.

## Package

| Package | Peran | Direktori |
| --- | --- | --- |
| `dukupalembang-laravel` | uang, pajak, pembulatan | `../dukupalembang-laravel-rust` |
| `sawomatang-laravel` | satuan dan konversi | `../sawomatang-laravel-rust` |
| `salakbali-laravel` | kontak | `../salakbali-laravel-rust` |
| `nanasmadu-laravel` | katalog dan harga | `../nanasmadu-laravel-rust` |
| `pisangambon-laravel` | resep | `../pisangambon-laravel-rust` |
| `manggagedong-laravel` | dapur dan prep | `../manggagedong-laravel-rust` |
| `jeruknipis-laravel` | outlet, register, shift | `../jeruknipis-laravel-rust` |
| `sirsakratu-laravel` | pembelian | `../sirsakratu-laravel-rust` |
| `markisaungu-laravel` | loyalitas | `../markisaungu-laravel-rust` |
| `lecibangkok-laravel` | order dan kasir | `../lecibangkok-laravel-rust` |

Kernel eksternal: `jambubiji-laravel` (ledger) dan `nanasmuda-laravel` (diskon).

## Menjalankan

```sh
cargo test -p kedondongmasam-laravel --all-targets --features sqlite
cargo test -p playground
cargo clippy --workspace --all-targets --all-features -- -D warnings
```
