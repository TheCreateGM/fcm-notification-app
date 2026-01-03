use tauri::plugin::{Builder, TauriPlugin};
use tauri::{AppHandle, Runtime};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct FCMToken {
    pub token: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct FCMConfig {
    pub sender_id: String,
}

/// Initialize the FCM plugin
pub fn init<R: Runtime>() -> TauriPlugin<R> {
    Builder::new("fcm")
        .invoke_handler(tauri::generate_handler![get_fcm_token])
        .setup(|_app, _api| {
            println!("FCM plugin initialized successfully");
            Ok(())
        })
        .build()
}

/// Get the FCM token
#[tauri::command]
pub async fn get_fcm_token() -> Result<FCMToken, String> {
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

