<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/logo-lockup-dark.svg">
    <img src="assets/logo-lockup.svg" alt="matchalatte" width="420">
  </picture>
</p>

# matchalatte-laravel

Backend kafe untuk [Laravel for Rust](https://crates.io/crates/laravel-rust). Satu crate
orkestrasi yang menyatukan katalog, resep, dapur, stok, pembelian, outlet, loyalitas, dan
order menjadi use case yang siap dipakai aplikasi konsumen.

> **Status 0.1.0.** Kontrak publik (`src/structs/`), `Cafe` dengan sub-service per area, alur
> `sell`, dan domain operasional (`Operations`, `Reports`) sudah tersedia dan diuji.
> Crate belum dipublikasikan ke crates.io.

## Ringkasan

`matchalatte` memilih batas yang tegas: setiap bidang kafe punya package sendiri, dan repo
ini menjadi pintu masuk yang mendaftarkan semuanya ke satu aplikasi. Aplikasi konsumen
memanggil use case; HTTP, autentikasi, otorisasi, dan UI tetap menjadi tanggung jawab
konsumen.

## Kemampuan

| Area | Cakupan |
| --- | --- |
| Katalog dan harga | Item, produk, varian, modifier, dan harga per outlet. |
| Resep dan dapur | Resep berversi, kebutuhan bahan, batch persiapan, fulfillment, dan waste. |
| Stok | Saldo per item dan lokasi, riwayat movement, serta claim kapasitas. |
| Pembelian | Purchase order, penerimaan barang, tagihan supplier, dan pembayaran. |
| Outlet dan kas | Outlet, register, shift, cash count, dan cash movement. |
| Order dan pembayaran | Order, baris, modifier, split payment, refund, void, dan diskon. |
| Loyalitas | Member, tier, dan poin. |
| Diskon | Kupon persentase dan nominal, minimum belanja, masa berlaku, dan batas pemakaian. |

## Prinsip

- **Satu sumber kebenaran.** Stok hanya ada di ledger kuantitas; diskon hanya di mesin
  diskon. Domain lain tidak menyimpan salinan yang bisa menyimpang.
- **Dependency satu arah.** Domain tingkat atas boleh mengenal yang lebih rendah, bukan
  sebaliknya. Orkestrasi berada di puncak.
- **Uang dan kuantitas adalah integer.** Uang memakai minor unit; kuantitas memakai satuan
  dasar. Tidak ada float untuk nilai yang harus akurat.
- **Tulis dalam transaksi.** Operasi multi-baris berjalan dalam transaksi, dan operasi
  penting menerima idempotency key agar retry tidak menggandakan efek.
- **Package tidak tahu HTTP.** Error domain tidak membawa status HTTP; pemetaan status dan
  otorisasi dilakukan konsumen.

## Pemakaian

```rust
use matchalatte_laravel::{Cafe, Channel, NewLine, NewOrder, NewPayment, OutletId, PaymentMethod, RegisterId, ShiftId};

let cafe = Cafe::new();
let order = cafe
    .orders()
    .open(NewOrder::new(OutletId::new(1), RegisterId::new(1), ShiftId::new(1), Channel::DineIn, "IDR"))
    .await?;

cafe.orders().add_line(order.id, NewLine::new(matchalatte_laravel::ItemId::new(1), 2)).await?;
cafe.orders().confirm(order.id, "order:1:confirm").await?;
cafe.orders()
    .pay(order.id, NewPayment::new(PaymentMethod::Cash, 20_000, "IDR").key("order:1:pay"))
    .await?;
```

`Cafe` mengembalikan sub-service per area: `orders`, `catalog`, `kitchen`, `procurement`,
`outlets`, `loyalty`, `operations`, dan `reports`. Setiap tipe input, view, ID, dan error
milik crate ini; tipe package bawah tidak muncul di signature publik.

## Lapisan

```text
aplikasi konsumen        HTTP, auth, otorisasi, UI
        |
matchalatte-laravel      orkestrasi dan use case
        |
domain kafe              katalog, resep, dapur, stok, pembelian, outlet, loyalitas, order
        |
kernel                   uang, satuan, ledger kuantitas, mesin diskon
```

## Menjalankan

Crate ini belum dipublikasikan. Pengembangan lokal berjalan di workspace multi-repo:
package domain berada di direktori sibling, seperti dijelaskan di `PLAN.md` bagian 13.
Perintah yang tersedia lewat `just`:

```sh
just test             # test package dengan SQLite
just test-playground  # smoke test aplikasi playground
just lint             # rustfmt dan clippy
just docs             # dokumentasi dengan warning sebagai error
just test-pg          # test PostgreSQL (butuh Docker)
just test-mysql       # test MySQL (butuh Docker)
```

Gate lengkap yang dijalankan CI ada di `.github/workflows/ci.yml`.

## Dokumentasi

- `PLAN.md`: arsitektur, kontrak, schema, alur bisnis, dan roadmap.
- `AGENTS.md`: aturan wajib untuk agent dan kontributor.
- `CONTRIBUTING.md`: setup dan pemeriksaan sebelum mengirim perubahan.
- `CHANGELOG.md`: riwayat versi.
- `SECURITY.md`: cara melaporkan masalah keamanan.

## Kontribusi

Buat branch dari `main`, jangan commit langsung ke `main`, dan kirim perubahan lewat pull
request. Jalankan gate yang relevan sebelum meminta review. Aturan rinci ada di
`CONTRIBUTING.md` dan `AGENTS.md`.

## Lisensi

MIT. Lihat `LICENSE.md`.
