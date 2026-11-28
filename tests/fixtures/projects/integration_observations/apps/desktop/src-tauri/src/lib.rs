#[tauri::command]
fn known_command() -> bool {
    true
}

#[cfg(not(test))]
#[tauri::command]
fn configured_command() -> bool {
    true
}

#[tauri::command]
some_macro!();

pub fn run() {
    tauri::generate_handler![known_command];
}
