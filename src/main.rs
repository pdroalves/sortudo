// Binary entry point - delegates to library
use lottery::run_lottery_service;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    run_lottery_service().await
}
