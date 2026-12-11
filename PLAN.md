# Rencana Besar `kedondongmasam-laravel`

Status: draft arsitektur, belum ada kode
Tanggal: 2026-12-11
Repo target: `sarvamel/kedondongmasam-laravel-rust`
Framework: `laravel-rust` 0.3.0
Rust: 1.99, edition 2024
Dependency eksternal: `jambubiji-laravel` (ledger), `nanasmuda-laravel` (diskon)
Cakupan: package abstraksi dan orkestrasi backend. UI penuh dan otorisasi ditunda.

> Catatan nama: `kedondongmasam` dan nama crate lain di dokumen ini adalah nama kerja.
> Semua nama sengaja tidak menyiratkan pekerjaan package. Nama bisa diganti sebelum
> publish pertama tanpa mengubah arsitektur.

---

## 1. Ringkasan

`kedondongmasam-laravel` adalah sistem kafe yang disusun dari package kecil, bukan satu
crate besar. Setiap package punya satu tanggung jawab, tabel sendiri, dan daftar
dependency yang lebih rendah. Package utama hanya mengorkestrasi; ia tidak menyimpan
stok, uang, atau resep sendiri.

Batas keras:

- `jambubiji-laravel` tetap satu-satunya sumber kebenaran kuantitas.
- `nanasmuda-laravel` tetap satu-satunya mesin kupon dan diskon.
- Tidak ada package domain yang menyimpan saldo stok kedua.
- Tidak ada siklus dependency. Package tingkat atas boleh bergantung pada package
  tingkat bawah; sebaliknya dilarang.
- Nama crate tidak boleh memberi petunjuk fungsi. Nama tipe publik tetap fungsional.

Hasil akhir:

1. Sekumpulan crate reusable dengan versi dan rilis terpisah.
2. Satu crate orkestrasi `kedondongmasam-laravel` yang menyatukan package menjadi use case backend.
3. Kontrak backend yang siap dipakai aplikasi lain. Aplikasi penuh, UI, dan otorisasi
   tidak termasuk cakupan; itu fase terpisah setelah package stabil.

---

## 2. Keputusan yang sudah dikunci

| Keputusan | Nilai |
| --- | --- |
| Ekosistem Rust | Laravel for Rust untuk semua proyek Rust masa depan, kecuali dinyatakan lain saat inisiasi |
| Kernel kuantitas | `jambubiji-laravel` 0.1 |
| Mesin diskon | `nanasmuda-laravel` 0.1 |
| Versi awal package baru | `0.1.0` |
| Prefix tabel | nama buah, mis. `duku_`, `nanas_` |
| Database | SQLite untuk test, PostgreSQL dan MySQL untuk CI dan produksi |
| Uang | integer minor unit, bukan float, bukan decimal |
| Kuantitas ledger | integer satuan dasar per item |
| Monorepo | Tidak. Setiap package adalah proyek Cargo terpisah di `/root/project/` |
| Publish | bertahap, urutan topologis, setelah gate lulus |
| Nama crate | buah, opaque, tidak menjelaskan fungsi |
| Cakupan | package abstraksi dan orkestrasi backend; UI, auth, otorisasi ditunda |

---

## 3. Prinsip arsitektur

### 3.1 Kernel, domain, orkestrasi

| Lapisan | Isi | Contoh |
| --- | --- | --- |
| Kernel | Primitive lintas domain | `jambubiji` saldo/movement/claim, `dukupalembang` uang, `sawomatang` satuan |
| Domain | Aturan satu bidang | `nanasmadu` katalog, `pisangambon` resep, `sirsakratu` pembelian |
| Orkestrasi | Menyatukan domain menjadi use case | `lecibangkok` order, `kedondongmasam` facade |
| Konsumen | HTTP, auth, UI (ditunda) | proyek terpisah |

Aturan: lapisan atas boleh tahu lapisan bawah. Lapisan bawah tidak boleh tahu lapisan
atas. `dukupalembang` tidak boleh tahu `lecibangkok`; `lecibangkok` boleh tahu `dukupalembang`.

### 3.2 Dependency organik

Dependency mengikuti arti, bukan selera:

- `nanasmadu` butuh `dukupalembang` untuk harga dan `sawomatang` untuk satuan sajian.
- `pisangambon` butuh `nanasmadu` untuk item dan `sawomatang` untuk kuantitas.
- `manggagedong` butuh `pisangambon`, `sawomatang`, dan `jambubiji` untuk mengeksekusi resep.
- `sirsakratu` butuh `salakbali`, `nanasmadu`, `sawomatang`, `dukupalembang`, dan `jambubiji` untuk penerimaan.
- `lecibangkok` butuh `nanasmadu`, `pisangambon`, `manggagedong`, `dukupalembang`, `sawomatang`, `jambubiji`, `nanasmuda`,
  `salakbali`, `markisaungu`, dan `jeruknipis` untuk satu transaksi penjualan.
- `kedondongmasam` butuh semuanya, karena ia adalah pintu masuk.

Yang dilarang:

- `dukupalembang` bergantung pada `nanasmadu`.
- `nanasmadu` bergantung pada `lecibangkok`.
- `manggagedong` menyimpan saldo stok sendiri.
- `lecibangkok` menulis tabel `jambubiji_*` langsung, selain lewat `Ledger`.
- Dua package saling bergantung.

### 3.3 Satu sumber kebenaran

| Pertanyaan | Pemilik |
| --- | --- |
| Berapa stok item X di lokasi Y? | `jambubiji` |
| Berapa harga jual produk X di outlet Y? | `nanasmadu` |
| Berapa bahan untuk membuat produk X? | `pisangambon` |
| Berapa total order X? | `lecibangkok` |
| Berapa uang tunai di laci shift X? | `jeruknipis` |
| Berapa poin member X? | `markisaungu` |
| Berapa utang ke supplier X? | `sirsakratu` |
| Apa diskon kupon X? | `nanasmuda` |

### 3.4 Batas transaksi

`laravel-rust` menjalankan transaksi bersarang sebagai savepoint. Artinya:

- `leci.confirm()` boleh membuka satu transaksi luar.
- Di dalamnya, `nanasmuda.redeem()` dan `jambubiji.claim()` membuka transaksi sendiri,
  tetapi menjadi savepoint, bukan transaksi terpisah.
- Jika salah satu gagal, transaksi luar rollback dan semua perubahan hilang.

Aturan:

- Operasi yang menulis lebih dari satu baris wajib berada dalam transaksi.
- Transaksi luar dipegang oleh orkestrator (`lecibangkok`, `sirsakratu`, `manggagedong`), bukan oleh
  package daun.
- Tidak ada panggilan jaringan di dalam transaksi.
- Event dan notifikasi dikirim lewat after-commit, bukan di tengah transaksi.

### 3.5 Idempotency

Semua operasi yang bisa di-retry menerima idempotency key:

- `jambubiji` sudah punya key per operasi.
- `nanasmuda` mencegah redeem ganda lewat batas usage, tetapi tidak menerima key.
  Karena itu `lecibangkok` menyimpan `coupon_id` dan `redemption_id` di order, lalu memeriksa
  status sebelum memanggil `redeem` lagi.
- Package kita sendiri menyimpan kolom `idempotency_key` unik di tabel operasi.

Format key:

```text
<package>:<entity>:<action>:<line>
```

Contoh:

```text
sirsakratu:receipt:01J9Z6K3:line:4
manggagedong:batch:01J9Z7A1:complete
lecibangkok:order:01J9Z8M2:fulfill:line:2
markisaungu:member:17:earn:order:01J9Z8M2
```

Batas `jambubiji`: item dan location maksimal 191 byte, kind 64 byte, owner dan
reference 255 byte, idempotency key 191 byte. Key di atas harus tetap di bawah batas.

### 3.6 Kunci opaque di batas package

Package tidak saling membaca tabel. Mereka bertukar:

- ID integer yang sudah divalidasi lewat service.
- Key string yang stabil dan sudah disepakati.
- Event domain untuk efek samping.

Format key yang dipakai lintas package:

| Key | Arti | Contoh |
| --- | --- | --- |
| `stock:<item_key>` | item yang punya saldo | `stock:arabica-bean` |
| `outlet:<outlet_key>` | lokasi penjualan | `outlet:kemang` |
| `store:<store_key>` | gudang | `store:pusat` |
| `kitchen:<outlet_key>` | dapur | `kitchen:kemang` |
| `order:<order_key>` | owner claim | `order:01J9Z8M2` |
| `batch:<batch_key>` | owner claim produksi | `batch:01J9Z7A1` |
| `po:<po_key>` | reference pembelian | `po:01J9Z5C0` |
| `receipt:<receipt_key>` | reference penerimaan | `receipt:01J9Z6K3` |

Ledger tidak tahu arti key. Package yang membuat key yang tahu artinya.

---

## 4. Penamaan

### 4.1 Aturan

1. Nama crate dua kata alami: nama buah Indonesia + varietas atau sifat, disambung tanpa
   spasi (`dukupalembang`, `sawomatang`, `pisangambon`).
2. Nama tidak boleh menjelaskan fungsi. `dukupalembang` tidak berarti uang; `lecibangkok` tidak
   berarti order.
3. Nama tipe publik tetap fungsional: `Money`, `Unit`, `Recipe`, `Order`.
4. Satu crate satu nama; tidak ada alias yang membingungkan.
5. Nama crate tidak boleh bentrok dengan `jambubiji` dan `nanasmuda`.
6. Direktori repository setiap package WAJIB `<crate>-rust`, sehingga berakhiran
   `-laravel-rust` (contoh: crate `dukupalembang-laravel`, direktori
   `dukupalembang-laravel-rust`).
7. Pengecualian absurd hanya untuk orkestrasi: `kedondongmasam` (kedondong masam),
   dipilih agar tidak menyiratkan fungsi.

### 4.2 Peta nama

| Crate | Peran | Tipe publik utama |
| --- | --- | --- |
| `dukupalembang-laravel` | uang, pajak, pembulatan | `Money`, `Currency`, `TaxRate`, `Rounding` |
| `sawomatang-laravel` | satuan dan konversi | `Dimension`, `Unit`, `Quantity`, `Factor` |
| `salakbali-laravel` | kontak | `Contact`, `ContactKind`, `NewContact` |
| `nanasmadu-laravel` | item master, katalog, harga | `Item`, `Product`, `Variant`, `Modifier`, `Price` |
| `pisangambon-laravel` | resep dan ledakan bahan | `Recipe`, `RecipeLine`, `Requirement`, `Explosion` |
| `manggagedong-laravel` | eksekusi dapur dan prep | `PrepBatch`, `Fulfillment`, `Waste` |
| `jeruknipis-laravel` | outlet, register, shift | `Outlet`, `Register`, `Shift`, `CashCount` |
| `sirsakratu-laravel` | pembelian dan penerimaan | `PurchaseOrder`, `Receipt`, `Bill` |
| `markisaungu-laravel` | loyalitas dan poin | `Member`, `Tier`, `PointEntry` |
| `lecibangkok-laravel` | order dan kasir | `Order`, `OrderLine`, `Payment`, `Refund` |
| `kedondongmasam-laravel` | orkestrasi dan facade | `Cafe`, `CafeError`, `register` |

