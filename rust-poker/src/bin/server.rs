use rust_poker::network::server;

#[tokio::main]
async fn main() {
    let addr = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "127.0.0.1:7000".into());
    if let Err(e) = server::run(&addr).await {
        eprintln!("server failed: {}", e);
    }
}
