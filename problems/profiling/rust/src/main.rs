fn expensive_operation(n: usize) -> u64 {
    (0..n).map(fibonacci).sum()
}

fn fibonacci(n: usize) -> u64 {
    match n {
        0 => 0,
        1 => 1,
        _ => fibonacci(n - 1) + fibonacci(n - 2),
    }
}

fn main() {
    let result = expensive_operation(20);
    println!("Profiling starter result: {result}");
}
