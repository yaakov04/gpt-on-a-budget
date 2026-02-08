use anyhow::Result;
use sqlx::{SqlitePool, Sqlite, migrate::MigrateDatabase, Pool};
use std::error::Error;

pub type DbPool = SqlitePool;

pub async fn init_db(db_url: &str) -> Result<DbPool> {
    log::info!("Attempting to initialize database at: {}", db_url);
    
    if !Sqlite::database_exists(db_url).await.unwrap_or(false) {
        log::info!("Database does not exist, creating it...");
        Sqlite::create_database(db_url).await?;
        log::info!("Database created successfully.");
    } else {
        log::info!("Database already exists.");
    }

    let pool = SqlitePool::connect(db_url).await?;
    log::info!("Running migrations...");
    sqlx::migrate!("./migrations").run(&pool).await?;
    log::info!("Migrations completed.");

    Ok(pool)
}

pub async fn execute_query(pool: &Pool<Sqlite>, query: &str) -> Result<Vec<sqlx::sqlite::SqliteRow>, Box<dyn Error>> {
    let rows = sqlx::query(query)
        .fetch_all(pool)
        .await
        .map_err(|e| e.to_string())?;

    Ok(rows)
}

pub async fn execute_query_with_param(
    pool: &Pool<Sqlite>, 
    query: &str, 
    param: &str,
) -> Result<Vec<sqlx::sqlite::SqliteRow>, Box<dyn Error>> {
    let rows = sqlx::query(query)
        .bind(param)
        .fetch_all(pool)
        .await
        .map_err(|e| e.to_string())?;

    Ok(rows)
}