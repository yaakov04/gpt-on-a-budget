mod commands;
mod conversation;
mod crypto_manager;
mod db;
mod error;
mod llm;
#[cfg(test)]
mod tests;

use tauri::Manager;

fn register_commands<R: tauri::Runtime>(builder: tauri::Builder<R>) -> tauri::Builder<R> {
    builder
        .manage(llm::service::ActiveChats::default())
        .invoke_handler(tauri::generate_handler![
            commands::get_all_conversation,
            commands::create_conversation,
            commands::delete_conversation_by_id,
            commands::get_available_models,
            commands::get_default_model,
            commands::set_default_model,
            commands::chat_with_llm,
            commands::set_api_key,
            commands::has_api_key,
            commands::delete_api_key
        ])
}

async fn run_async() {
    let builder = register_commands(tauri::Builder::default().plugin(tauri_plugin_opener::init()));
    let app = builder
        .build(tauri::generate_context!())
        .expect("error while building tauri application");

    let app_handle = app.handle();
    let db_url = resolve_database_path(app_handle);
    log::info!("Using database URL: {db_url}");
    let db_pool = db::connection::init_db(&db_url)
        .await
        .expect("Failed to initialize database");

    app.manage(db_pool);

    app.run(|_app_handle, _event| {});
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // Encapsulate async logic in a tokio runtime
    tokio::runtime::Runtime::new()
        .unwrap()
        .block_on(run_async());
}

fn resolve_database_path(app: &tauri::AppHandle) -> String {
    let db_name = "db.sqlite";
    let db_path = if cfg!(debug_assertions) {
        // Desarrollo: directorio data/ en la raíz del proyecto
        let manifest_dir = env!("CARGO_MANIFEST_DIR");
        let project_root = std::path::Path::new(manifest_dir).parent().unwrap();
        let data_dir = project_root.join("data");
        if !data_dir.exists() {
            std::fs::create_dir_all(&data_dir).expect("Failed to create data directory");
        }
        data_dir.join(db_name)
    } else {
        // Producción: app data dir de Tauri
        let app_data_dir = app
            .path()
            .app_data_dir()
            .expect("Failed to get app data dir");
        if !app_data_dir.exists() {
            std::fs::create_dir_all(&app_data_dir).expect("Failed to create app data directory");
        }
        app_data_dir.join(db_name)
    };

    format!("sqlite:{}", db_path.to_str().unwrap())
}