Semua nama di atas sudah dicek kosong di crates.io sebagai nama crate tersebut dan di
GitHub sebagai `sarvamel/<nama>-laravel-rust`. Pengecekan dilakukan 2026-12-11.

---

## 5. Peta dependency

```text
                    laravel-rust 0.3
                 jambubiji      nanasmuda
                     |              |
        +------------+--------------+-------------------+
        |            |              |                   |
   dukupalembang    sawomatang      salakbali           (luar)
        |            |              |
        +----+-------+              |
             |                      |
         nanasmadu             jeruknipis
             |                      |
        +----+----+                 |
        |         |                 |
  pisangambon  markisaungu         |
        |                           |
   manggagedong                    |
        |                           |
        +-----------+---------------+
                    |
                lecibangkok
                    |
             kedondongmasam
```

Tabel lapisan:

| Lapisan | Crate | Boleh bergantung pada |
| --- | --- | --- |
| 0 | `dukupalembang`, `sawomatang`, `salakbali` | framework saja |
| 1 | `nanasmadu`, `jeruknipis`, `markisaungu` | lapisan 0 |
| 2 | `pisangambon`, `sirsakratu` | lapisan 0–1, `jambubiji` |
| 3 | `manggagedong` | `pisangambon`, `sawomatang`, `jambubiji` |
| 4 | `lecibangkok` | lapisan 0–3, `nanasmuda` |
| 5 | `kedondongmasam` | semua internal, `jambubiji`, `nanasmuda` |

Konsumen memakai `kedondongmasam` sebagai dependency. Konsumen tidak berada di repo ini dan
tidak dihitung sebagai lapisan DAG.

Catatan: `sirsakratu` berada di lapisan 2 karena hanya butuh item master, bukan resep.
`markisaungu` di lapisan 1 karena hanya butuh kontak dan uang.

### 5.1 Gate DAG

`scripts/check-dag.sh` membaca `cargo metadata` dan membandingkan edge internal dengan
daftar di `docs/dag.txt`. CI gagal jika ada edge baru yang tidak diizinkan. Ini mencegah
dependency "sekali pakai" yang perlahan membalik arah.

---

## 6. Kontrak antar-package

### 6.1 Uang

`dukupalembang::Money` adalah satu-satunya tipe uang di sistem.

```rust
pub struct Money {
    pub amount: i64,      // minor unit
    pub currency: Currency,
}

pub struct Currency {
    pub code: String,     // "IDR", "USD"
    pub exponent: u8,     // 0, 2, 3
}
```

Aturan:

- Semua operasi memeriksa mata uang sama.
- Perkalian memakai `i128` di tengah, lalu diperiksa agar masuk `i64`.
- Tidak ada `f64`.
- Pembulatan eksplisit; tidak ada pembulatan diam-diam.
- `nanasmuda` hanya menerima `amount` dan `currency`; adapter di `lecibangkok` mengubah
  `dukupalembang::Money` menjadi `nanasmuda::Money`. Exponent tidak dikirim karena nanasmuda
  bekerja di minor unit yang sama.

### 6.2 Satuan

`sawomatang::Quantity` menyimpan jumlah integer dan satuan. Konversi memakai faktor rasional.

```rust
pub struct Factor {
    pub numerator: i64,
    pub denominator: i64,
}

pub struct Quantity {
    pub amount: i64,
    pub unit: UnitCode,
}
```

Aturan:

- Setiap item punya satu `base_unit` di `nanasmadu`.
- Saldo `jambubiji` selalu dalam `base_unit`.
- Konversi ke `base_unit` terjadi di batas package, bukan di dalam ledger.
- Pembulatan konversi memakai mode yang diminta; default `HalfUp`.
- Penjumlahan hanya boleh untuk dimensi yang sama.

### 6.3 Item dan ledger key

`nanas_items` adalah item master. Setiap item punya:

- `id` integer,
- `key` string unik,
- `kind`: `ingredient` atau `product`,
- `base_unit`,
- `ledger_key` opsional.

`ledger_key` hanya diisi untuk item yang punya saldo:

- bahan (`ingredient`) selalu punya `ledger_key`,
- produk dengan `stock_mode = stocked` punya `ledger_key`,
- produk dengan `stock_mode = prepared` tidak punya `ledger_key`,
- produk dengan `stock_mode = service` tidak punya `ledger_key`.

Dengan begitu, produk racikan tidak menciptakan saldo palsu. Yang bersaldo adalah
bahan dan produk retail.

### 6.4 Diskon

`lecibangkok` adalah satu-satunya package yang memanggil `nanasmuda`.

Alur:

1. `lecibangkok` menghitung subtotal dari baris.
2. `lecibangkok` memanggil `CouponEngine::redeem(code, subtotal, redeemer)`.
3. `lecibangkok` menyimpan `coupon_id`, `code`, `discount`, `currency`, dan `redemption_id`.
4. Saat refund, `lecibangkok` memanggil `CouponEngine::revoke(redemption_id)`.

**Celah yang harus ditutup:** `AppliedDiscount` saat ini tidak membawa
`redemption_id`. `revoke` membutuhkan ID itu. Sebelum `lecibangkok` stabil, `nanasmuda` perlu
menambahkan `redemption_id` ke `AppliedDiscount` atau menyediakan
`redeem_with_redemption` yang mengembalikan `(AppliedDiscount, Redemption)`. Ini
perubahan 0.1.x di `nanasmuda`, bukan perubahan di `lecibangkok`.

Sampai perubahan itu ada, `lecibangkok` dapat mencari redemption lewat
`nanasmuda_redemptions` berdasarkan `coupon_id`, `owner_type`, `owner_id`, dan
`revoked_at IS NULL`. Cara ini dicatat sebagai workaround sementara, bukan kontrak
permanen.

### 6.5 Error

Setiap package punya error sendiri:

```rust
pub enum DukuError { ... }
pub enum SawoError { ... }
pub enum NanasError { ... }
pub enum PisangError { ... }
pub enum ManggaError { ... }
pub enum JerukError { ... }
pub enum SirsakError { ... }
pub enum MarkisaError { ... }
pub enum LeciError { ... }
```

Aturan:

- Tidak ada status HTTP di package domain.
- Error mengimplementasikan `std::error::Error + Send + Sync`.
- Error bisa dikonversi ke `laravel::Error` dan di-downcast oleh konsumen.
- `kedondongmasam::CafeError` menyatukan error untuk pemakai facade.
- Konsumen memetakan: validasi → 422, tidak ditemukan → 404, konflik/stok kurang →
  409, terlarang → 403, lainnya → 500. Pemetaan ini tidak ada di package domain.

### 6.6 Event

Event domain dipakai untuk efek samping yang tidak boleh membalik dependency:

| Event | Diterbitkan | Didengar |
| --- | --- | --- |
| `OrderPaid` | `lecibangkok` | konsumen: struk, notifikasi, laporan |
| `OrderFulfilled` | `lecibangkok` | konsumen: laporan stok |
| `OrderRefunded` | `lecibangkok` | konsumen: laporan |
| `ShiftClosed` | `jeruknipis` | konsumen: laporan kas |
| `StockLow` | konsumen (job laporan) | konsumen: notifikasi |

Efek yang harus ikut transaksi tidak lewat event. Contoh: `leci.fulfill` memanggil
`markisa.earn` secara langsung di dalam transaksi, bukan menunggu event.

Event dikirim after-commit. Listener tidak boleh mengubah data yang sudah di-commit
tanpa transaksi sendiri.

---

## 7. Rincian package

### 7.1 `dukupalembang-laravel` — uang

Tidak punya tabel domain. Package tetap package `laravel-rust` turunan
`everything-laravel-rust`: mempertahankan `ServiceProvider`, dependency `laravel-rust`,
dan `playground/`, dengan migrasi kosong.

Tipe:

- `Currency { code, exponent }`
- `Money { amount, currency }`
- `TaxRate { basis_points }` — 11% = 1100
- `Rounding` — `HalfUp`, `HalfEven`, `Down`, `Up`
- `TaxMode` — `Inclusive`, `Exclusive`
- `Allocation` — hasil pembagian diskon per baris

Operasi:

```rust
impl Money {
    pub fn add(&self, other: &Money) -> Result<Money, DukuError>;
    pub fn sub(&self, other: &Money) -> Result<Money, DukuError>;
    pub fn mul_quantity(&self, quantity: i64) -> Result<Money, DukuError>;
    pub fn mul_bps(&self, basis_points: i64, rounding: Rounding) -> Result<Money, DukuError>;
    pub fn tax(&self, rate: TaxRate, mode: TaxMode, rounding: Rounding) -> Result<Money, DukuError>;
    pub fn allocate(&self, weights: &[i64]) -> Result<Vec<Money>, DukuError>;
    pub fn format(&self) -> String;
}
```

Invarian:

- `allocate` selalu berjumlah tepat sama dengan `self`.
- Diskon per baris tidak pernah melebihi subtotal baris.
- `sub` tidak pernah menghasilkan saldo negatif untuk total order.
- Overflow diperiksa, bukan dibungkus.

Test:

- Property test: jumlah alokasi selalu sama.
- Property test: pajak inklusif + net = total.
- Kasus mata uang 0, 2, dan 3 desimal.
- Kasus pembulatan tepat di 0,5.

### 7.2 `sawomatang-laravel` — satuan

Tidak punya tabel.

Tipe:

- `Dimension` — `Mass`, `Volume`, `Count`, `Time`, `Length`
- `UnitCode` — string, mis. `g`, `kg`, `ml`, `l`, `pcs`
- `Unit { code, dimension, factor }`
- `Factor { numerator, denominator }`
- `Quantity { amount, unit }`
- `UnitRegistry`

Operasi:

