import Foundation
import FirebaseMessaging
import FirebaseCore
import UserNotifications

@objc public class FCMPlugin: NSObject {
    
    public override init() {
        super.init()
        print("FCMPlugin initialized")
    }
    
    /// Get the FCM token
    public func getFCMToken() -> String {
        var token = "error_getting_token"
        
        let semaphore = DispatchSemaphore(value: 0)
        
        Messaging.messaging().token { result, error in
            if let error = error {
                print("Error getting FCM token: \(error)")
            } else if let tokenValue = result {
                print("FCM Token: \(tokenValue)")
                token = tokenValue
            }
            semaphore.signal()
        }
        
        _ = semaphore.wait(timeout: .now() + 10)
        return token
    }
    
    /// Subscribe to a topic
    public func subscribeToTopic(_ topic: String) {
        Messaging.messaging().subscribe(toTopic: topic) { error in
            if let error = error {
                print("Error subscribing to topic \(topic): \(error)")
            } else {
                print("Successfully subscribed to topic: \(topic)")
            }
        }
    }
    
    /// Unsubscribe from a topic
    public func unsubscribeFromTopic(_ topic: String) {
        Messaging.messaging().unsubscribe(fromTopic: topic) { error in
            if let error = error {
                print("Error unsubscribing from topic \(topic): \(error)")
            } else {
                print("Successfully unsubscribed from topic: \(topic)")
            }
        }
    }
    
    /// Request notification permissions
    public func requestNotificationPermissions() {
        UNUserNotificationCenter.current().requestAuthorization(options: [.alert, .badge, .sound]) { granted, error in
            if let error = error {
                print("Error requesting notification permissions: \(error)")
            } else {
                print("Notification permissions granted: \(granted)")
            }
        }
    }
}

