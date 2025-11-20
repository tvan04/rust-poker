use anyhow::Result;
use rust_poker::network::tui;

#[tokio::main]
async fn main() -> Result<()> {
    let addr = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "127.0.0.1:7000".into());
    let name = std::env::args().nth(2).unwrap_or_else(|| "player".into());
    tui::run(&addr, &name).await?;
    Ok(())
}