```rust
impl Quantity {
    pub fn convert_to(&self, unit: &Unit, rounding: Rounding) -> Result<Quantity, SawoError>;
    pub fn add(&self, other: &Quantity) -> Result<Quantity, SawoError>;
    pub fn sub(&self, other: &Quantity) -> Result<Quantity, SawoError>;
    pub fn scale(&self, factor: Factor, rounding: Rounding) -> Result<Quantity, SawoError>;
    pub fn to_base(&self, registry: &UnitRegistry) -> Result<i64, SawoError>;
}
```

Invarian:

- Faktor selalu positif.
- Konversi hanya dalam dimensi yang sama.
- `kg` ke `g` tepat 1000, bukan 999.999.
- Pembulatan terjadi sekali di akhir, bukan di setiap langkah.

Test:

- Round-trip convert.
- Konversi resep dari kg ke g.
- Penolakan dimensi campur.

### 7.3 `salakbali-laravel` — kontak

Tabel: `salak_contacts`.

| Kolom | Tipe | Aturan |
| --- | --- | --- |
| `id` | integer | primary key |
| `kind` | string | `customer`, `supplier`, `staff` |
| `display_name` | string | wajib |
| `email` | string nullable | unik jika diisi |
| `phone` | string nullable | |
| `tax_id` | string nullable | |
| `address` | text nullable | |
| `external_ref` | string nullable | integrasi luar |
| `active` | boolean | default true |
| `created_at`, `updated_at` | timestamp | |

Service:

```rust
pub struct Contacts;

impl Contacts {
    pub async fn create(&self, input: NewContact) -> Result<Contact, SalakError>;
    pub async fn update(&self, id: i64, input: UpdateContact) -> Result<Contact, SalakError>;
    pub async fn find(&self, id: i64) -> Result<Option<Contact>, SalakError>;
    pub async fn by_kind(&self, kind: ContactKind, query: ContactQuery) -> Result<Vec<Contact>, SalakError>;
    pub async fn deactivate(&self, id: i64) -> Result<(), SalakError>;
}
```

Aturan:

- `email` unik per kind, bukan global, karena supplier dan customer bisa berbagi email.
- Menghapus kontak tidak dianjurkan; gunakan `active = false`.
- Tidak ada tabel staf terpisah; staf adalah kontak dengan `kind = staff`.

### 7.4 `nanasmadu-laravel` — item master, katalog, harga

Tabel:

- `nanas_items`
- `nanas_products`
- `nanas_variants`
- `nanas_modifier_groups`
- `nanas_modifiers`
- `nanas_prices`

#### `nanas_items`

| Kolom | Tipe | Aturan |
| --- | --- | --- |
| `id` | integer | primary key |
| `key` | string | unik, stabil, dipakai di ledger |
| `name` | string | |
| `kind` | string | `ingredient`, `product` |
| `base_unit` | string | kode satuan `sawomatang` |
| `ledger_key` | string nullable | wajib untuk ingredient dan stocked product |
| `active` | boolean | |
| `created_at`, `updated_at` | timestamp | |

#### `nanas_products`

| Kolom | Tipe | Aturan |
| --- | --- | --- |
| `id` | integer | primary key |
| `item_id` | integer | unik, referensi `nanas_items` |
| `category` | string | |
| `description` | text nullable | |
| `stock_mode` | string | `prepared`, `stocked`, `service` |
| `taxable` | boolean | |
| `service_chargeable` | boolean | |
| `active` | boolean | |
| `created_at`, `updated_at` | timestamp | |

#### `nanas_variants`

| Kolom | Tipe | Aturan |
| --- | --- | --- |
| `id` | integer | primary key |
| `product_id` | integer | referensi `nanas_products` |
| `key` | string | unik per produk |
| `name` | string | mis. `Large`, `Hot` |
| `sort` | integer | |
| `active` | boolean | |

#### `nanas_modifier_groups`

| Kolom | Tipe | Aturan |
| --- | --- | --- |
| `id` | integer | primary key |
| `key` | string | unik |
| `name` | string | mis. `Milk`, `Extra Shot` |
| `min_select` | integer | default 0 |
| `max_select` | integer | default 1 |
| `required` | boolean | |
| `active` | boolean | |

#### `nanas_modifiers`

| Kolom | Tipe | Aturan |
| --- | --- | --- |
| `id` | integer | primary key |
| `group_id` | integer | referensi `nanas_modifier_groups` |
| `key` | string | unik per group |
| `name` | string | |
| `price_delta` | integer | minor unit |
| `currency` | string | |
| `active` | boolean | |

#### `nanas_prices`

| Kolom | Tipe | Aturan |
| --- | --- | --- |
| `id` | integer | primary key |
| `product_id` | integer | referensi `nanas_products` |
| `variant_id` | integer nullable | null = semua varian |
| `outlet_key` | string nullable | null = semua outlet |
| `channel` | string | `dine_in`, `takeaway`, `delivery` |
| `amount` | integer | minor unit |
| `currency` | string | |
| `starts_at` | timestamp nullable | |
| `ends_at` | timestamp nullable | |
| `created_at`, `updated_at` | timestamp | |

Index: `(product_id, variant_id, outlet_key, channel, starts_at)`.

Service:

```rust
pub struct Catalog;

impl Catalog {
    pub async fn create_item(&self, input: NewItem) -> Result<Item, NanasError>;
    pub async fn create_product(&self, input: NewProduct) -> Result<Product, NanasError>;
    pub async fn add_variant(&self, product_id: i64, input: NewVariant) -> Result<Variant, NanasError>;
    pub async fn set_price(&self, input: NewPrice) -> Result<Price, NanasError>;
    pub async fn resolve_price(
        &self,
        product_id: i64,
        variant_id: Option<i64>,
        outlet_key: &str,
        channel: Channel,
        at: Timestamp,
    ) -> Result<Money, NanasError>;
    pub async fn menu(&self, outlet_key: &str, at: Timestamp) -> Result<Vec<MenuEntry>, NanasError>;
}
```

Aturan harga:

1. Cari kombinasi paling spesifik: varian + outlet + channel.
2. Lalu produk + outlet + channel.
3. Lalu produk + null outlet + channel.
4. Jika tidak ada, error `PriceNotFound`.
5. Hanya baris dengan `starts_at <= at < ends_at` yang dihitung.
6. Mata uang harga harus sama dengan mata uang outlet.

Aturan item:

- `key` tidak boleh berubah setelah ada movement.
- `ledger_key` tidak boleh berubah setelah ada movement.
- `stock_mode = prepared` tidak boleh punya `ledger_key`.
- `stock_mode = stocked` wajib punya `ledger_key`.
- `stock_mode = service` tidak boleh punya `ledger_key`.

### 7.5 `pisangambon-laravel` — resep

Tabel:

- `pisang_recipes`
- `pisang_recipe_lines`
- `pisang_modifier_effects`

#### `pisang_recipes`

| Kolom | Tipe | Aturan |
| --- | --- | --- |
| `id` | integer | primary key |
| `key` | string | unik |
| `name` | string | |
| `product_item_id` | integer | item produk |
| `variant_id` | integer nullable | resep khusus varian |
| `version` | integer | naik saat ada perubahan |
| `output_item_id` | integer | item yang dihasilkan |
| `output_quantity` | integer | dalam `output_unit` |
| `output_unit` | string | kode satuan |
| `yield_bps` | integer | 10000 = 100% |
| `active` | boolean | |
| `effective_from` | timestamp | |
| `effective_to` | timestamp nullable | |
| `created_at`, `updated_at` | timestamp | |

#### `pisang_recipe_lines`

| Kolom | Tipe | Aturan |
| --- | --- | --- |
| `id` | integer | primary key |
| `recipe_id` | integer | referensi `pisang_recipes` |
| `item_id` | integer | bahan |
| `quantity` | integer | dalam `unit` |
| `unit` | string | kode satuan |
| `waste_bps` | integer | default 0 |
| `stage` | string | `prep`, `final` |
| `optional` | boolean | default false |

#### `pisang_modifier_effects`

| Kolom | Tipe | Aturan |
| --- | --- | --- |
| `id` | integer | primary key |
| `recipe_id` | integer | referensi `pisang_recipes` |
| `modifier_id` | integer | referensi `nanas_modifiers` |
| `item_id` | integer | bahan yang berubah |
| `quantity_delta` | integer | boleh negatif |
| `unit` | string | kode satuan |

Service:

```rust
pub struct Recipes;

impl Recipes {
    pub async fn create_version(&self, input: NewRecipe) -> Result<Recipe, PisangError>;
    pub async fn activate(&self, recipe_id: i64) -> Result<Recipe, PisangError>;
    pub async fn resolve(
        &self,
        product_item_id: i64,
        variant_id: Option<i64>,
        at: Timestamp,
    ) -> Result<Option<Recipe>, PisangError>;
    pub async fn explode(
        &self,
        recipe_id: i64,
        output_quantity: i64,
        modifier_ids: &[i64],
        expand_subrecipes: bool,
    ) -> Result<Explosion, PisangError>;
}
```

Ledakan resep:

1. Ambil versi resep aktif pada `at`.
2. Hitung faktor: `output_quantity / recipe.output_quantity`.
3. Untuk setiap baris: `quantity * faktor`.
4. Terapkan waste: `quantity * (10000 + waste_bps) / 10000`.
5. Terapkan yield: `quantity * 10000 / yield_bps`.
6. Tambahkan efek modifier.
7. Jika `expand_subrecipes`, ulangi untuk baris yang item-nya punya resep aktif.
8. Gabungkan baris dengan item dan satuan yang sama.
9. Konversi ke satuan dasar.
10. Kembalikan `Explosion { lines, warnings }`.

Aturan:

- Siklus resep ditolak dengan `RecipeCycle`.
- Kedalaman maksimal 8.
- Jumlah akhir tidak boleh negatif.
- `output_quantity` harus positif.
- `yield_bps` harus 1–10000.
- `waste_bps` harus 0–10000.

Contoh:

```text
Resep Latte (output 1 pcs):
  espresso  30 ml
  milk      150 ml  waste 5%
  cup        1 pcs

Pesan 2 Latte + extra shot:
  espresso  60 ml + 30 ml (modifier)
  milk      315 ml  (150 * 2 * 1.05)
  cup        2 pcs
```

### 7.6 `manggagedong-laravel` — dapur dan prep

Tabel:

- `mangga_batches`
- `mangga_batch_movements`
- `mangga_fulfillments`
- `mangga_fulfillment_lines`
- `mangga_waste`

#### `mangga_batches`

Batch adalah produksi terencana, mis. menyeduh 5 liter cold brew.

