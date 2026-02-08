use anyhow::Result;
use sqlx::{Sqlite, SqlitePool, migrate::MigrateDatabase, Executor};
use sqlx::sqlite::SqliteRow;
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

pub async fn execute_query<'e, E>(
    executor: E,
    query: &'e str,
) -> Result<Vec<SqliteRow>, Box<dyn Error>>
where
    E: Executor<'e, Database = Sqlite>,
{
    let rows = sqlx::query(query)
        .fetch_all(executor)
        .await?;

    Ok(rows)
}

pub async fn execute_query_with_param<'e, E>(
    executor: E,
    query: &'e str,
    param: &'e str,
) -> Result<Vec<SqliteRow>, Box<dyn std::error::Error>>
where
    E: Executor<'e, Database = Sqlite>,
{
    let rows = sqlx::query(query)
        .bind(param)
        .fetch_all(executor)
        .await?;

    Ok(rows)
}