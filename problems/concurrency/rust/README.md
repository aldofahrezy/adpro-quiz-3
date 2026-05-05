# Concurrency - Rust Starter

## Problem

Implement concurrent producer-consumer pattern dengan `std::sync::mpsc::channel`.

Target awal:

- 3 producer thread
- 1 consumer thread
- hitung total sum
- stop saat semua producer selesai

## Pertanyaan quiz

1. Mengapa Rust memakai ownership model untuk concurrency?
2. Jelaskan bagaimana `mpsc` bekerja.
3. Apa yang terjadi jika sender tidak di-drop?

## Starter notes

- `src/main.rs` berisi placeholder agar project langsung terbuka sebagai Cargo project.
- Implementasi final bisa ditulis langsung di file ini atau dipisah ke modul lain.

## Run

```bash
cargo run
```
