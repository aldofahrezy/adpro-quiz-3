use std::sync::{Arc, Mutex};
use std::thread;

const THREAD_COUNT: usize = 10;
const INCREMENTS_PER_THREAD: usize = 1_000;

fn main() {
    let counter = Arc::new(Mutex::new(0usize));
    let mut handles = Vec::with_capacity(THREAD_COUNT); //vec dengan size 10

    for _ in 0..THREAD_COUNT {
        let counter = Arc::clone(&counter); // add reference count
        handles.push(thread::spawn(move || {
            increment_counter(counter, INCREMENTS_PER_THREAD);
        }));
    }

    for handle in handles {
        handle.join().expect("thread panicked");
    }

    let final_count = *counter.lock().expect("mutex poisoned");

    println!("Concurrency starter is ready.");
    println!("TODO: make the shared counter reach 10_000.");
    println!("Current final count: {final_count}");
}

fn increment_counter(counter: Arc<Mutex<usize>>, times: usize) {
    // TODO: lock the counter and increment it safely.
    for _ in 0..times {
        let mut num = counter.lock().unwrap();
        *num += 1;
    }
}