| Kolom | Tipe | Aturan |
| --- | --- | --- |
| `id` | integer | primary key |
| `key` | string | unik |
| `recipe_id` | integer | versi resep yang dipakai |
| `output_item_id` | integer | |
| `output_quantity` | integer | satuan dasar |
| `outlet_key` | string | |
| `status` | string | `planned`, `in_progress`, `completed`, `cancelled` |
| `started_at` | timestamp nullable | |
| `completed_at` | timestamp nullable | |
| `reference` | string nullable | |
| `created_at`, `updated_at` | timestamp | |

#### `mangga_batch_movements`

| Kolom | Tipe | Aturan |
| --- | --- | --- |
| `id` | integer | primary key |
| `batch_id` | integer | referensi batch |
| `item_id` | integer | |
| `quantity` | integer | satuan dasar, bertanda |
| `kind` | string | `prep_in`, `prep_out` |
| `movement_id` | integer nullable | ID movement `jambubiji` |
| `created_at` | timestamp | |

#### `mangga_fulfillments`

Fulfillment adalah konsumsi resep untuk satu baris order, tanpa membuat batch.

| Kolom | Tipe | Aturan |
| --- | --- | --- |
| `id` | integer | primary key |
| `key` | string | unik |
| `recipe_id` | integer | versi resep yang dipakai |
| `order_key` | string | referensi order |
| `order_line_id` | integer | referensi baris order |
| `outlet_key` | string | |
| `quantity` | integer | jumlah porsi |
| `status` | string | `done`, `reversed` |
| `created_at`, `updated_at` | timestamp | |

#### `mangga_fulfillment_lines`

| Kolom | Tipe | Aturan |
| --- | --- | --- |
| `id` | integer | primary key |
| `fulfillment_id` | integer | referensi fulfillment |
| `item_id` | integer | bahan |
| `quantity` | integer | satuan dasar |
| `movement_id` | integer nullable | ID movement `jambubiji` |
| `created_at` | timestamp | |

#### `mangga_waste`

| Kolom | Tipe | Aturan |
| --- | --- | --- |
| `id` | integer | primary key |
| `key` | string | unik |
| `item_id` | integer | |
| `quantity` | integer | satuan dasar |
| `outlet_key` | string | |
| `reason` | string | `expired`, `damaged`, `spillage`, `test` |
| `reference` | string nullable | |
| `movement_id` | integer nullable | ID movement `jambubiji` |
| `created_at` | timestamp | |

Service:

```rust
pub struct Kitchen;

impl Kitchen {
    pub async fn plan(&self, input: NewBatch) -> Result<PrepBatch, ManggaError>;
    pub async fn start(&self, batch_id: i64) -> Result<PrepBatch, ManggaError>;
    pub async fn complete(&self, batch_id: i64, idempotency_key: &str) -> Result<BatchResult, ManggaError>;
    pub async fn fulfill(&self, input: FulfillOrderLine) -> Result<Fulfillment, ManggaError>;
    pub async fn reverse_fulfillment(&self, fulfillment_id: i64) -> Result<(), ManggaError>;
    pub async fn record_waste(&self, input: NewWaste) -> Result<Waste, ManggaError>;
}
```

Aturan:

- `complete` memakai satu transaksi luar.
- Konsumsi bahan memakai `jambubiji.apply` negatif dengan kind `prep_out`.
- Output batch memakai `jambubiji.apply` positif dengan kind `prep_in`.
- `fulfill` mengonsumsi bahan dengan kind `sale`.
- `reverse_fulfillment` mengembalikan bahan dengan kind `refund` dan menandai
  fulfillment `reversed`. Ini dipakai saat refund.
- `record_waste` memakai kind `waste`.
- Semua movement menyimpan `movement_id` agar bisa diaudit.
- Tidak ada saldo stok di tabel `mangga_*`.

### 7.7 `jeruknipis-laravel` — outlet, register, shift

Tabel:

- `jeruk_outlets`
- `jeruk_registers`
- `jeruk_shifts`
- `jeruk_cash_counts`
- `jeruk_cash_movements`

#### `jeruk_outlets`

| Kolom | Tipe | Aturan |
| --- | --- | --- |
| `id` | integer | primary key |
| `key` | string | unik |
| `name` | string | |
| `timezone` | string | IANA |
| `currency` | string | |
| `tax_rate_bps` | integer | default outlet |
| `service_charge_bps` | integer | default outlet |
| `active` | boolean | |
| `created_at`, `updated_at` | timestamp | |

#### `jeruk_registers`

| Kolom | Tipe | Aturan |
| --- | --- | --- |
| `id` | integer | primary key |
| `outlet_id` | integer | referensi outlet |
| `key` | string | unik per outlet |
| `name` | string | |
| `active` | boolean | |

#### `jeruk_shifts`

| Kolom | Tipe | Aturan |
| --- | --- | --- |
| `id` | integer | primary key |
| `key` | string | unik |
| `outlet_id` | integer | |
| `register_id` | integer | |
| `staff_contact_id` | integer | kontak staf |
| `status` | string | `open`, `closed` |
| `opened_at` | timestamp | |
| `closed_at` | timestamp nullable | |
| `opening_float` | integer | minor unit |
| `expected_cash` | integer | minor unit |
| `counted_cash` | integer nullable | minor unit |
| `difference` | integer nullable | minor unit |
| `created_at`, `updated_at` | timestamp | |

#### `jeruk_cash_counts`

| Kolom | Tipe | Aturan |
| --- | --- | --- |
| `id` | integer | primary key |
| `shift_id` | integer | |
| `kind` | string | `opening`, `closing`, `spot` |
| `denomination` | integer | minor unit |
| `count` | integer | |
| `created_at` | timestamp | |

#### `jeruk_cash_movements`

| Kolom | Tipe | Aturan |
| --- | --- | --- |
| `id` | integer | primary key |
| `shift_id` | integer | |
| `kind` | string | `sale`, `refund`, `payout`, `drop`, `float` |
| `amount` | integer | minor unit, bertanda |
| `reference` | string nullable | |
| `created_at` | timestamp | |

Service:

```rust
pub struct Outlets;

impl Outlets {
    pub async fn create(&self, input: NewOutlet) -> Result<Outlet, JerukError>;
    pub async fn open_register(&self, outlet_id: i64, input: NewRegister) -> Result<Register, JerukError>;
    pub async fn open_shift(&self, input: OpenShift) -> Result<Shift, JerukError>;
    pub async fn record_cash(&self, shift_id: i64, input: CashMovement) -> Result<(), JerukError>;
    pub async fn close_shift(&self, shift_id: i64, counted_cash: i64) -> Result<ShiftSummary, JerukError>;
}
```

Aturan:

- Hanya satu shift `open` per register. Dicek dengan row lock pada register.
- `expected_cash = opening_float + sum(cash_movements)`.
- `difference = counted_cash - expected_cash`.
- Shift tidak bisa ditutup jika masih ada order yang belum `paid`, `fulfilled`, atau
  `void`. Pengecekan ini dilakukan `lecibangkok` sebelum memanggil `close_shift`, karena
  `jeruknipis` tidak boleh bergantung pada `lecibangkok`.
- `lecibangkok` mencatat `sale` dan `refund` tunai ke `jeruk.record_cash` dalam transaksi
  yang sama.

### 7.8 `sirsakratu-laravel` — pembelian

Tabel:

- `sirsak_purchase_orders`
- `sirsak_po_lines`
- `sirsak_receipts`
- `sirsak_receipt_lines`
- `sirsak_bills`
- `sirsak_bill_payments`

#### `sirsak_purchase_orders`

| Kolom | Tipe | Aturan |
| --- | --- | --- |
| `id` | integer | primary key |
| `key` | string | unik |
| `supplier_contact_id` | integer | kontak supplier |
| `outlet_key` | string | tujuan |
| `status` | string | `draft`, `ordered`, `partial`, `received`, `cancelled` |
| `currency` | string | |
| `ordered_at` | timestamp nullable | |
| `expected_at` | timestamp nullable | |
| `notes` | text nullable | |
| `created_at`, `updated_at` | timestamp | |

#### `sirsak_po_lines`

| Kolom | Tipe | Aturan |
| --- | --- | --- |
| `id` | integer | primary key |
| `po_id` | integer | |
| `item_id` | integer | item `nanasmadu` |
| `quantity` | integer | dalam `unit` |
| `unit` | string | |
| `unit_price` | integer | minor unit |
| `line_total` | integer | minor unit |
| `received_quantity` | integer | satuan dasar |
| `created_at`, `updated_at` | timestamp | |

#### `sirsak_receipts`

| Kolom | Tipe | Aturan |
| --- | --- | --- |
| `id` | integer | primary key |
| `key` | string | unik |
| `po_id` | integer | |
| `outlet_key` | string | |
| `received_at` | timestamp | |
| `status` | string | `draft`, `posted` |
| `notes` | text nullable | |
| `created_at`, `updated_at` | timestamp | |

#### `sirsak_receipt_lines`

| Kolom | Tipe | Aturan |
| --- | --- | --- |
| `id` | integer | primary key |
| `receipt_id` | integer | |
| `po_line_id` | integer | |
| `item_id` | integer | |
| `quantity` | integer | dalam `unit` |
| `unit` | string | |
| `accepted_quantity` | integer | satuan dasar |
| `rejected_quantity` | integer | satuan dasar |
| `unit_cost` | integer | minor unit per satuan dasar |
| `movement_id` | integer nullable | ID movement `jambubiji` |
| `created_at` | timestamp | |

#### `sirsak_bills`

| Kolom | Tipe | Aturan |
| --- | --- | --- |
| `id` | integer | primary key |
| `key` | string | unik |
| `supplier_contact_id` | integer | |
| `po_id` | integer nullable | |
| `amount` | integer | minor unit |
| `currency` | string | |
| `due_at` | timestamp | |
| `status` | string | `open`, `partial`, `paid`, `void` |
| `created_at`, `updated_at` | timestamp | |

#### `sirsak_bill_payments`

| Kolom | Tipe | Aturan |
| --- | --- | --- |
| `id` | integer | primary key |
| `bill_id` | integer | |
| `amount` | integer | minor unit |
| `paid_at` | timestamp | |
| `reference` | string nullable | |

Service:

```rust
pub struct Procurement;

impl Procurement {
    pub async fn create_po(&self, input: NewPurchaseOrder) -> Result<PurchaseOrder, SirsakError>;
    pub async fn order(&self, po_id: i64) -> Result<PurchaseOrder, SirsakError>;
    pub async fn receive(&self, input: NewReceipt) -> Result<ReceiptResult, SirsakError>;
    pub async fn create_bill(&self, input: NewBill) -> Result<Bill, SirsakError>;
    pub async fn pay_bill(&self, bill_id: i64, amount: i64, reference: Option<&str>) -> Result<Bill, SirsakError>;
}
```

