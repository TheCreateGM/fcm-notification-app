# FCM Plugin for Tauri

A Tauri plugin for Firebase Cloud Messaging (FCM) push notifications that works on both Android and iOS.

## Features

- Get FCM token
- Subscribe/unsubscribe to topics
- Cross-platform support (Android & iOS)

## Setup

### Android Setup

1. Add your `google-services.json` file to the `android/app/` directory
2. Make sure Firebase is properly configured in your Android project
3. Add the following dependencies to your `android/app/build.gradle`:

```gradle
implementation platform('com.google.firebase:firebase-bom:32.7.0')
implementation 'com.google.firebase:firebase-messaging'
implementation 'com.google.firebase:firebase-analytics'
```

### iOS Setup

1. Add your `GoogleService-Info.plist` file to the iOS project
2. Make sure Firebase is properly configured in your iOS project
3. Add Firebase dependencies to your iOS project

## Usage

```typescript
import { invoke } from "@tauri-apps/api/core";

// Get FCM token
const result = await invoke("get_fcm_token");
console.log("FCM Token:", result.token);
```

## API

### Commands

- `get_fcm_token()` - Returns the FCM token for the device

### Android Methods

- `getFCMToken()` - Get the FCM token
- `subscribeToTopic(topic: String)` - Subscribe to a topic
- `unsubscribeFromTopic(topic: String)` - Unsubscribe from a topic

### iOS Methods

- `getFCMToken()` - Get the FCM token
- `subscribeToTopic(_ topic: String)` - Subscribe to a topic
- `unsubscribeFromTopic(_ topic: String)` - Unsubscribe from a topic
- `requestNotificationPermissions()` - Request notification permissions

## Configuration

Make sure to configure Firebase in your Tauri app:

1. Create a Firebase project
2. Add your app to the Firebase project
3. Download the configuration files:
   - `google-services.json` for Android
   - `GoogleService-Info.plist` for iOS
4. Place these files in the appropriate directories

## Permissions

### Android
- `android.permission.INTERNET`
- `android.permission.WAKE_LOCK`
- `android.permission.VIBRATE`
- `android.permission.RECEIVE_BOOT_COMPLETED`

### iOS
- Push notifications permission (requested automatically)

