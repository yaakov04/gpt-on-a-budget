use crate::database_chida;
use crate::llm_chida;

async fn run_async() {
    // iniciando BD
    let db_url = "/home/diegoantonio/Repo/personal/master-dir-gpt-on-a-budget/gpt-on-a-budget/data/db_chida.sqlite";
    log::info!("Using database URL: {}", db_url);
    let db_pool = database_chida::connection::init_db(db_url)
        .await
        .expect("Failed to initialize database");

    let llms_result = llm_chida::repository::get_all(&db_pool).await;

    let llms = match llms_result {
        Ok(result) => result,
        Err(e) => {
            log::error!("Error al extraer el resultado: {}", e);
            return;
        }
    };

    for llm in llms {
        // get provider
        let provider_result =
            llm_chida::repository::get_provider_by_id(&db_pool, llm.provider_id).await;

        let provider = match provider_result {
            Ok(result) => result,
            Err(e) => {
                log::error!("Error al ejecutar la consulta: {}", e);
                return; // Salida temprana en caso de error
            }
        };

        println!("Id: {}", llm.id);
        println!("Model: {}", llm.model_name);
        println!("Provider: {}", provider.provider_name);
        println!("is_default: {}", llm.is_default);
        println!()
    }

    // ========================================

    let selected_model_id = 3;
    println!("Modelo seleccionado: {}", selected_model_id);

    let gtp4_result = 
    llm_chida::repository::get_by_id(&db_pool, selected_model_id).await;

    let gpt4 = match gtp4_result {
        Ok(result) => result,
        Err(e) => {
            log::error!("Error al extraer el resultado: {}", e);
            return;
        }
    };

    let provider_result = 
    llm_chida::repository::get_provider_by_id(&db_pool, gpt4.provider_id).await;
    let provider = match provider_result {
        Ok(result) => result,
        Err(e) => {
            log::error!("Error al ejecutar la consulta: {}", e);
            return; // Salida temprana en caso de error
        }
    };

    println!("Modelo encontrado: {}", gpt4.model_name);
    println!("Provider: {}", provider.provider_name);
}

pub fn run() {
    log::info!("Hola Prueba");
    tokio::runtime::Runtime::new()
        .unwrap()
        .block_on(run_async());
}