Aturan penerimaan:

1. Hanya PO `ordered` atau `partial` yang bisa diterima.
2. `accepted_quantity + rejected_quantity <= sisa quantity PO line`.
3. `accepted_quantity` menulis `jambubiji.apply` positif:
   - item: `nanas_items.ledger_key`
   - location: `store:<outlet_key>` atau `outlet:<key>`
   - kind: `receive`
   - reference: `po:<key>`
   - idempotency: `sirsakratu:receipt:<receipt_key>:line:<receipt_line_id>`
4. `rejected_quantity` tidak menulis movement. Barang ditolak tidak pernah masuk stok.
5. Status PO menjadi `partial` atau `received` berdasarkan total diterima.
6. `unit_cost` disimpan di receipt line. COGS dihitung dari sini, bukan dari harga jual.

### 7.9 `markisaungu-laravel` — loyalitas

Tabel:

- `markisa_tiers`
- `markisa_members`
- `markisa_point_entries`

#### `markisa_tiers`

| Kolom | Tipe | Aturan |
| --- | --- | --- |
| `id` | integer | primary key |
| `name` | string | |
| `threshold_points` | integer | |
| `earn_bps` | integer | default 100 |
| `benefits` | json | |
| `active` | boolean | |

#### `markisa_members`

| Kolom | Tipe | Aturan |
| --- | --- | --- |
| `id` | integer | primary key |
| `contact_id` | integer | unik |
| `code` | string | unik |
| `tier_id` | integer nullable | |
| `points_balance` | integer | cache, dihitung ulang dari entries |
| `joined_at` | timestamp | |
| `active` | boolean | |
| `created_at`, `updated_at` | timestamp | |

#### `markisa_point_entries`

| Kolom | Tipe | Aturan |
| --- | --- | --- |
| `id` | integer | primary key |
| `member_id` | integer | |
| `delta` | integer | positif earn, negatif redeem/expire |
| `kind` | string | `earn`, `redeem`, `expire`, `adjust` |
| `reason` | string | |
| `reference` | string nullable | |
| `order_key` | string nullable | |
| `expires_at` | timestamp nullable | |
| `idempotency_key` | string nullable | unik |
| `created_at` | timestamp | |

Service:

```rust
pub struct Loyalty;

impl Loyalty {
    pub async fn enroll(&self, contact_id: i64, code: &str) -> Result<Member, MarkisaError>;
    pub async fn earn(&self, input: EarnPoints) -> Result<PointEntry, MarkisaError>;
    pub async fn redeem(&self, input: RedeemPoints) -> Result<PointEntry, MarkisaError>;
    pub async fn balance(&self, member_id: i64) -> Result<i64, MarkisaError>;
    pub async fn evaluate_tier(&self, member_id: i64) -> Result<Tier, MarkisaError>;
    pub async fn expire(&self, at: Timestamp) -> Result<usize, MarkisaError>;
}
```

Aturan:

- Poin adalah integer, bukan uang.
- `earn` dan `redeem` menerima idempotency key.
- `redeem` menolak jika saldo kurang.
- `points_balance` adalah cache; sumber kebenaran adalah jumlah `point_entries`.
- `expire` dijalankan schedule harian, menulis entry `expire`.
- Tier dihitung dari total poin earn seumur hidup, bukan saldo.
- `markisaungu` tidak tahu order; `lecibangkok` yang memanggil.

### 7.10 `lecibangkok-laravel` — order dan kasir

Tabel:

- `leci_orders`
- `leci_order_lines`
- `leci_line_modifiers`
- `leci_payments`
- `leci_refunds`
- `leci_order_discounts`
- `leci_order_events`

#### `leci_orders`

| Kolom | Tipe | Aturan |
| --- | --- | --- |
| `id` | integer | primary key |
| `key` | string | unik, ULID |
| `outlet_id` | integer | |
| `register_id` | integer | |
| `shift_id` | integer | |
| `customer_contact_id` | integer nullable | |
| `member_id` | integer nullable | |
| `status` | string | lihat state machine |
| `channel` | string | `dine_in`, `takeaway`, `delivery` |
| `currency` | string | |
| `subtotal` | integer | minor unit |
| `discount_total` | integer | minor unit |
| `service_total` | integer | minor unit |
| `tax_total` | integer | minor unit |
| `rounding_total` | integer | minor unit |
| `grand_total` | integer | minor unit |
| `paid_total` | integer | minor unit |
| `change_total` | integer | minor unit |
| `points_earned` | integer | |
| `points_redeemed` | integer | |
| `notes` | text nullable | |
| `opened_at` | timestamp | |
| `confirmed_at` | timestamp nullable | |
| `paid_at` | timestamp nullable | |
| `fulfilled_at` | timestamp nullable | |
| `voided_at` | timestamp nullable | |
| `created_at`, `updated_at` | timestamp | |

#### `leci_order_lines`

| Kolom | Tipe | Aturan |
| --- | --- | --- |
| `id` | integer | primary key |
| `order_id` | integer | |
| `product_item_id` | integer | |
| `variant_id` | integer nullable | |
| `recipe_id` | integer nullable | versi yang dipakai |
| `quantity` | integer | |
| `unit_price` | integer | minor unit |
| `line_subtotal` | integer | minor unit |
| `line_discount` | integer | minor unit |
| `line_service` | integer | minor unit |
| `line_tax` | integer | minor unit |
| `line_total` | integer | minor unit |
| `status` | string | `active`, `void`, `refunded` |
| `notes` | text nullable | |

#### `leci_line_modifiers`

| Kolom | Tipe | Aturan |
| --- | --- | --- |
| `id` | integer | primary key |
| `line_id` | integer | |
| `modifier_id` | integer | |
| `quantity` | integer | default 1 |
| `price_delta` | integer | minor unit |

#### `leci_payments`

| Kolom | Tipe | Aturan |
| --- | --- | --- |
| `id` | integer | primary key |
| `order_id` | integer | |
| `method` | string | `cash`, `card`, `qris`, `transfer`, `other` |
| `amount` | integer | minor unit |
| `currency` | string | |
| `reference` | string nullable | |
| `status` | string | `captured`, `void`, `refunded` |
| `paid_at` | timestamp | |
| `idempotency_key` | string nullable | unik |

#### `leci_refunds`

| Kolom | Tipe | Aturan |
| --- | --- | --- |
| `id` | integer | primary key |
| `order_id` | integer | |
| `payment_id` | integer nullable | |
| `amount` | integer | minor unit |
| `reason` | string | |
| `status` | string | `pending`, `done`, `void` |
| `refunded_at` | timestamp nullable | |
| `idempotency_key` | string nullable | unik |

#### `leci_order_discounts`

| Kolom | Tipe | Aturan |
| --- | --- | --- |
| `id` | integer | primary key |
| `order_id` | integer | |
| `coupon_id` | integer nullable | |
| `code` | string nullable | |
| `amount` | integer | minor unit |
| `currency` | string | |
| `redemption_id` | integer nullable | |
| `revoked_at` | timestamp nullable | |
| `created_at` | timestamp | |

#### `leci_order_events`

| Kolom | Tipe | Aturan |
| --- | --- | --- |
| `id` | integer | primary key |
| `order_id` | integer | |
| `kind` | string | `opened`, `confirmed`, `paid`, `fulfilled`, `void`, `refunded` |
| `payload` | json nullable | |
| `created_at` | timestamp | |

Service:

```rust
pub struct Cashier;

impl Cashier {
    pub async fn open(&self, input: NewOrder) -> Result<Order, LeciError>;
    pub async fn add_line(&self, order_id: i64, input: AddLine) -> Result<OrderLine, LeciError>;
    pub async fn apply_coupon(&self, order_id: i64, code: &str, redeemer: Option<Redeemer>) -> Result<AppliedDiscount, LeciError>;
    pub async fn confirm(&self, order_id: i64, idempotency_key: &str) -> Result<Order, LeciError>;
    pub async fn pay(&self, order_id: i64, input: Payment) -> Result<Payment, LeciError>;
    pub async fn fulfill(&self, order_id: i64, idempotency_key: &str) -> Result<FulfillmentResult, LeciError>;
    pub async fn void(&self, order_id: i64, reason: &str) -> Result<Order, LeciError>;
    pub async fn refund(&self, order_id: i64, input: Refund) -> Result<Refund, LeciError>;
    pub async fn totals(&self, order_id: i64) -> Result<OrderTotals, LeciError>;
}
```

State machine:

```text
draft ──confirm──> confirmed ──pay lunas──> paid ──fulfill──> fulfilled
  │                   │                      │                  │
  └──────void─────────┴──────────void────────┴──────void────────┘
                                      │
                                      └──refund──> partially_refunded / refunded
```

Aturan transisi:

- `draft` hanya boleh menambah baris, diskon, dan confirm.
- `confirmed` hanya boleh membayar, void, atau menambah pembayaran.
- `paid` hanya boleh fulfill, void (dengan alasan), atau refund.
- `fulfilled` hanya boleh refund.
- `void` dan `refunded` final.
- Setiap transisi menulis `leci_order_events`.

Perhitungan total:

1. `subtotal = sum(line_subtotal)`.
2. Diskon order dialokasikan ke baris lewat `dukupalembang::allocate`.
3. `line_service = (line_subtotal - line_discount) * service_bps`.
4. `line_tax` dihitung sesuai `TaxMode` produk.
5. `grand_total = subtotal - discount + service + tax + rounding`.
6. `paid_total = sum(payment captured)`.
7. `change_total = max(0, paid_total - grand_total)`.

Reservasi stok:

- Default: tidak ada claim saat `confirm`; stok dikonsumsi saat `fulfill`.
- Mode aman: `confirm` membuat claim `[now, now + hold_duration)` dengan owner
  `order:<key>` untuk setiap item yang dibutuhkan. `fulfill` memakai `consume`.
  `void` memakai `release`.
- Mode dipilih lewat config `reservation_mode`: `none` atau `claim`.
- Untuk kafe dengan waktu penyajian pendek, default `none`.
- Untuk order online atau pre-order, `claim` dianjurkan.

Fulfillment:

- Untuk setiap baris:
  - `stock_mode = prepared`: panggil `mangga.fulfill` dengan `recipe_id` yang sudah
    dipin di baris.
  - `stock_mode = stocked`: panggil `jambubiji.apply` negatif dengan kind `sale`.
  - `stock_mode = service`: tidak ada movement.
