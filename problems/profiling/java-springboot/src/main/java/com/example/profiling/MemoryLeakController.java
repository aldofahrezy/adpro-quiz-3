package com.example.profiling;

import java.util.ArrayList;
import java.util.List;

import org.springframework.web.bind.annotation.GetMapping;
import org.springframework.web.bind.annotation.RestController;

@RestController
public class MemoryLeakController {

    private static final List<byte[]> cache = new ArrayList<>();

    @GetMapping("/allocate")
    public String allocate() {
        cache.add(new byte[1024 * 1024]);
        return "Allocated 1MB";
    }
}
