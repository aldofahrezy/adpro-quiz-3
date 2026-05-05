# Quiz: Profiling

## Deliverable Pair

- Starter project: [problems/profiling/java-springboot](problems/profiling/java-springboot) dan [problems/profiling/rust](problems/profiling/rust)
- Soal quiz: fokus pada profiling, analisis bottleneck, dan optimisasi berdasarkan hasil profiling

## Cara Mengerjakan

1. Jalankan starter project.
2. Ambil profiling data dengan tools yang disebutkan.
3. Jelaskan temuan dan lakukan optimisasi minimum satu kali.

## Problem 1: Java Spring Boot - JVM Profiling & Memory Leaks

### Soal
Anda diminta menganalisis aplikasi Spring Boot yang mengalami memory leak:

```java
@RestController
public class ProfilingController {
    private static List<byte[]> cache = new ArrayList<>();
    
    @GetMapping("/allocate")
    public String allocate() {
        cache.add(new byte[1024 * 1024]); // 1MB
        return "Allocated";
    }
}
```

### Pertanyaan
a) Gunakan Java Flight Recorder (JFR) untuk:
   - Record selama 60 detik
   - Identify memory leak cause
   - Screenshot heap dump

b) Bagaimana cara menjalankan:
   ```
   jcmd <pid> JFR.start name=myrecording
   jcmd <pid> JFR.stop name=myrecording output=recording.jfr
   ```

c) Gunakan VisualVM atau JProfiler untuk:
   - Monitor memory growth
   - Identify garbage collection patterns
   - Analyze thread activity

### Bonus
Implementasikan custom metrics menggunakan Micrometer & Prometheus.

### Output yang Diharapkan

- Kamu bisa menunjukkan sumber memory growth.
- Hasil JFR / heap dump / tooling lain bisa dijelaskan secara ringkas.

---

## Problem 2: Rust - Profiling dengan Flamegraph & Perf

### Soal
Optimalisasi Rust program yang melakukan expensive computation:

```rust
fn expensive_operation(n: usize) -> u64 {
    (0..n).map(|i| fibonacci(i)).sum()
}

fn fibonacci(n: usize) -> u64 {
    // TODO: naive implementation yang slow
}
```

### Pertanyaan
a) Generate flamegraph:
   ```bash
   cargo install flamegraph
   cargo flamegraph
   ```
   - Identify bottleneck
   - Screenshot hasilnya

b) Gunakan `perf` untuk:
   ```bash
   perf record ./target/release/program
   perf report
   ```

c) Implementasikan optimizations:
   - Memoization
   - Tail recursion
   - Iterative approach

d) Bandingkan performance dengan `criterion.rs` benchmark

### Bonus
Profile memory allocation patterns menggunakan `valgrind`.

### Output yang Diharapkan

- Kamu bisa menunjukkan hotspot di flamegraph atau perf report.
- Ada versi optimisasi yang lebih baik dari baseline.

---

## Problem 3: Java Spring Boot - CPU Profiling & Hotspot Detection

### Soal
Aplikasi memiliki bottleneck di sorting operation:

```java
@RestController
public class SortingController {
    @PostMapping("/sort")
    public List<Integer> sort(@RequestBody List<Integer> numbers) {
        Collections.sort(numbers);
        return numbers;
    }
}
```

### Pertanyaan
a) Gunakan JProfiler untuk:
   - Measure CPU time distribution
   - Identify hot methods
   - Trace method calls

b) Analisis dengan:
   - Call tree
   - Hot spots
   - Thread profiling

c) Implementasikan optimizations:
   - Parallel sorting (ForkJoinPool)
   - Algorithm improvement
   - Data structure optimization

d) Compare performance sebelum dan sesudah optimization

### Bonus
Implementasikan adaptive sorting berdasarkan data characteristics.

### Output yang Diharapkan

- Ada analisis CPU hotspot dan perbaikan algoritma.
- Performa before/after bisa dibandingkan.

---

## Problem 4: Rust - Memory Profiling dengan Valgrind & DHAT

### Soal
Memory-intensive Rust application:

```rust
fn process_large_dataset(size: usize) -> Vec<Data> {
    // TODO: Process dan allocate
}
```

### Pertanyaan
a) Gunakan DHAT (memory profiler):
   ```bash
   cargo build
   valgrind --tool=dhat ./target/debug/program
   ```
   - Identify heap allocations
   - Find inefficient patterns

b) Analisis:
   - Number of allocations
   - Peak heap size
   - Fragmentation

c) Optimisasi:
   - Pre-allocate capacity
   - Reduce allocations
   - Use stack allocation

d) Benchmark dengan `heaptrack`

### Bonus
Implementasikan custom allocator untuk specific use case.

### Output yang Diharapkan

- Kamu bisa mengidentifikasi pola alokasi yang boros.
- Ada perbaikan pada peak heap atau jumlah allocation.

---

## Problem 5: Java Spring Boot - Distributed Tracing & APM

### Soal
Spring Boot microservices memerlukan observability:

```java
@RestController
public class TracingController {
    @GetMapping("/trace-example")
    public String example() {
        // Calls multiple services
    }
}
```

### Pertanyaan
a) Setup Jaeger/Zipkin untuk:
   - Distributed tracing
   - Service dependency visualization
   - Latency analysis

b) Implement OpenTelemetry:
   ```java
   @Bean
   public OpenTelemetry openTelemetry() {
       // TODO
   }
   ```

c) Buatlah trace untuk:
   - Service A → Service B → Service C chain
   - Identify critical path
   - Measure end-to-end latency

d) Setup custom metrics:
   - Request count
   - Error rate
   - Response time percentiles (P50, P95, P99)

### Bonus
Implementasikan service mesh integration (Istio).

### Output yang Diharapkan

- Trace end-to-end bisa dibaca.
- Kamu bisa menjelaskan critical path dan latency terbesarnya.

---

## Problem 6: Rust - Benchmarking dengan Criterion.rs

### Soal
Benchmark berbagai algoritma sorting:

```rust
use criterion::{black_box, criterion_group, criterion_main, Criterion};

fn benchmark_sorts(c: &mut Criterion) {
    // TODO
}

criterion_group!(benches, benchmark_sorts);
criterion_main!(benches);
```

### Pertanyaan
a) Setup Criterion benchmarks untuk:
   - Quicksort
   - Mergesort
   - Heapsort
   - Tim sort

b) Analisis results:
   - Mean execution time
   - Standard deviation
   - Outliers detection
   - Statistical significance

c) Generate comparison plots dengan `criterion`

d) Identifikasi O(n) complexity untuk setiap algoritm

### Bonus
Implementasikan adaptive benchmark yang automatically selects best algorithm.

### Output yang Diharapkan

- Benchmark Criterion berjalan konsisten.
- Kamu bisa menjelaskan variance, outlier, dan mean time.
