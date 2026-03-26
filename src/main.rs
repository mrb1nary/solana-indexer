mod db;
mod indexer;

use std::error::Error;
use std::str::FromStr;
use solana_client::nonblocking::rpc_client::RpcClient;
use solana_sdk::pubkey::Pubkey;
use crate::db::init;
use crate::indexer::run;

#[tokio::main]
async fn main()->anyhow::Result<()> {
    dotenvy::dotenv().ok();

    let rpc = RpcClient::new("https://api.devnet.solana.com".to_string());
    let wallet = Pubkey::from_str("DzE75Yg3roYp7GtL8oRfUu6yk3etYEPbjV2EKeLjP2GW")?;


    let pool =  init().await?;

    run(&pool, wallet, rpc).await?;


    Ok(())
}
