# Concurrency - Rust Starter

## Problem

Buat thread-safe shared counter menggunakan `Arc<Mutex<usize>>`.

Target:

- spawn 10 threads
- setiap thread increment counter 1000x
- final count harus 10_000
- pastikan tidak ada data race
- gunakan `Arc` untuk share ownership antar thread
- gunakan `Mutex` untuk sinkronisasi akses mutable state

## Pertanyaan quiz

1. Jelaskan peran `Arc` vs `Mutex`.
2. Kenapa `counter` harus di-clone sebelum dipindah ke thread?
3. Bagaimana borrow checker membantu mencegah data race?
4. Kapan `Atomic` lebih cocok daripada `Mutex`?

## Starter notes

- `src/main.rs` sudah menyiapkan struktur program, tetapi logic increment masih TODO.
- Mulai dari helper `increment_counter` dan pastikan final count mencapai 10_000.

## Run

```bash
cargo run
```
