use reqwest::Client;

#[tokio::main]
async fn main() {
    let _client = Client::new();

    println!("Networking starter is ready.");
    println!("Implement concurrent HTTP requests, timeout handling, and JSON parsing.");
}
