mod crypto;

use std::{env, fs, path::PathBuf};

#[tauri::command]
fn encr(data: &str) -> Vec<u8> {
    crypto::encrypt(data)
}



#[tauri::command]
fn save(data: &str, file_name: &str) -> bool {
    let bytes_array = crypto::encrypt(data);

    let mut path = PathBuf::from(env::var("USERPROFILE").unwrap());
    path.push("AppData");
    path.push("LocalLow");
    path.push("Team Cherry");
    path.push("Hollow Knight");
    path.push(file_name);

    let path_clone = path.clone();

    let filepath = path_clone.to_str().unwrap();

    match fs::write(path, bytes_array) {
        Ok(_) => true,
        Err(e) => {
            println!("Failed to write to file: {} due to {}", filepath, e);
            false
        },
    }
}

#[tauri::command]
fn decr(data: Vec<u8>) -> String {
    crypto::decrypt(&data)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![encr, decr, save])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}