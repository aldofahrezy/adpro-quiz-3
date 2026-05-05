# Profiling - Java Spring Boot Starter

## Problem

Aplikasi Spring Boot berikut dipakai untuk latihan profiling memory leak dan observability.

Endpoint awal:

- `GET /allocate` untuk menambah alokasi 1MB ke cache statik

## Pertanyaan quiz

1. Gunakan JFR untuk record, identifikasi leak, dan analisis heap dump.
2. Bagaimana menjalankan `jcmd` untuk start/stop recording?
3. Apa yang bisa dilihat dari VisualVM atau JProfiler?

## Starter notes

- Project ini sengaja menyertakan pola alokasi yang mudah diprofiling.
- Tambahkan Micrometer / Prometheus jika ingin memperluas observability.

## Run

```bash
mvn spring-boot:run
```
