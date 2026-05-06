# Quiz: Concurrency

## Deliverable Pair

- Starter project: [problems/concurrency/java-springboot](problems/concurrency/java-springboot) dan [problems/concurrency/rust](problems/concurrency/rust)
- Soal quiz: implement fitur yang diminta di bawah ini dan jawab pertanyaan konseptualnya

> Catatan untuk quiz 3: programming problem Rust yang dipakai adalah Problem 4 (Arc + Mutex shared counter). Problem lain dipakai sebagai pertanyaan singkat / conceptual essay.

## Cara Mengerjakan

1. Pilih bahasa yang ingin dikerjakan untuk tiap problem.
2. Lengkapi implementasi di starter project.
3. Jawab pertanyaan konseptual sebagai bagian dari jawaban quiz.

## Problem 1: Java Spring Boot - Thread Pool Management

### Soal
Anda diminta membuat REST API menggunakan Spring Boot yang menangani multiple concurrent requests dengan thread pool. Implementasi harus:

1. Menggunakan `@Async` annotation untuk async processing
2. Configure custom `ThreadPoolTaskExecutor` dengan core pool size 5 dan max pool size 10
3. Membuat endpoint `/process/{id}` yang:
   - Menjalankan long-running task (simulated dengan Thread.sleep(2000))
   - Mengembalikan `CompletableFuture<ResponseEntity<String>>`
   - Jika queue penuh (rejected), return HTTP 503 Service Unavailable

### Pertanyaan
a) Jelaskan perbedaan antara `core pool size` dan `max pool size`
b) Bagaimana cara menangani `RejectedExecutionException`?
c) Apa keuntungan menggunakan `CompletableFuture` dibanding `Future`?

### Bonus
Implementasikan graceful shutdown saat aplikasi stop dengan waiting mechanism.

### Output yang Diharapkan

- Endpoint bisa memproses request secara async.
- Thread pool terkonfigurasi dengan batas yang jelas.
- Request yang ditolak mengembalikan status yang sesuai.

---

## Problem 2: Rust - Concurrent Data Processing with Channels

### Soal
Implementasikan concurrent producer-consumer pattern menggunakan Rust dengan requirements:

1. Create 3 producer threads yang generate data (integer dari 1-100)
2. Create 1 consumer thread yang process data
3. Gunakan `std::sync::mpsc::channel` untuk komunikasi antar thread
4. Consumer harus:
   - Print setiap data yang diterima
   - Hitung total sum dari semua data
   - Stop ketika semua producer selesai

### Pertanyaan
a) Mengapa Rust menggunakan ownership model untuk concurrency daripada garbage collection?
b) Jelaskan bagaimana `mpsc` (multi-producer, single-consumer) bekerja
c) Apa yang terjadi jika producer tidak di-drop sebelum consumer selesai?

### Bonus
Modifikasi untuk menggunakan `crossbeam` crate dan implement timeout mechanism.

### Output yang Diharapkan

- 3 producer berjalan paralel.
- 1 consumer menerima semua data.
- Total sum tercetak setelah semua sender selesai.

---

## Problem 3: Java Spring Boot - Race Condition & Synchronization

### Soal
Buatlah aplikasi Spring Boot yang melayani endpoint untuk increment counter:
- Endpoint POST `/increment` 
- Counter disimpan di database
- Minimal 100 concurrent requests

### Pertanyaan
a) Tanpa optimistic locking, apa yang bisa terjadi?
b) Implementasikan solusi menggunakan:
   - Pessimistic locking dengan `@Lock(LockModeType.PESSIMISTIC_WRITE)`
   - Optimistic locking dengan `@Version`
c) Bandingkan performance kedua approach tersebut

### Bonus
Implementasikan redis-based distributed lock.

### Output yang Diharapkan

- Counter tetap konsisten walau menerima request paralel.
- Bisa membandingkan pendekatan locking yang dipakai.

---

## Problem 4: Rust - Mutex & Arc for Thread-Safe Sharing

### Soal
Implementasikan thread-safe counter menggunakan Rust:

```rust
use std::sync::{Arc, Mutex};
use std::thread;

// TODO: Implementasikan
```

Requirements:
1. Counter harus bisa diakses dari multiple threads
2. Prevent data races
3. Spawn 10 threads yang masing-masing increment counter 1000x
4. Print final count (harus 10,000)

### Pertanyaan
a) Jelaskan peran `Arc` vs `Mutex`
b) Apa deadlock risk dan bagaimana mencegahnya?
c) Bagaimana Rust's borrow checker membantu dalam concurrency?

### Bonus
Implementasikan dengan `Atomic` types dan bandingkan dengan Mutex approach.

### Output yang Diharapkan

- Final count selalu 10,000.
- Kamu bisa menjelaskan kenapa `Arc` dan `Mutex` dibutuhkan.

---

## Problem 5: Java Spring Boot - Virtual Threads (Project Loom)

### Soal
Gunakan Virtual Threads untuk handle ribuan concurrent connections:

```java
@RestController
public class VirtualThreadController {
    // TODO: Implementasikan
}
```

1. Create endpoint yang spawn virtual threads
2. Setiap thread melakukan blocking I/O operation
3. Support minimal 10,000 concurrent requests

### Pertanyaan
a) Apa perbedaan antara platform threads vs virtual threads?
b) Kapan virtual threads lebih menguntungkan?
c) Bagaimana menangani context switching overhead?

### Bonus
Compare performance dengan traditional thread pool.

### Output yang Diharapkan

- Aplikasi mampu menangani banyak request blocking.
- Kamu bisa membandingkan karakteristik virtual threads vs platform threads.

---

## Problem 6: Rust - Tokio Runtime & Async/Await

### Soal
Implementasikan concurrent HTTP requests menggunakan Tokio:

```rust
#[tokio::main]
async fn main() {
    // TODO: Implementasikan
}
```

Requirements:
1. Fetch data dari 50 URLs secara concurrent
2. Handle errors gracefully
3. Set connection timeout
4. Print results dengan execution time

### Pertanyaan
a) Jelaskan green threads vs async/await
b) Apa keuntungan Tokio runtime?
c) Bagaimana task scheduling di Tokio?

### Bonus
Implementasikan retry mechanism dengan exponential backoff.

### Output yang Diharapkan

- 50 request dijalankan secara concurrent.
- Timeout dan error handling tidak membuat program crash.
