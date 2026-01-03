use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct FCMToken {
    pub token: String,
}

// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

/// Get the FCM token
#[tauri::command]
async fn get_fcm_token() -> Result<FCMToken, String> {
    println!("FCM: get_fcm_token command called");
    
    // This will be implemented by the mobile platform-specific code
    // For now, return a placeholder with timestamp for debugging
    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|e| format!("Time error: {}", e))?
        .as_secs();
    
    println!("FCM: Returning placeholder token with timestamp: {}", timestamp);
    
    Ok(FCMToken {
        token: format!("fcm_placeholder_token_{}", timestamp),
    })
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    println!("Starting Tauri application with FCM functionality");
    
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![greet, get_fcm_token])
        .setup(|app| {
            println!("Tauri app setup completed");
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
