package com.example.networking;

import org.springframework.http.HttpStatus;
import org.springframework.http.ResponseEntity;
import org.springframework.web.bind.annotation.GetMapping;
import org.springframework.web.bind.annotation.RequestMapping;
import org.springframework.web.bind.annotation.RestController;
import reactor.core.publisher.Mono;

@RestController
@RequestMapping("/api")
public class ExternalApiController {

    @GetMapping("/aggregate")
    public Mono<ResponseEntity<String>> aggregate() {
        return Mono.just(ResponseEntity.status(HttpStatus.NOT_IMPLEMENTED)
                .body("Networking starter is ready for WebClient, retry, and circuit breaker work."));
    }
}
