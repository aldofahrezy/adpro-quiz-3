# Networking - Java Spring Boot Starter

## Problem

Buat REST client / aggregator yang memanggil beberapa endpoint eksternal secara parallel.

Target awal:

- parallel request ke beberapa endpoint
- retry dengan exponential backoff
- timeout handling
- deserialisasi JSON

## Pertanyaan quiz

1. Bandingkan `RestTemplate` dan `WebClient`.
2. Bagaimana menangani berbagai status code dan timeout?
3. Bagaimana menerapkan circuit breaker dan logging interceptor?

## Starter notes

- Project ini memakai Spring WebFlux agar cocok untuk eksperimen networking async.
- Endpoint awal hanya placeholder agar project langsung bisa dijalankan.

## Run

```bash
mvn spring-boot:run
```
