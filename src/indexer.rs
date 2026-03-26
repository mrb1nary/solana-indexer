//
// fetch_signatures()      → gets list of new signatures from RPC
// fetch_transaction()     → gets full detail for one signature from RPC
// run()                   → the main loop, coordinates everything
//

use std::process::exit;
use std::time::{SystemTime, UNIX_EPOCH};
use solana_client::nonblocking::rpc_client::RpcClient;
use solana_client::rpc_client::GetConfirmedSignaturesForAddress2Config;
use solana_client::rpc_config::{CommitmentConfig, RpcTransactionConfig, UiTransactionEncoding};
use solana_sdk::pubkey::Pubkey;
use solana_sdk::signature::Signature;
use solana_transaction_status::EncodedConfirmedTransactionWithStatusMeta;
use sqlx::SqlitePool;
use crate::db::{get_cursor, insert_transactions, update_cursor, Transaction};

pub async fn fetch_signatures(
    wallet: Pubkey,
    cursor: Option<String>,
    client: &RpcClient,
) -> anyhow::Result<Vec<Signature>> {


    let until: Option<Signature> = cursor
        .map(|s| s.parse::<Signature>())
        .transpose()?;


    let config = GetConfirmedSignaturesForAddress2Config{
        until,
        before: None,
        limit:None,
        commitment: None
    };

     let mut signatures = client.get_signatures_for_address_with_config(&wallet, config).await?;
    println!("{:?}", signatures);

    signatures.sort_by_key(|s| s.slot);

    signatures
        .iter()
        .map(|s| s.signature.parse::<Signature>())
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| anyhow::anyhow!(e))
}

pub async fn fetch_transaction(
    sig: &Signature,
    client: &RpcClient,
) -> anyhow::Result<EncodedConfirmedTransactionWithStatusMeta> {

    let config = RpcTransactionConfig{
        encoding: Some(UiTransactionEncoding::Json),
        commitment: Some(CommitmentConfig::confirmed()),
        max_supported_transaction_version: Some(0),
    };

    let tx = client.get_transaction_with_config(&sig, config).await?;
    Ok(tx)
}

pub async fn run(db: &SqlitePool, wallet: Pubkey, client: &RpcClient) -> anyhow::Result<()> {
    let cursor=get_cursor(db).await?;

    let signatures: Vec<Signature> = fetch_signatures(wallet, cursor, &client).await?;

    if signatures.is_empty(){
            return Ok(())
    }

    let time  = SystemTime::now();
    for signature in signatures {

        let txn = fetch_transaction(&signature, &client).await?;
        let status = if let Some(_) = txn.transaction.meta.unwrap().err{
            0
        } else {
            1
        };
        let txnStruct = Transaction{
            signature: signature.to_string(),
            slot: txn.slot.cast_signed(),
            timestamp: txn.block_time.unwrap(),
            indexed_at: time.duration_since(UNIX_EPOCH)?.as_secs().cast_signed(),
            status
        };


        insert_transactions(&db, txnStruct).await?;
        update_cursor(&db, signature.to_string()).await?;
    }

    Ok(())
}