- `fulfill` harus idempotent. Jika dipanggil ulang, kembalikan hasil yang sama.
- Jika stok kurang, seluruh transaksi rollback dan order tetap `paid`.

Void:

- Hanya sebelum `fulfilled`.
- Release claim jika ada.
- Revoke diskon jika sudah redeem.
- Tidak ada movement stok karena stok belum dikonsumsi.
- Tulis event `void`.

Refund:

- Refund penuh atau per baris.
- `mangga.reverse_fulfillment` untuk baris prepared.
- `jambubiji.apply` positif untuk baris stocked.
- `nanasmuda.revoke` untuk diskon.
- `markisaungu` reverse poin earn dan kembalikan poin redeem.
- Refund tunai mencatat `jeruk.record_cash` negatif.
- Status order menjadi `partially_refunded` atau `refunded`.

### 7.11 `kedondongmasam-laravel` — orkestrasi

Isi:

- `KedondongServiceProvider` untuk config dan facade `Cafe`.
- `pub fn register(providers: &mut laravel::foundation::Providers)` yang mendaftarkan
  semua provider package dengan urutan aman.
- Modul re-export:

```rust
pub mod money { pub use dukupalembang_laravel::*; }
pub mod units { pub use sawomatang_laravel::*; }
pub mod contacts { pub use salakbali_laravel::*; }
pub mod catalog { pub use nanasmadu_laravel::*; }
pub mod recipes { pub use pisangambon_laravel::*; }
pub mod kitchen { pub use manggagedong_laravel::*; }
pub mod outlets { pub use jeruknipis_laravel::*; }
pub mod procurement { pub use sirsakratu_laravel::*; }
pub mod loyalty { pub use markisaungu_laravel::*; }
pub mod orders { pub use lecibangkok_laravel::*; }
```

- `Cafe` facade:

```rust
pub struct Cafe;

impl Cafe {
    pub async fn open_order(&self, input: NewOrder) -> Result<Order, CafeError>;
    pub async fn checkout(&self, order_id: i64, payment: Payment) -> Result<Order, CafeError>;
    pub async fn fulfill(&self, order_id: i64, idempotency_key: &str) -> Result<FulfillmentResult, CafeError>;
    pub async fn receive_stock(&self, input: NewReceipt) -> Result<ReceiptResult, CafeError>;
    pub async fn produce(&self, input: NewBatch) -> Result<BatchResult, CafeError>;
    pub async fn close_shift(&self, shift_id: i64, counted_cash: i64) -> Result<ShiftSummary, CafeError>;
}
```

- Config:

```rust
#[derive(Clone, Debug, Section)]
pub struct KedondongConfig {
    #[env("KEDONDONG_CURRENCY", default = "IDR")]
    pub currency: String,
    #[env("KEDONDONG_TAX_RATE_BPS", default = "1100")]
    pub tax_rate_bps: i64,
    #[env("KEDONDONG_SERVICE_CHARGE_BPS", default = "0")]
    pub service_charge_bps: i64,
    #[env("KEDONDONG_ROUNDING", default = "half_up")]
    pub rounding: String,
    #[env("KEDONDONG_RESERVATION_MODE", default = "none")]
    pub reservation_mode: String,
    #[env("KEDONDONG_ORDER_HOLD_MINUTES", default = "15")]
    pub order_hold_minutes: i64,
}
```

Urutan registrasi provider:

```text
JambubijiServiceProvider
NanasmudaServiceProvider
SalakServiceProvider
NanasServiceProvider
PisangServiceProvider
JerukServiceProvider
SirsakServiceProvider
MarkisaServiceProvider
ManggaServiceProvider
LeciServiceProvider
KedondongServiceProvider
```

Package murni (`dukupalembang`, `sawomatang`) tidak punya provider. Jika nanti butuh config, baru
tambahkan.

---

## 8. Model data: aturan umum

1. Semua tabel punya prefix nama crate.
2. Tidak ada foreign key lintas package.
3. Foreign key dalam satu package wajib.
4. Semua uang memakai `integer` minor unit dan kolom `currency`.
5. Semua kuantitas memakai `integer` satuan dasar dan kolom `unit` bila perlu.
6. Semua tabel operasi punya `created_at`; tabel yang bisa berubah punya `updated_at`.
7. Semua key unik memakai `string` dan index unik.
8. Tidak ada kolom JSON untuk data yang perlu difilter; JSON hanya untuk payload
   audit atau benefit tier.
9. Tidak ada `ON DELETE CASCADE` lintas package.
10. Nama migration memakai prefix crate:

```text
2027_01_10_000100_salak_create_contacts_table.rs
2027_01_10_000200_nanas_create_items_table.rs
```

### 8.1 Tabel konsumen

Tabel framework milik proyek konsumen, bukan milik package:

- `users`
- `password_reset_tokens`
- `sessions`
- `jobs`
- `failed_jobs`
- `cache`
- `cache_locks`

Tabel domain tidak boleh berada di proyek konsumen. Jika sebuah tabel dibutuhkan dua
package, tabel itu milik package yang lebih rendah dan package lain mengaksesnya lewat
service.

---

## 9. Alur utama

### 9.1 Terima barang

```text
sirsak.create_po
  -> sirsak.order
  -> sirsak.receive
       -> validasi sisa PO
       -> jambubiji.apply(+accepted, kind=receive, ref=po)
       -> simpan movement_id
       -> update status PO
```

### 9.2 Produksi batch

```text
mangga.plan(recipe, output_quantity)
mangga.start(batch)
mangga.complete(batch)
  -> pisang.explode(recipe, output_quantity)
  -> untuk setiap bahan: jambubiji.apply(-qty, kind=prep_out)
  -> jambubiji.apply(+output, kind=prep_in)
  -> simpan movement_id
```

### 9.3 Penjualan

```text
leci.open
leci.add_line
  -> nanas.resolve_price
  -> duku line totals
leci.apply_coupon
  -> nanasmuda.redeem
  -> duku allocate
leci.confirm
  -> (opsional) jambubiji.claim
leci.pay
  -> simpan payment
  -> jika lunas, status paid
leci.fulfill
  -> prepared: mangga.fulfill
  -> stocked: jambubiji.apply(-qty, kind=sale)
  -> (opsional) jambubiji.consume
  -> markisa.earn
  -> status fulfilled
```

### 9.4 Refund

```text
leci.refund
  -> prepared: mangga.reverse_fulfillment
  -> stocked: jambubiji.apply(+qty, kind=refund)
  -> nanasmuda.revoke
  -> markisa reverse
  -> jeruk.record_cash(-amount) untuk tunai
  -> status partially_refunded / refunded
```

### 9.5 Tutup shift

```text
leci memastikan tidak ada order terbuka
jeruk.close_shift
  -> expected = opening_float + cash movements
  -> difference = counted - expected
  -> status closed
```

---

## 10. Aturan uang, pajak, dan pembulatan

### 10.1 Urutan perhitungan

1. Subtotal baris.
2. Diskon dialokasikan ke baris.
3. Service charge dihitung dari subtotal setelah diskon.
4. Pajak dihitung dari subtotal setelah diskon + service.
5. Pembulatan total.
6. Grand total.

### 10.2 Pajak

- `TaxMode::Exclusive`: pajak ditambahkan ke total.
- `TaxMode::Inclusive`: pajak sudah termasuk; net = total - pajak.
- Tarif disimpan di basis poin (1100 = 11%).
- Tarif default di outlet; produk bisa menimpa.
- Tidak ada aturan pajak bertingkat atau pajak daerah di fase 1.

### 10.3 Diskon

- Diskon order dialokasikan pro-rata ke baris.
- Sisa pembulatan diberikan ke baris terbesar (largest remainder).
- Diskon per baris tidak boleh melebihi subtotal baris.
- Diskon tidak boleh membuat grand total negatif.
- Diskon kupon dan diskon manual tidak digabung di fase 1; pilih salah satu.

### 10.4 Pembulatan

- Default `HalfUp`.
- Pembulatan dilakukan sekali di akhir per komponen pajak/service.
- `rounding_total` menyimpan selisih yang timbul dari pembulatan total.
- Laporan harus bisa menjelaskan selisih ini.

### 10.5 Mata uang

- Satu order satu mata uang.
- Harga produk harus sama dengan mata uang outlet.
- Pembayaran harus sama dengan mata uang order.
- Tidak ada konversi kurs di fase 1.

---

## 11. Aturan satuan dan resep

### 11.1 Satuan dasar

| Dimensi | Satuan dasar |
| --- | --- |
| Massa | gram |
| Volume | mililiter |
| Jumlah | pcs |
| Waktu | detik |
| Panjang | milimeter |

### 11.2 Resep

- Resep adalah definisi, bukan eksekusi.
- Resep tidak menyentuh `jambubiji`.
- Resep menghasilkan `Explosion` berisi kebutuhan bahan.
- Eksekusi dilakukan `manggagedong`.
- Versi resep immutable. Perubahan membuat versi baru.
- Order mem-pin `recipe_id` agar COGS historis tidak berubah.
- Sub-resep diperluas sampai kedalaman 8.
- Siklus ditolak.

### 11.3 Yield dan waste

- `yield_bps` = output / input × 10000.
- `waste_bps` = tambahan bahan / bahan bersih × 10000.
- Input = output × 10000 / yield_bps.
- Input = input × (10000 + waste_bps) / 10000.
- Semua pembulatan memakai `sawomatang` dan `dukupalembang` (untuk biaya).

### 11.4 Modifier

- Modifier menambah atau mengurangi bahan.
- `quantity_delta` boleh negatif, tetapi total akhir tidak boleh negatif.
- Modifier yang tidak punya efek bahan tetap menambah harga.
- Modifier wajib divalidasi terhadap `min_select` dan `max_select` di `nanasmadu`.

---

## 12. Batas integrasi dan konsumen

### 12.1 Batas cakupan

Repo berhenti di `kedondongmasam-laravel`. Yang tidak termasuk:

- HTTP route dan controller.
- UI, Inertia, React, Vite, atau template.
- Auth, sesi, dan login.
- Otorisasi, peran, dan middleware.
- Proyek aplikasi penuh `app/`.

Semua itu menjadi tanggung jawab proyek konsumen dan direncanakan terpisah setelah
package backend stabil. Alasannya: package domain tidak boleh bergantung pada model
user, peran, atau bentuk request HTTP.

### 12.2 Yang disediakan package

