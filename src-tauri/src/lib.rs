mod conversation;
mod database_chida;

use conversation::service as conversationService;
use tauri::Manager;

// Main App Setup
async fn run_async() {
    let builder = tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![conversationService::get_all,]);

    let app = builder
        .build(tauri::generate_context!())
        .expect("error while building tauri application");

    let db_url = "/home/diegoantonio/Repo/personal/master-dir-gpt-on-a-budget/gpt-on-a-budget/data/db_chida.sqlite";
    log::info!("Using database URL: {db_url}");
    let db_pool = database_chida::connection::init_db(db_url)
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
