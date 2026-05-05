# Quiz: High Level Networking

## Deliverable Pair

- Starter project: [problems/networking/java-springboot](problems/networking/java-springboot) dan [problems/networking/rust](problems/networking/rust)
- Soal quiz: implement komunikasi network, error handling, dan observability sesuai problem di bawah

## Cara Mengerjakan

1. Mulai dari starter project yang sesuai.
2. Tambahkan endpoint, client, atau server sesuai requirement.
3. Siapkan penjelasan tradeoff dan failure mode untuk tiap jawaban.

## Problem 1: Java Spring Boot - REST API & HTTP Client

### Soal
Implementasikan REST client yang consume multiple external APIs dengan requirements:

```java
@RestController
@RequestMapping("/api")
public class ExternalApiClient {
    // TODO: Implementasikan
}
```

Requirements:
1. Fetch data dari 3 endpoints secara parallel
2. Implement retry logic dengan exponential backoff
3. Handle different status codes (200, 404, 500)
4. Set connection timeout dan read timeout
5. Deserialize JSON response

### Pertanyaan
a) Gunakan `RestTemplate` vs `WebClient`:
   - Apa perbedaannya?
   - Kapan masing-masing cocok?
   - Implement dengan both dan bandingkan

b) Implement error handling:
   - HttpClientErrorException
   - HttpServerErrorException
   - Connection timeout
   - Read timeout

c) Implementasikan Circuit Breaker pattern:
   ```java
   @CircuitBreaker(name = "apiClient", fallbackMethod = "fallback")
   public ResponseEntity<Data> callApi() {
       // TODO
   }
   ```

### Bonus
Implementasikan request/response logging dengan interceptor.

### Output yang Diharapkan

- Request ke beberapa endpoint bisa berjalan paralel.
- Timeout, retry, dan error mapping ditangani dengan rapi.

---

## Problem 2: Rust - Async HTTP dengan Reqwest

### Soal
Implementasikan concurrent HTTP requests menggunakan Rust:

```rust
use reqwest::Client;
use tokio::task::JoinSet;

#[tokio::main]
async fn main() {
    // TODO: Implementasikan
}
```

Requirements:
1. Concurrent requests ke multiple endpoints
2. Connection pooling
3. Timeout handling
4. JSON deserialization
5. Error handling

### Pertanyaan
a) Bandingkan `reqwest` vs `hyper`:
   - Level of abstraction
   - Use cases
   - Performance characteristics

b) Implementasikan:
   - Custom headers
   - Query parameters
   - POST request dengan body
   - File upload

c) Handle errors:
   ```rust
   match client.get(url).send().await {
       Ok(response) => { /* TODO */ },
       Err(e) => { /* Handle */ }
   }
   ```

d) Implementasikan timeout:
   ```rust
   client.get(url)
       .timeout(Duration::from_secs(30))
       .send()
       .await
   ```

### Bonus
Implementasikan retry logic dan request rate limiting.

### Output yang Diharapkan

- Request concurrent berhasil dieksekusi dengan pool yang jelas.
- Response JSON bisa diparsing dan error ditangani.

---

## Problem 3: Java Spring Boot - WebSocket & Real-time Communication

### Soal
Implementasikan WebSocket server untuk real-time messaging:

```java
@Configuration
@EnableWebSocketMessageBroker
public class WebSocketConfig implements WebSocketMessageBrokerConfigurer {
    // TODO: Implementasikan
}
```

Requirements:
1. Support multiple clients simultaneously
2. Broadcast messages ke all connected clients
3. Implement private messages (point-to-point)
4. Handle client disconnect
5. Store message history

### Pertanyaan
a) WebSocket flow:
   - Handshake process
   - Frame format
   - Subprotocol negotiation

b) Implementasikan dengan STOMP:
   ```java
   @MessageMapping("/chat")
   @SendTo("/topic/messages")
   public Message handleMessage(Message msg) {
       // TODO
   }
   ```

c) Implement features:
   - User presence/status
   - Typing indicator
   - Message acknowledgment

d) Handle edge cases:
   - Reconnection
   - Message ordering
   - Offline message queue

### Bonus
Implementasikan clustering dengan RabbitMQ STOMP relay.

### Output yang Diharapkan

- Broadcast dan private message bisa dibedakan.
- Kamu bisa menjelaskan alur connect, send, dan disconnect.

---

## Problem 4: Rust - TCP Server dengan Tokio

### Soal
Implementasikan multi-client TCP server:

```rust
use tokio::net::{TcpListener, TcpStream};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // TODO: Implementasikan
}
```

Requirements:
1. Listen pada port 8080
2. Accept multiple concurrent connections
3. Echo server - read dari client, write kembali
4. Graceful shutdown
5. Error handling

