# Networking - Rust Starter

## Problem

Implement async HTTP client dengan `reqwest` dan `tokio`.

Target awal:

- concurrent requests
- connection pooling
- timeout handling
- JSON deserialization
- error handling

## Pertanyaan quiz

1. Bandingkan `reqwest` dan `hyper`.
2. Bagaimana membuat custom headers, query params, dan POST body?
3. Bagaimana menambahkan retry dan rate limiting?

## Starter notes

- `src/main.rs` sudah menyiapkan runtime async dan client placeholder.
- Kamu bisa lanjut ke `JoinSet`, `Stream`, atau task fan-out/fan-in.

## Run

```bash
cargo run
```
