use std::sync::mpsc;
use std::thread;

fn main() {
    let (_tx, _rx) = mpsc::channel::<i32>();

    println!("Concurrency starter is ready.");
    println!("Implement producer-consumer with channels, 3 producers, and 1 consumer.");

    let _handle = thread::spawn(|| {
        println!("Worker placeholder for concurrency practice.");
    });
}
