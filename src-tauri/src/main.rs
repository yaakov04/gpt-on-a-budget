// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod prueba_chida;
mod database_chida;
mod llm_chida;
mod conversation;

fn main() {
    // logger
    env_logger::init();
    log::info!("Starting the application...");
    
    prueba_chida::run();

    //gpt_on_a_budget_lib::run();
}
