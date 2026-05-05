package com.example.concurrency;

import java.util.concurrent.CompletableFuture;

import org.springframework.http.HttpStatus;
import org.springframework.http.ResponseEntity;
import org.springframework.web.bind.annotation.GetMapping;
import org.springframework.web.bind.annotation.PathVariable;
import org.springframework.web.bind.annotation.RequestMapping;
import org.springframework.web.bind.annotation.RestController;

@RestController
@RequestMapping("/process")
public class ThreadPoolController {

    @GetMapping("/{id}")
    public CompletableFuture<ResponseEntity<String>> process(@PathVariable long id) {
        return CompletableFuture.completedFuture(
                ResponseEntity.status(HttpStatus.NOT_IMPLEMENTED)
                        .body("Concurrency starter for request " + id + " is ready for implementation."));
    }
}
