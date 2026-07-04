use anyhow::Result;
use sqlx::{Sqlite, SqlitePool, migrate::MigrateDatabase, Executor};
use sqlx::query::Query;
use sqlx::sqlite::{SqliteQueryResult, SqliteRow, SqliteConnectOptions};
use std::str::FromStr;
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

    let options = SqliteConnectOptions::from_str(db_url)?
        .foreign_keys(true);

    let pool = SqlitePool::connect_with(options).await?;

    log::info!("Running migrations...");
    sqlx::migrate!("./migrations").run(&pool).await?;
    log::info!("Migrations completed.");

    Ok(pool)
}


pub async fn execute_query<'e, E>(
    executor: E,
    query: &'e str,
) -> Result<Vec<SqliteRow>, Box<dyn Error + Send + Sync>>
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
) -> Result<Vec<SqliteRow>, Box<dyn std::error::Error + Send + Sync>>
where
    E: Executor<'e, Database = Sqlite>,
{
    let rows = sqlx::query(query)
        .bind(param)
        .fetch_all(executor)
        .await?;

    Ok(rows)
}

pub async fn execute_query_with_params<'e, E, F>(
    executor: E,
    query: &'e str,
    bind_params: F,
) -> Result<Vec<SqliteRow>, Box<dyn std::error::Error + Send + Sync>>
where
    E: sqlx::Executor<'e, Database = sqlx::Sqlite>,
    F: FnOnce(Query<'e, Sqlite, <Sqlite as sqlx::database::HasArguments<'e>>::Arguments>)
        -> Query<'e, Sqlite, <Sqlite as sqlx::database::HasArguments<'e>>::Arguments>,
{
    let query_builder = sqlx::query(query);
    let query_builder = bind_params(query_builder);

    let rows = query_builder
        .fetch_all(executor)
        .await?;

    Ok(rows)
}

pub async fn execute_command_with_params<'e, E, F>(
    executor: E,
    query: &'e str,
    bind_params: F,
) -> Result<SqliteQueryResult, Box<dyn std::error::Error + Send + Sync>>
where
    E: sqlx::Executor<'e, Database = sqlx::Sqlite>,
    F: FnOnce(Query<'e, Sqlite, <Sqlite as sqlx::database::HasArguments<'e>>::Arguments>)
        -> Query<'e, Sqlite, <Sqlite as sqlx::database::HasArguments<'e>>::Arguments>,
{
    let query_builder = sqlx::query(query);
    let query_builder = bind_params(query_builder);

    let result = query_builder
        .execute(executor)
        .await?;

    Ok(result)
}
