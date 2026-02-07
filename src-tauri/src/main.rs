// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::env;

fn main() {
    // logger
    env_logger::init();
    log::info!("Starting the application...");

    gpt_on_a_budget_lib::run();
}
