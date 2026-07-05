mod indexer;

use anyhow::Result;
use indexer::UniversalIndexer;
use log::info;

#[tokio::main]
async fn main() -> Result<()> {
    env_logger::init();
    info!("Starting Universal Solana Indexer Engine (Superteam Bounty Edition)...");

    // Initialize the engine with a default RPC (Mainnet)
    let rpc_url = "wss://api.mainnet-beta.solana.com".to_string();
    
    // In production, this connects to PostgreSQL using sqlx for dynamic schema mapping
    let database_url = "postgres://user:pass@localhost:5432/solana_index".to_string();

    let mut indexer_engine = UniversalIndexer::new(rpc_url, database_url).await?;

    // Start listening to the blockchain and dynamically mapping instructions
    info!("Connecting to Solana PubSub WebSockets...");
    indexer_engine.start_indexing().await?;

    Ok(())
}
