# Concurrency - Java Spring Boot Starter

## Problem

Buat REST API dengan thread pool dan async processing.

Target awal:

- `@Async` untuk proses background
- `ThreadPoolTaskExecutor` custom
- endpoint `GET /process/{id}`
- handling queue penuh / rejected request

## Pertanyaan quiz

1. Jelaskan perbedaan `core pool size` dan `max pool size`.
2. Bagaimana menangani `RejectedExecutionException`?
3. Apa keuntungan `CompletableFuture` dibanding `Future`?

## Starter notes

- Project ini sudah disiapkan dengan Spring Boot application dan controller.
- Implementasi final masih perlu ditambahkan di service dan config thread pool.

## Run

```bash
mvn spring-boot:run
```
