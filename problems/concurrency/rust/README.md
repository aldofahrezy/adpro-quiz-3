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

Arc melakukan atomic reference kepada address object nya sehingga variabel yang disimpan arc ini bisa di drop setelah count nya habis dan tidak perlu menunggu main thread selesai (lebih memmory efficient). Ini adalah trait Send dari arc. Lalu, mutex berperan sebagai kunci dimana thread mengunci variabel sebelum dimodifikasi dan melepas kuncinya setelah memodifikasi variabel tersebut yang memungkinkan concurrent threads aman dari race condition.

2. Kenapa `counter` harus di-clone sebelum dipindah ke thread?

Karena ownership type, kita nggak bisa move/borrow ownershipnya dari main thread. Kita gunakan clone untuk menge-clone reference terhadap data tersebut untuk digunakan oleh thread.


3. Bagaimana borrow checker membantu mencegah data race?

(tidak tahu)

4. Kapan `Atomic` lebih cocok daripada `Mutex`?

(tidak tahu)


## Starter notes

- `src/main.rs` sudah menyiapkan struktur program, tetapi logic increment masih TODO.
- Mulai dari helper `increment_counter` dan pastikan final count mencapai 10_000.

## Run

```bash
cargo run
```
