mod db;
mod indexer;

use std::process::exit;
use std::str::FromStr;
use clap::Parser;
use solana_client::nonblocking::rpc_client::RpcClient;
use solana_sdk::pubkey::Pubkey;
use crate::db::init;
use crate::indexer::run;

#[derive(Parser, Debug)]
struct Cli{
    wallet: String
}
#[tokio::main]
async fn main()->anyhow::Result<()> {
    dotenvy::dotenv().ok();

    let args = Cli::parse();
    
    println!("You are indexing for {:?}",args.wallet);

    let rpc = RpcClient::new("https://api.devnet.solana.com".to_string());
    let wallet = Pubkey::from_str(&args.wallet)?;


    let pool =  init().await?;

    run(&pool, wallet, rpc).await?;


    Ok(())
}