| Kontrak | Isi |
| --- | --- |
| Service | API async bertipe untuk setiap use case |
| Provider | `register(&mut Providers)` yang mendaftarkan semua provider |
| Config | `#[derive(Section)]` dengan env dan default |
| Migrasi | Migrasi asli per package, dijalankan `app.migrations().add(...)` |
| Event | Event domain after-commit untuk efek samping |
| Error | Enum error per package, tanpa status HTTP |
| Test helper | Setup database dan provider untuk test integrasi |

### 12.3 Yang menjadi tanggung jawab konsumen

| Tanggung jawab | Catatan |
| --- | --- |
| HTTP layer | Memetakan error ke status: 422, 404, 409, 403, 500 |
| Auth dan sesi | Tabel `users`, login, reset password |
| Otorisasi | Peran dan outlet diperiksa sebelum memanggil service |
| UI | Halaman POS, admin, laporan |
| Schedule | Memanggil `markisa.expire`, laporan, dan job lain |
| Queue | Membungkus operasi berat seperti render struk |
| Audit aktor | Menyimpan user yang melakukan aksi di tabel konsumen |

### 12.4 Aturan otorisasi

- Package tidak tahu user, peran, atau permission.
- Package menerima ID kontak staf (`staff_contact_id`) yang sudah divalidasi konsumen.
- Konsumen memeriksa akses outlet sebelum memanggil service yang menyentuh outlet itu.
- Jika nanti dibutuhkan, otorisasi masuk sebagai layer konsumen, bukan dependency
  package domain. Ini menjaga DAG tetap satu arah.

### 12.5 Event dan schedule

Event dikirim setelah commit. Konsumen mendaftarkan listener untuk:

| Event | Pemakai konsumen |
| --- | --- |
| `OrderPaid` | struk, notifikasi, laporan |
| `OrderFulfilled` | laporan stok |
| `OrderRefunded` | laporan, koreksi poin |
| `ShiftClosed` | laporan kas |
| `StockLow` | notifikasi pembelian |

Schedule tidak dimiliki package. Konsumen memanggil service pada jam yang dipilih:

| Panggilan | Saran jadwal |
| --- | --- |
| `markisa.expire(now)` | harian 02:00 |
| `leci.open_orders(outlet)` | dashboard, tiap request |
| laporan penjualan | harian 23:30 |
| laporan stok rendah | setiap 6 jam |

### 12.6 Contoh integrasi backend

```rust
use kedondongmasam_laravel::orders::{FulfillmentResult, Order, Payment};
use kedondongmasam_laravel::{register, Cafe, CafeError};

pub fn providers(providers: &mut laravel::foundation::Providers) {
    register(providers);
}

pub async fn checkout(
    cafe: &Cafe,
    order_id: i64,
    payment: Payment,
) -> Result<(Order, FulfillmentResult), CafeError> {
    let order = cafe.checkout(order_id, payment).await?;
    let done = cafe.fulfill(order.id, "lecibangkok:order:01J9Z8M2:fulfill").await?;
    Ok((order, done))
}
```

Konsumen memegang transaksi HTTP, otorisasi, dan presentasi. `kedondongmasam` hanya
menjalankan use case.

---

## 13. Layout proyek

Setiap package adalah proyek Cargo terpisah di `/root/project/<nama>-laravel-rust`,
berdiri sendiri seperti `jambubiji-laravel-rust` dan `nanasmuda-laravel-rust`.
Tidak ada Cargo workspace gabungan; dependency internal memakai path antar-direktori.

```text
/root/project/
├── karung-laravel-rust/          kernel eksternal, repo `jambubiji-laravel-rust`
├── nanasmuda-laravel-rust/       (mesin diskon eksternal)
├── dukupalembang-laravel-rust/
├── sawomatang-laravel-rust/
├── salakbali-laravel-rust/
├── nanasmadu-laravel-rust/
├── pisangambon-laravel-rust/
├── manggagedong-laravel-rust/
├── jeruknipis-laravel-rust/
├── sirsakratu-laravel-rust/
├── markisaungu-laravel-rust/
├── lecibangkok-laravel-rust/
└── kedondongmasam-laravel-rust/
    ├── PLAN.md                  dokumen ini
    ├── Cargo.toml               crate orkestrasi + playground
    ├── playground/              aplikasi integrasi semua provider
    └── ...
```

Setiap direktori package memakai layout template `everything-laravel-rust`:

```text
<nama>-laravel-rust/
├── Cargo.toml
├── build.rs
├── rustfmt.toml
├── src/
│   ├── lib.rs
│   ├── provider.rs
│   └── ...
├── database/migrations/
├── tests/
│   ├── common/mod.rs
│   └── <nama>.rs
├── playground/                aplikasi contoh yang memakai package
├── docs/
├── docker/ dan docker-compose.yml
├── .github/workflows/
├── justfile
├── README.md
├── CHANGELOG.md
├── LICENSE.md
└── Cargo.lock
```

Dependency internal di `Cargo.toml`:

```toml
dukupalembang-laravel = { path = "../dukupalembang-laravel-rust" }
sawomatang-laravel = { path = "../sawomatang-laravel-rust" }
jambubiji-laravel = { path = "../karung-laravel-rust" }
nanasmuda-laravel = { path = "../nanasmuda-laravel-rust" }
```

Catatan: `jambubiji-laravel` dan `nanasmuda-laravel` memakai path selama belum
dipublish. Saat rilis, ganti path dengan versi crates.io.

### 13.1 Wajib: package baru dari `everything-laravel-rust`

Setiap package baru WAJIB diinisialisasi dari template
`https://github.com/sarvamel/everything-laravel-rust`, bukan dari nol.

1. Salin repository template tanpa `.git`, `target`, dan `playground/.env`:

   ```sh
   cp -r everything-laravel-rust <nama>-laravel-rust
   cd <nama>-laravel-rust
   rm -rf .git target playground/.env
   ```

2. Jalankan inisialisasi nama. Script menolak berjalan pada salinan yang sudah diubah:

   ```sh
   scripts/init-package.sh <nama>-laravel
   ```

3. Port ke `laravel-rust` 0.3.0:
   - `Cargo.toml` dan `playground/Cargo.toml`: `laravel-rust = "0.3.0"`.
   - Registrasi migrasi di provider memakai makro level modul:
     `laravel::db::migrations!(fn package_migrations = "database/migrations");`
     lalu `app.migrations().add(package_migrations());`.
   - Migrasi memakai `laravel::db::Transaction`, bukan `AnyTransaction`.
   - `tests/common/mod.rs` memakai makro migrasi level modul yang sama.
4. Hapus fitur contoh: greeting, command `*:greet`, route, view, asset, model
   `ExampleRecord`, dan migrasi `example_records`. Ganti dengan tipe dan tabel package.
5. Sesuaikan `Cargo.toml`: `description`, `repository`
   (`https://github.com/sarvamel/<nama>-laravel-rust`), `keywords`, `include`.
6. Tambahkan dependency internal sesuai DAG di bagian 5.
7. Jalankan gate package:

   ```sh
   cargo test -p <nama>-laravel --all-targets --features sqlite
   cargo test -p <nama>-laravel --doc --features sqlite
   cargo clippy -p <nama>-laravel --all-targets -- -D warnings
   RUSTDOCFLAGS="-D warnings" cargo doc --no-deps -p <nama>-laravel --features sqlite
   ```

8. `playground/` wajib tetap ada dan mendaftarkan provider package; ini yang
   membuktikan package bisa dipakai aplikasi Laravel for Rust.

---

## 14. Testing

### 14.1 Piramida

| Lapisan | Jenis | Tools |
| --- | --- | --- |
| Pure | unit + property | `cargo test`, `proptest` |
| Package DB | integrasi SQLite | `laravel::test`, `refresh_database` |
| Lintas package | integrasi SQLite | test integrasi dengan semua provider |
| Database nyata | integrasi PostgreSQL/MySQL | CI service container |
| Concurrency | dua transaksi paralel | PostgreSQL |

### 14.2 Test wajib

`dukupalembang`:

- Alokasi diskon selalu berjumlah tepat.
- Pajak inklusif dan eksklusif.
- Mata uang 0, 2, 3 desimal.
- Overflow ditolak.

`sawomatang`:

- Konversi kg ↔ g, l ↔ ml.
- Round-trip.
- Dimensi campur ditolak.

`nanasmadu`:

- Resolusi harga paling spesifik.
- Harga kedaluwarsa tidak dipakai.
- Mata uang salah ditolak.
- Prepared product tidak punya ledger key.

`pisangambon`:

- Scaling batch.
- Yield dan waste.
- Modifier menambah bahan.
- Sub-resep.
- Siklus ditolak.
- Kedalaman maksimal.

`manggagedong`:

- Batch complete menulis movement masuk dan keluar.
- Fulfillment menulis movement sale.
- Reverse fulfillment mengembalikan bahan.
- Idempotency.

`sirsakratu`:

- Penerimaan partial.
- Over-receive ditolak.
- Rejected tidak masuk stok.
- Idempotency per receipt line.

`jeruknipis`:

- Satu shift open per register.
- Expected cash benar.
- Selisih kas.
- Shift dengan order terbuka ditolak (dicek di `lecibangkok`).

`markisaungu`:

- Earn, redeem, expire.
- Saldo tidak negatif.
- Idempotency.
- Tier evaluation.

`lecibangkok`:

- State machine lengkap.
- Split payment.
- Diskon dan alokasi.
- Pajak dan service.
- Void dan refund.
- Reservasi claim.
- Fulfillment prepared dan stocked.
- Loyalty earn/redeem.
- Idempotency.

`kedondongmasam`:

- Registrasi provider.
- Facade.
- Alur end-to-end: terima barang → resep → jual → refund → tutup shift.

### 14.3 Aturan test

- Setiap bug diperbaiki dengan test regresi.
- Test tidak memakai `sleep`.
- Waktu eksplisit: service menerima `at: Timestamp` bila perilakunya bergantung waktu.
- Test database memakai migrasi asli, bukan schema palsu.
- Test Postgres/MySQL wajib untuk fitur yang memakai row lock atau constraint.

---

## 15. CI dan rilis

### 15.1 CI

Job dijalankan di setiap repository package:

| Job | Perintah |
| --- | --- |
| `fmt` | `cargo fmt --all -- --check` |
| `clippy` | `cargo clippy --workspace --all-targets --all-features -- -D warnings` |
| `test-sqlite` | `cargo test --workspace --features sqlite` |
| `test-postgres` | service postgres, `cargo test --workspace --features postgres` |
| `test-mysql` | service mysql, `cargo test --workspace --features mysql` |
| `msrv` | `cargo check --workspace --all-features` dengan Rust 1.99 |
| `docs` | `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --all-features` |
| `package` | `cargo package` untuk crate package tersebut |
| `template` | `just test-template` untuk package baru |

