use sqlx::{Row, SqlitePool};

use crate::database_chida;
use crate::database_chida::models::llm::LlmModel;
use crate::database_chida::models::llm_provider::LlmProviderModel;

pub type DbPool = SqlitePool;

pub async fn get_all(db_pool: &DbPool) -> Result<Vec<LlmModel>, Box<dyn std::error::Error>> {
    // obtener los llm
    let consulta = "SELECT id, model_name, provider_id, is_default FROM llm_models;";

    // obteniendo la respuesta cruda
    let llm_raw_results = 
    database_chida::connection::execute_query(
        db_pool, 
        consulta).await;

    // extrayendo las filas
    let llm_results = match llm_raw_results {
        Ok(rows) => rows,
        Err(e) => {
            log::error!("Error al ejecutar la consulta: {}", e);
            return Err(Box::from("Error ejecutando la consulta"));  // Salida temprana en caso de error
        }
    };

    // Mapeando las filas de resultados a estructuras Llm
    let mut llms = Vec::new();

    for row in llm_results {
        let llm = LlmModel {
            id: row.get("id"),
            model_name: row.get("model_name"),
            provider_id: row.get("provider_id"),
            is_default: row.get("is_default"),
        };

        llms.push(llm);
    }

    Ok(llms) // return
}

pub async fn get_by_id(db_pool: &DbPool, id:i32) -> Result<LlmModel, Box<dyn std::error::Error>> {
    // obtener los llm
    //let consulta = "SELECT id, model_name, provider_id, is_default FROM llm_models WHERE id = ?;";
    let consulta = r#"
        SELECT id, model_name, provider_id, is_default
        FROM llm_models 
        WHERE id = ?
        LIMIT 1
        ;
    "#;

    // obteniendo la respuesta cruda
    let llm_raw_results = database_chida::connection::execute_query_with_param(
        db_pool, 
        consulta, 
        &id.to_string()
    ).await;

    // extrayendo las filas
    let llm_results = match llm_raw_results {
        Ok(rows) => rows,
        Err(e) => {
            log::error!("Error al ejecutar la consulta: {}", e);
            return Err(Box::from("Error ejecutando la consulta"));  // Salida temprana en caso de error
        }
    };

    // validar al menos un resultado
    if  llm_results.is_empty() {
        log::error!("No se encontraron resultados para el ID proporcionado.");
        return Err(Box::from("No se encontraron resultados para el ID proporcionado."));
    }

    // extrayendo el 1er elemento
    let row = &llm_results[0];

    // mapeando el elemento
    let llm = LlmModel {
        id: row.get("id"),
        model_name: row.get("model_name"),
        provider_id: row.get("provider_id"),
        is_default: row.get("is_default"),
    };

    Ok(llm)
}

pub async fn get_default(db_pool: &DbPool) -> Result<LlmModel, Box<dyn std::error::Error>> {
    // obtener los llm
    let consulta = r#"
        SELECT id, model_name, provider_id, is_default
        FROM llm_models 
        WHERE id = ?
        LIMIT 1
        ;
    "#;

    // obteniendo la respuesta cruda
    let llm_raw_results = database_chida::connection::execute_query_with_param(
        db_pool, 
        consulta, 
        "1"
    ).await;

    // extrayendo las filas
    let llm_results = match llm_raw_results {
        Ok(rows) => rows,
        Err(e) => {
            log::error!("Error al ejecutar la consulta: {}", e);
            return Err(Box::from("Error ejecutando la consulta"));  // Salida temprana en caso de error
        }
    };

    // validar al menos un resultado
    if  llm_results.is_empty() {
        log::error!("No se encontraron resultados para el ID proporcionado.");
        return Err(Box::from("No se encontraron resultados para el ID proporcionado."));
    }

    // extrayendo el 1er elemento
    let row = &llm_results[0];

    // mapeando el elemento
    let llm = LlmModel {
        id: row.get("id"),
        model_name: row.get("model_name"),
        provider_id: row.get("provider_id"),
        is_default: row.get("is_default"),
    };

    Ok(llm)
}

pub async fn set_default(db_pool: &DbPool, id: i32) -> Result<(), Box<dyn std::error::Error>> {
    let mut transaction = match db_pool.begin().await {
        Ok(result) => result,
        Err(e) => {
            log::error!("Error al iniciar la transacción: {}", e);
            return Err(Box::from("Error al iniciar la transacción"));
        }
    };

    // Reset default
    let query_reset_default = "UPDATE llm_models SET is_default = 0";
    if let Err(e) = database_chida::connection::execute_command_with_params(
        transaction.as_mut(),
        query_reset_default,
        |qb| qb,
    ).await {
        log::error!("Error en reset default: {}", e);
        return Err(e);
    }

    // Set new default
    let query_set_default = "UPDATE llm_models SET is_default = 1 WHERE id = ?";
    match database_chida::connection::execute_command_with_params(
        transaction.as_mut(),
        query_set_default,
        |qb| qb.bind(id),
    ).await {
        Ok(result) if result.rows_affected() == 1 => {}
        Ok(result) => {
            log::warn!(
                "Actualización de default afectó {} filas, se esperaba 1",
                result.rows_affected()
            );
        }
        Err(e) => {
            log::error!("Error al establecer nuevo default: {}", e);
            return Err(e);
        }
    }

    transaction.commit().await?;
    Ok(())
}


pub async fn get_provider_by_id(db_pool: &DbPool, id:i32) -> Result<LlmProviderModel, Box<dyn std::error::Error>> {
        let consulta = r#"
        SELECT id, provider_name
        FROM llm_providers 
        WHERE id = ?
        LIMIT 1
        ;
    "#;

    let llm_provider_raw_result = database_chida::connection::execute_query_with_param(
        db_pool, 
        consulta, 
        &id.to_string()
    ).await;

    let llm_provider_result = match llm_provider_raw_result {
        Ok(rows) => rows,
        Err(e) => {
            log::error!("Error al ejecutar la consulta: {}", e);
            return Err(Box::from("Error ejecutando la consulta"));  // Salida temprana en caso de error
        }
    };

    if llm_provider_result.is_empty() {
        log::error!("No se encontraron providers para el ID proporcionado.");
        return Err(Box::from("No se encontraron providers para el ID proporcionado."));
    }

    // extrayendo el 1er elemento
    let row = &llm_provider_result[0];

    let llm_provider = LlmProviderModel {
        id: row.get("id"),
        provider_name: row.get("provider_name"),
    };

    Ok(llm_provider)
}
