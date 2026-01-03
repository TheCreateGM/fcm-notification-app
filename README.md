# FCM Notification App

A Tauri application with Firebase Cloud Messaging (FCM) push notification support for both Android and iOS platforms.

## Features

- Cross-platform FCM integration (Android & iOS)
- Custom Tauri plugin for FCM functionality
- Simple UI to display FCM tokens
- Kotlin implementation for Android
- Swift implementation for iOS

## Project Structure

```
fcm-notification-app/
├── src/                    # Frontend (TypeScript/HTML/CSS)
├── src-tauri/             # Tauri backend (Rust)
├── plugins/
│   └── fcm-plugin/        # Custom FCM plugin
│       ├── src/           # Rust plugin code
│       ├── android/       # Android-specific code (Kotlin)
│       └── ios/           # iOS-specific code (Swift)
└── README.md
```

## Prerequisites

### Desktop Development
- Rust (latest stable)
- Node.js (v16 or later)
- System dependencies (see [Tauri prerequisites](https://tauri.app/guides/prerequisites/))

### Mobile Development
- Android SDK (for Android development)
- Xcode (for iOS development)
- Firebase project setup

## Setup

1. **Clone and install dependencies:**
   ```bash
   cd fcm-notification-app
   npm install
   ```

2. **Set up Firebase:**
   - Create a Firebase project
   - Add Android and iOS apps to your Firebase project
   - Download configuration files:
     - `google-services.json` → `plugins/fcm-plugin/android/app/`
     - `GoogleService-Info.plist` → `plugins/fcm-plugin/ios/`

3. **Initialize mobile development:**
   ```bash
   # For Android
   npm run tauri android init
   
   # For iOS (on macOS)
   npm run tauri ios init
   ```

## Running the Application

### Desktop
```bash
npm run tauri dev
```

### Android
```bash
npm run tauri android dev
```

### iOS (macOS only)
```bash
npm run tauri ios dev
```

## FCM Plugin Usage

The custom FCM plugin provides the following functionality:

### Rust API
```rust
// Get FCM token
let result = invoke("get_fcm_token").await?;
```

### Frontend Usage
```typescript
import { invoke } from "@tauri-apps/api/core";

// Get FCM token
const result = await invoke("get_fcm_token");
console.log("FCM Token:", result.token);
```

### Android (Kotlin)
```kotlin
val fcmPlugin = FCMPlugin(context)
val token = fcmPlugin.getFCMToken()
fcmPlugin.subscribeToTopic("news")
```

### iOS (Swift)
```swift
let fcmPlugin = FCMPlugin()
let token = fcmPlugin.getFCMToken()
fcmPlugin.subscribeToTopic("news")
fcmPlugin.requestNotificationPermissions()
```

## Configuration

### Android Configuration
- Add Firebase dependencies in `plugins/fcm-plugin/android/build.gradle`
- Configure permissions in `AndroidManifest.xml`
- Place `google-services.json` in the correct directory

### iOS Configuration
- Add Firebase dependencies in `Package.swift`
- Configure capabilities in Xcode
- Place `GoogleService-Info.plist` in the correct directory

## Development Notes

- The plugin structure follows Tauri v2 plugin development guidelines
- Platform-specific code is separated into `android/` and `ios/` directories
- The Rust plugin acts as a bridge between the frontend and native code
- Firebase configuration files are required for proper functionality

## Troubleshooting

1. **Android SDK not found:** Set `ANDROID_HOME` environment variable
2. **Firebase not working:** Ensure configuration files are in the correct locations
3. **Build errors:** Check that all dependencies are properly installed
4. **Token not retrieved:** Verify Firebase project setup and permissions

## Next Steps

- Implement push notification handling
- Add topic subscription/unsubscription UI
- Implement notification scheduling
- Add notification history tracking