### Pertanyaan
a) Implementasikan features:
   - Connection pooling
   - Keepalive mechanism
   - Message framing
   - Binary protocol parsing

b) Optimize for:
   - Throughput
   - Latency
   - Memory efficiency

c) Implementasikan custom protocol:
   - Message format (length-prefixed)
   - Request-response handling
   - Message types

d) Test dengan load:
   ```bash
   ab -n 1000 -c 100 localhost:8080
   ```

### Bonus
Implementasikan TLS/SSL encryption dengan `tokio-tls`.

### Output yang Diharapkan

- Server menerima banyak client secara bersamaan.
- Shutdown dan echo flow bisa dijelaskan.

---

## Problem 5: Java Spring Boot - gRPC & Protocol Buffers

### Soal
Implementasikan gRPC service untuk high-performance communication:

```protobuf
syntax = "proto3";

service DataService {
    rpc GetData(DataRequest) returns (DataResponse);
    rpc StreamData(Empty) returns (stream DataItem);
}
```

Requirements:
1. Define protobuf messages dan service
2. Implement server-side service
3. Implement client yang consume service
4. Support bidirectional streaming
5. Error handling dengan status codes

### Pertanyaan
a) gRPC advantages vs REST:
   - Performance
   - Bandwidth
   - Type safety
   - Streaming capabilities

b) Implementasikan berbagai RPC types:
   - Unary RPC
   - Server streaming
   - Client streaming
   - Bidirectional streaming

c) Handle metadata:
   ```java
   Metadata headers = new Metadata();
   headers.put(Metadata.Key.of("authorization", 
       Metadata.ASCII_STRING_MARSHALLER), "token");
   ```

d) Implementasikan interceptor untuk:
   - Authentication
   - Logging
   - Error handling

### Bonus
Implementasikan gRPC Gateway untuk REST compatibility.

### Output yang Diharapkan

- Kamu bisa membandingkan gRPC vs REST.
- Streaming dan metadata dapat dijelaskan.

---

## Problem 6: Rust - gRPC dengan Tonic

### Soal
Implementasikan gRPC service menggunakan Tonic:

```rust
use tonic::{transport::Server, Request, Response, Status};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // TODO: Implementasikan
}
```

Requirements:
1. Define `.proto` file
2. Generate Rust code dengan `tonic-build`
3. Implement service handler
4. Build async client
5. Test dengan multiple concurrent requests

### Pertanyaan
a) Tonic architecture:
   - Codec negotiation
   - Compression support
   - Error handling

b) Implementasikan:
   - Custom serialization
   - Middleware/interceptor
   - Connection pooling

c) Performance optimization:
   - Buffer tuning
   - Compression strategies
   - Connection reuse

d) Test dengan benchmarks

### Bonus
Implementasikan health check service dan load balancing support.

---

## Problem 7: Java Spring Boot - API Rate Limiting & Throttling

### Soal
Implementasikan rate limiting untuk REST API:

```java
@RestController
@RequestMapping("/api")
public class RateLimitedController {
    // TODO: Implementasikan
}
```

Requirements:
1. Token bucket algorithm
2. Per-user rate limits
3. Per-endpoint rate limits
4. Return 429 Too Many Requests
5. Include remaining quota di response headers

### Pertanyaan
a) Rate limiting strategies:
   - Token bucket
   - Sliding window
   - Fixed window
   - Leaky bucket

b) Implementasikan:
   ```java
   @Bean
   public RateLimiter rateLimiter() {
       return RateLimiter.create(10.0); // 10 requests/sec
   }
   ```

c) Distributed rate limiting:
   - Redis-based implementation
   - Synchronized across instances

d) Monitor dan log:
   - Rate limit violations
   - User patterns
   - Quota usage

### Bonus
Implementasikan adaptive rate limiting berdasarkan server load.

---

## Problem 8: Rust - DNS Resolution & Network Stack

### Soal
Implementasikan DNS resolver dengan caching:

```rust
use std::net::IpAddr;

async fn resolve_domain(domain: &str) -> Result<Vec<IpAddr>, Box<dyn std::error::Error>> {
    // TODO: Implementasikan
}
```

Requirements:
1. Async DNS resolution
2. Result caching dengan TTL
3. Support IPv4 dan IPv6
4. Parallel lookups
5. Error handling

### Pertanyaan
a) DNS resolution process:
   - Recursive vs iterative
   - Caching behavior
   - TTL handling

b) Implementasikan dengan:
   - `tokio::net::lookup_host`
   - `trust-dns-resolver` crate
   - Custom cache layer

c) Handle edge cases:
   - NXDOMAIN
   - Timeout
   - SERVFAIL
   - Empty results

d) Monitor dan metrics:
   - Cache hit rate
   - Resolution time
   - Error rate

### Bonus
Implementasikan DNS load balancing dengan health checks.
