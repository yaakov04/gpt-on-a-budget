use crate::conversation;
use crate::conversation::dto::CreateConversationDto;
use crate::database_chida;
use crate::llm_chida;

async fn run_async() {
    // iniciando BD
    let db_url = "/home/diegoantonio/Repo/personal/master-dir-gpt-on-a-budget/gpt-on-a-budget/data/db_chida.sqlite";
    log::info!("Using database URL: {}", db_url);
    let db_pool = database_chida::connection::init_db(db_url)
        .await
        .expect("Failed to initialize database");

    ///////

    // Obtener todos los llm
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


    // obtener uno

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
    println!();


    // obtener default
    println!("Obtener modelo por default");

    let llm_default_result = 
    llm_chida::repository::get_default(&db_pool).await;

    let llm_default = match llm_default_result {
        Ok(result) => result,
        Err(e) => {
            log::error!("Error al extraer el resultado: {}", e);
            return;
        }
    };

    let provider_default_result = 
    llm_chida::repository::get_provider_by_id(&db_pool, llm_default.provider_id).await;
    let provider_default = match provider_default_result {
        Ok(result) => result,
        Err(e) => {
            log::error!("Error al ejecutar la consulta: {}", e);
            return; // Salida temprana en caso de error
        }
    };

    println!("Modelo por default: {}", llm_default.model_name);
    println!("Provider: {}", provider_default.provider_name);
    println!();

    

    // set default
    llm_chida::repository::set_default(&db_pool, 4).await;


    // ========================================

    // crear conversacion
    let create_conversation = CreateConversationDto {
        title: "Otro gato".to_string(),
        llm_model_id: 2
    };
    //conversation::repository::create(&db_pool, create_conversation).await;


    // eliminar
    //conversation::repository::delete_by_id(&db_pool, 3).await;

    // agregar un mensaje
    /*conversation::repository::add_message(
        &db_pool, 
        2, 
        "assistant", 
        "Hola, la verdad es que solo eres un bueno para nada"
    ).await;*/

    // obtener todas las conversaciones
    let conversation_raw_results  = conversation::repository::get_all(&db_pool).await;
    let conversation_results = match conversation_raw_results {
        Ok(result) => result,
        Err(e) => {
            log::error!("Error al extraer el resultado: {}", e);
            return;
        }
    };

    println!("=============Todas las conversaciones=============");
    for conversation in conversation_results {
        // obtener mensajes
        let messages_raw_result = 
        conversation::repository::get_messages_by_conversation_id(
            &db_pool, 
            conversation.id.into()
        ).await;

        let messages_result = match messages_raw_result {
            Ok(result) => result,
            Err(e) => {
                log::error!("Error al extraer los mensajes: {}", e);
                return ;
            }
        };

        println!("Conversacion {}: {}", conversation.id, conversation.title);
        println!("Numeros de mensajes: {}", messages_result.len());
        println!()
    }



}

pub fn run() {
    log::info!("Hola Prueba");
    tokio::runtime::Runtime::new()
        .unwrap()
        .block_on(run_async());
}
