use sqlx::{FromRow, SqlitePool};

#[derive(Debug, sqlx::FromRow)]
pub struct Transaction {
    pub signature: String,
    pub slot: i64,
    pub timestamp: i64,
    pub indexed_at: i64,
    pub status: i64,
}

#[derive(FromRow)]
struct CursorRow {
    last_signature: Option<String>,
}

pub async fn init() -> anyhow::Result<SqlitePool> {
    let db = SqlitePool::connect(&std::env::var("DATABASE_URL")?).await?;

    sqlx::migrate!("./migrations").run(&db).await?;
    println!("Database connected successfully");
    Ok(db)
}

pub async fn insert_transactions(
    pool: &SqlitePool,
    transaction: Transaction,
) -> anyhow::Result<()> {
    sqlx::query!(
    "INSERT OR IGNORE INTO transactions (signature, slot, timestamp, status) VALUES (?1, ?2, ?3, ?4)",
        transaction.signature,
        transaction.slot,
        transaction.timestamp,
        transaction.status,
    ).execute(pool).await?;

    Ok(())
}

pub async fn get_transactions(pool: &SqlitePool) -> anyhow::Result<Vec<Transaction>> {
    let txn = sqlx::query_as!(
        Transaction,
        "SELECT signature, slot, timestamp, indexed_at, status FROM transactions"
    )
    .fetch_all(pool)
    .await?;

    Ok(txn)
}

pub async fn get_cursor(pool: &SqlitePool) -> anyhow::Result<Option<String>> {
    let txn = sqlx::query_as!(CursorRow, "SELECT last_signature FROM cursor")
        .fetch_optional(pool)
        .await?;

    Ok(txn.and_then(|row| row.last_signature))
}

pub async fn update_cursor(pool: &SqlitePool, last_signature: String) -> anyhow::Result<()> {
    let txn = sqlx::query!(
        "INSERT INTO cursor (id, last_signature)
        VALUES (1, ?1)
        ON CONFLICT (id) DO UPDATE SET last_signature = ?1",
        last_signature
    )
    .execute(pool)
    .await?;

    println!("Update cursor result: {:?}", txn);
    Ok(())
}
