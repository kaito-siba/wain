use tauri_plugin_shell::ShellExt;

#[tauri::command]
pub fn my_custom_command() {
    println!("I was invoked from Javascript!");
}

#[tauri::command]
pub async fn launch_server(app_handle: tauri::AppHandle) {
    let app_handle: tauri::AppHandle = app_handle.clone();
    let output = tauri::async_runtime::spawn(async move {
        app_handle
            .shell()
            .command("codex")
            .args(["app-server"])
            .output()
            .await
            .unwrap()
    });
}