Repository orkestrasi menjalankan job yang sama, dengan path dependency ke direktori
sibling. Gate DAG dan prefix dijalankan di repository orkestrasi selama package masih
berupa path dependency.

### 15.2 Rilis

Urutan publish:

1. `dukupalembang-laravel`
2. `sawomatang-laravel`
3. `salakbali-laravel`
4. `nanasmadu-laravel`
5. `pisangambon-laravel`
6. `jeruknipis-laravel`
7. `manggagedong-laravel`
8. `sirsakratu-laravel`
9. `markisaungu-laravel`
10. `lecibangkok-laravel`
11. `kedondongmasam-laravel`

Prasyarat:

- `jambubiji-laravel` dan `nanasmuda-laravel` sudah tersedia di crates.io, atau
  didokumentasikan sebagai dependency git/path untuk pemakai.
- `cargo publish --dry-run` lulus untuk setiap crate.
- README, LICENSE, CHANGELOG ada di setiap crate.
- Tidak ada path dependency di manifest yang dipublish.

Versioning:

- Semua crate mulai `0.1.0`.
- Perubahan breaking menaikkan minor selama `0.x`.
- `kedondongmasam` mengikuti versi package yang paling tidak stabil.
- Setiap repository memakai versi independen, bukan satu versi global.

---

## 16. Roadmap

### Fase 0 — Kerangka

- Buat 11 repository dari template `everything-laravel-rust`, satu direktori per package.
- Sesuaikan nama, `laravel-rust` 0.3.0, path dependency sesuai DAG, dan playground.
- CI dasar, lints, license, README, `CHANGELOG`.
- Kriteria: setiap package lulus `cargo check` dan `cargo test --features sqlite`,
  playground berjalan, CI hijau.

### Fase 1 — Fondasi

- `dukupalembang`, `sawomatang`, `salakbali`.
- Test unit dan property.
- Dokumentasi tipe dan aturan.
- Kriteria: semua test lulus, clippy bersih.

### Fase 2 — Katalog dan resep

- `nanasmadu`, `pisangambon`.
- Test harga, resep, yield, waste, modifier, sub-resep.
- Kriteria: tidak ada dependency ke `jambubiji`.

### Fase 3 — Stok dan pembelian

- Integrasi `jambubiji`.
- `manggagedong`, `sirsakratu`.
- Test penerimaan, batch, fulfill, waste.
- Test idempotency dan concurrency di PostgreSQL.
- Kriteria: tidak ada saldo stok di luar `jambubiji`.

### Fase 4 — Outlet dan loyalitas

- `jeruknipis`, `markisaungu`.
- Test shift, kas, poin, expiry.
- Kriteria: perhitungan kas dan poin akurat.

### Fase 5 — Order

- `lecibangkok`.
- Test state machine, diskon, pajak, split payment, void, refund.
- Kriteria: alur end-to-end lulus.

### Fase 6 — Orkestrasi

- `kedondongmasam`.
- Provider, config, facade.
- Test integrasi semua package.
- Kriteria: satu provider mendaftarkan semua.

### Fase 7 — Hardening

- PostgreSQL/MySQL penuh.
- Load test sederhana.
- Review keamanan pada batas package.
- Dokumentasi developer dan operator.
- Publish dry-run.
- Kriteria: semua gate lulus; publish menunggu persetujuan operator.

Catatan: UI, auth, otorisasi, dan aplikasi penuh berada di luar roadmap ini dan
direncanakan di proyek konsumen setelah `kedondongmasam` stabil.

---

## 17. Risiko dan pertanyaan terbuka

### 17.1 Risiko

| Risiko | Dampak | Mitigasi |
| --- | --- | --- |
| Nama opaque menyulitkan onboarding | salah pakai package | dokumentasi peta nama, tipe fungsional, prelude |
| `nanasmuda` belum mengembalikan `redemption_id` | refund tidak bisa revoke | ubah `nanasmuda` 0.1.x |
| `jambubiji` belum dipublish | dependency rilis | path/git sampai publish |
| Transaksi bersarang | rollback tidak terduga | test integrasi, dokumentasi savepoint |
| Deadlock | request gagal | urutan kunci, retry, PostgreSQL test |
| Presisi uang | selisih kas | integer minor unit, alokasi largest remainder |
| Presisi satuan | selisih stok | faktor rasional, pembulatan eksplisit |
| Resep berubah | COGS historis berubah | versi immutable, pin `recipe_id` |
| Scope creep | package membengkak | batas package, DAG gate |
| Nama crate diambil orang | rename mendadak | buat repo GitHub sekarang, publish saat siap |
| Godaan menambah UI lebih awal | backend tertunda | batas cakupan bagian 12, UI di proyek konsumen |
| SQLite berbeda dari produksi | bug lolos | CI PostgreSQL/MySQL wajib |

### 17.2 Pertanyaan terbuka

1. Apakah `nanasmadu` cukup menjadi item master, atau perlu package `bahan` terpisah?
2. Apakah `manggagedong` perlu dipisah dari `pisangambon`, atau digabung sampai fase 3?
3. Apakah COGS butuh package `harga` sendiri, atau cukup dari `sirsak_receipt_lines`?
4. Apakah reservasi stok default `none` atau `claim`?
5. Apakah konsumen pertama memakai HTTP JSON, Inertia, atau MiniJinja? (diputuskan di
   proyek konsumen, bukan di repo ini)
6. Apakah perlu multi-outlet sejak fase 1, atau satu outlet dulu?
7. Apakah perlu multi-mata uang, atau satu mata uang per outlet?
8. Apakah perlu integrasi printer thermal, atau browser print dulu? (di proyek konsumen)
9. Apakah perlu offline mode untuk POS? (di proyek konsumen)
10. Kapan waktu publish pertama, mengingat nama crate masih kosong?

---

## 18. Definition of done

Sebuah fase dianggap selesai jika:

- Semua crate terkait compile dengan `--all-features`.
- `cargo fmt --check` lulus.
- `cargo clippy -- -D warnings` lulus.
- Test unit, integrasi, dan property lulus.
- Test PostgreSQL dan MySQL lulus untuk fitur yang memakai lock/constraint.
- `cargo doc` tanpa warning.
- `scripts/check-dag.sh` lulus.
- `scripts/check-prefixes.sh` lulus.
- Tidak ada path dependency di manifest yang akan dipublish.
- README package diperbarui.
- Tidak ada TODO yang menggantung di kode publik.
- Perubahan dijelaskan di CHANGELOG package.

Definisi selesai untuk seluruh proyek:

- Semua fase 0–7 lulus.
- Facade `kedondongmasam` bisa menjalankan alur: terima barang → produksi → jual → refund →
  tutup shift.
- Dokumentasi developer dan operator tersedia.
- Publish dry-run lulus.
- Operator menyetujui publish.

---

## 19. Lampiran: contoh API

### 19.1 Order

```rust
use kedondongmasam_laravel::orders::{AddLine, Cashier, NewOrder, Payment};
use kedondongmasam_laravel::money::Money;

let order = cashier
    .open(NewOrder {
        outlet_id: 1,
        register_id: 1,
        shift_id: 7,
        customer_contact_id: None,
        channel: Channel::DineIn,
        currency: "IDR".into(),
    })
    .await?;

cashier
    .add_line(order.id, AddLine {
        product_item_id: 42,
        variant_id: Some(3),
        quantity: 2,
        modifier_ids: vec![11],
        notes: None,
    })
    .await?;

cashier
    .apply_coupon(order.id, "HEMAT10", None)
    .await?;

cashier.confirm(order.id, "lecibangkok:order:01J9Z8M2:confirm").await?;

cashier
    .pay(order.id, Payment {
        method: PaymentMethod::Cash,
        amount: Money::new(50_000, "IDR"),
        reference: None,
    })
    .await?;

cashier
    .fulfill(order.id, "lecibangkok:order:01J9Z8M2:fulfill")
    .await?;
```

### 19.2 Penerimaan

```rust
use kedondongmasam_laravel::procurement::{NewReceipt, NewReceiptLine, Procurement};

procurement
    .receive(NewReceipt {
        key: "01J9Z6K3".into(),
        po_id: 9,
        outlet_key: "store:pusat".into(),
        received_at: laravel::now().timestamp(),
        lines: vec![NewReceiptLine {
            po_line_id: 21,
            quantity: 10_000,
            unit: "g".into(),
            accepted_quantity: 9_800,
            rejected_quantity: 200,
            unit_cost: 120,
        }],
    })
    .await?;
```

### 19.3 Resep

```rust
use kedondongmasam_laravel::recipes::Recipes;

let recipe = recipes
    .resolve(product_item_id, Some(variant_id), at)
    .await?
    .ok_or(PisangError::RecipeNotFound)?;

let explosion = recipes
    .explode(recipe.id, 2, &[extra_shot_id], true)
    .await?;

for line in explosion.lines {
    println!("{} x {} {}", line.item_id, line.quantity, line.unit);
}
```

---

## 20. Lampiran: daftar tabel

| Package | Tabel |
| --- | --- |
| `salakbali` | `salak_contacts` |
| `nanasmadu` | `nanas_items`, `nanas_products`, `nanas_variants`, `nanas_modifier_groups`, `nanas_modifiers`, `nanas_prices` |
| `pisangambon` | `pisang_recipes`, `pisang_recipe_lines`, `pisang_modifier_effects` |
| `manggagedong` | `mangga_batches`, `mangga_batch_movements`, `mangga_fulfillments`, `mangga_fulfillment_lines`, `mangga_waste` |
| `jeruknipis` | `jeruk_outlets`, `jeruk_registers`, `jeruk_shifts`, `jeruk_cash_counts`, `jeruk_cash_movements` |
| `sirsakratu` | `sirsak_purchase_orders`, `sirsak_po_lines`, `sirsak_receipts`, `sirsak_receipt_lines`, `sirsak_bills`, `sirsak_bill_payments` |
| `markisaungu` | `markisa_tiers`, `markisa_members`, `markisa_point_entries` |
| `lecibangkok` | `leci_orders`, `leci_order_lines`, `leci_line_modifiers`, `leci_payments`, `leci_refunds`, `leci_order_discounts`, `leci_order_events` |
| `jambubiji` | `jambubiji_balances`, `jambubiji_claims`, `jambubiji_movements` |
| `nanasmuda` | `nanasmuda_coupons`, `nanasmuda_redemptions` |

Tidak ada tabel untuk `dukupalembang` dan `sawomatang`.
