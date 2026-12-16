# Master Build Specification: matchalatte-laravel

This file carries the canonical filename expected by the laravel-rust pack spec
gate. It is an alias index, not a second specification: the design source of
truth for this project is `PLAN.md` (see `AGENTS.md` section 7). Do not
duplicate design content here. When `PLAN.md` sections are renumbered, update
the mapping below in the same change.

## Where each required specification element lives in PLAN.md

| Required element | Location in PLAN.md |
| --- | --- |
| Project name, domain, and purpose | Section 1, Ringkasan |
| Locked decisions and constraints | Section 2, Keputusan yang sudah dikunci |
| Architecture principles | Section 3, Prinsip arsitektur |
| Naming conventions | Section 4, Penamaan |
| Dependencies and dependency graph | Section 5, Peta dependency; Section 6, Kontrak antar-package |
| Features per package and key entities | Section 7, Rincian package |
| Database design rules | Section 8, Model data: aturan umum |
| Main business flows | Section 9, Alur utama |
| Money, tax, and rounding rules | Section 10, Aturan uang, pajak, dan pembulatan |
| Unit and recipe rules | Section 11, Aturan satuan dan resep |
| Consumer integration boundaries | Section 12, Batas integrasi dan konsumen |
| Project layout | Section 13, Layout proyek |
| Testing rules | Section 14, Testing |
| CI, gates, and release order | Section 15, CI dan rilis |
| Roadmap | Section 16, Roadmap |
| Risks and open questions | Section 17, Risiko dan pertanyaan terbuka |
| Definition of done | Section 18, Definition of done |
| API examples | Section 19, Lampiran: contoh API |
| Table list | Section 20, Lampiran: daftar tabel |

Technology versions are pinned in `Cargo.toml` (`laravel-rust` 0.3.0, edition
2024, MSRV 1.99) and summarized in `docs/compatibility.md`.

Status: alias added 2026-12-16 by operator decision after the audit found that
the pack gate expects this filename while the project designates `PLAN.md` as
its specification. The crate is published at 0.2.8; `PLAN.md` chapters 1 to 20
are the specification content for that release and for work after it.
