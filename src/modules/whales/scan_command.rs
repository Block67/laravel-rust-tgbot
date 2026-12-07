use laravel::console::{Console, command};

use crate::modules::whales::ScanBlock;
use crate::modules::whales::bitcoin;

/// Scan a Bitcoin block for whale transfers now (the latest block by default).
#[command("whales:scan")]
async fn whales_scan(
    /// The block height to scan.
    height: Option<i64>,
    console: &mut Console,
) -> laravel::Result<()> {
    let height = match height {
        Some(height) => height,
        None => bitcoin::tip_height().await?,
    };

    ScanBlock { height }.dispatch().await?;

    console.success(format!("Block {height} queued for scanning."));

    Ok(())
}
