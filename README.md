# Quiz Summary - Concurrency, Profiling, High Level Networking

## Deliverables

Ada 2 deliverable untuk quiz ini:

1. Starter project yang akan kamu utak-atik untuk menyelesaikan tugas.
2. Dokumen soal quiz yang menjelaskan requirements, pertanyaan konseptual, dan bonus.

## Entry Points

- [Concurrency Quiz](1_CONCURRENCY.md) + starter project di [problems/concurrency](problems/concurrency)
- [Profiling Quiz](2_PROFILING.md) + starter project di [problems/profiling](problems/profiling)
- [High Level Networking Quiz](3_NETWORKING.md) + starter project di [problems/networking](problems/networking)

## Overview
Total Problems: 20 (3 topics × ~6-8 problems per topic)
Languages: Java Spring Boot & Rust
Format: Conceptual + Implementation + Analysis

---

## CONCURRENCY (6 Problems)

| # | Topic | Java Spring Boot | Rust | Focus |
|---|-------|---|---|---|
| 1 | Thread Pool | `@Async`, ThreadPoolTaskExecutor | - | Configuration, Rejection handling |
| 2 | Channels | - | `mpsc` channel, Producer-consumer | Thread communication |
| 3 | Race Conditions | Pessimistic/Optimistic locking | - | Synchronization, Database |
| 4 | Thread Safety | - | Arc + Mutex, Atomic types | Ownership, Data races |
| 5 | Virtual Threads | Project Loom, Virtual Threads | - | Scalability, I/O bound |
| 6 | Async Runtime | - | Tokio, async/await | Task scheduling, Green threads |

**Key Concepts**: Thread pool management, Race conditions, Synchronization primitives, Lock types, Virtual threads, Async/await, Channel patterns

---

## PROFILING (6 Problems)

| # | Topic | Java Spring Boot | Rust | Tools & Focus |
|---|-------|---|---|---|
| 1 | Memory Profiling | JFR, Heap dump, VisualVM | DHAT, Valgrind | Memory leaks, Allocation patterns |
| 2 | CPU Profiling | - | Flamegraph, Perf | Hotspot detection, Bottlenecks |
| 3 | CPU Hotspots | JProfiler, CPU time distribution | - | Hot methods, Call trees |
| 4 | Memory Allocation | - | Valgrind, Heaptrack | Heap efficiency, Fragmentation |
| 5 | Distributed Tracing | Jaeger/Zipkin, OpenTelemetry, APM | - | Service dependencies, E2E latency |
| 6 | Benchmarking | - | Criterion.rs, Statistical analysis | Performance comparison |

**Key Concepts**: JFR, JProfiler, VisualVM, Flamegraph, Perf, Criterion, OpenTelemetry, Memory profiling, CPU profiling, Benchmarking

---

## HIGH LEVEL NETWORKING (8 Problems)

| # | Topic | Java Spring Boot | Rust | Protocol/Focus |
|---|-------|---|---|---|
| 1 | REST Client | RestTemplate/WebClient, Retry logic | - | HTTP, Circuit breaker, Timeouts |
| 2 | Async HTTP | - | Reqwest, Connection pooling | Concurrent requests, JSON parsing |
| 3 | WebSocket | Spring WebSocket, STOMP, Messaging | - | Real-time, Bidirectional |
| 4 | TCP Server | - | Tokio, TcpListener/TcpStream | Multi-client, Custom protocol |
| 5 | gRPC Server | gRPC, Protocol Buffers, Streaming | - | High-performance, Type-safe |
| 6 | gRPC Client | - | Tonic, Interceptors | Code generation, Performance |
| 7 | Rate Limiting | Token bucket, Redis-based | - | API throttling, Distributed |
| 8 | DNS Resolution | - | DNS resolver, Caching | Async lookup, TTL management |

**Key Concepts**: REST/HTTP, WebSocket, gRPC, TCP/UDP, Protocol Buffers, Rate limiting, DNS, Load balancing, Health checks, Circuit breaker

---

## Study Path

### Quick Reference
- **Concurrency**: Focus on synchronization mechanisms and thread safety guarantees
- **Profiling**: Learn to identify bottlenecks using different profiling tools
- **Networking**: Understand various communication patterns and their tradeoffs

### Depth First (Per Topic)
1. Read all 6 problems untuk topic tersebut
2. Identify patterns dan differences between Java dan Rust
3. Implement 2-3 problems sebagai practice

### Breadth First (Per Language)
1. Focus pada Java Spring Boot (2-3 problems per topic)
2. Then focus pada Rust (2-3 problems per topic)
3. Compare implementations dan tradeoffs

### Practice Order (Recommended)
1. **Easy**: Concurrency #1 (Java) → Networking #1 (Java) → Profiling #6 (Rust)
2. **Medium**: Concurrency #3 (Java) → Networking #3 (Java) → Profiling #2 (Rust)
3. **Hard**: Concurrency #5 (Java) → Networking #5 (Java) → Profiling #5 (Java)
4. **Expert**: Mix semua, focus pada cross-language comparisons

---

## Implementation Tips

### Java Spring Boot
- Always use proper dependency injection
- Leverage Spring annotations (`@Async`, `@Transactional`, `@CircuitBreaker`)
- Use appropriate Spring Boot starters
- Monitor dengan Spring Boot Actuator

### Rust
- Use async runtime (Tokio) untuk I/O operations
- Leverage type system untuk safety
- Use cargo features untuk conditional compilation
- Profile early and often

### General
- Write tests sebagai part of solution
- Document assumptions dan tradeoffs
- Compare performance metrics
- Consider edge cases dan error scenarios

---

## Resources by Topic

### Concurrency
- Java: `java.util.concurrent`, Spring `@Async`, Project Loom docs
- Rust: `std::thread`, `tokio`, `crossbeam` crates

### Profiling
- Java: JFR, JProfiler, VisualVM, Java Mission Control
- Rust: Flamegraph, Perf, Criterion.rs, Valgrind, DHAT

### Networking
- Java: Spring WebClient/RestTemplate, gRPC-java, Spring WebSocket
- Rust: Reqwest, Tokio, Tonic, Hyper

---

## File Structure
```
8. Quiz/
├── 1_CONCURRENCY.md
├── 2_PROFILING.md
├── 3_NETWORKING.md
└── README.md (this file)
```

**Total Time to Complete All**: ~30-40 hours (depending on depth)
**Recommended Time per Problem**: 1-2 hours
