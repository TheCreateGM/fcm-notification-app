// swift-tools-version: 5.9
import PackageDescription

let package = Package(
    name: "FCMPlugin",
    platforms: [
        .iOS(.v13)
    ],
    products: [
        .library(
            name: "FCMPlugin",
            targets: ["FCMPlugin"]
        ),
    ],
    dependencies: [
        .package(url: "https://github.com/firebase/firebase-ios-sdk", from: "10.0.0")
    ],
    targets: [
        .target(
            name: "FCMPlugin",
            dependencies: [
                .product(name: "FirebaseMessaging", package: "firebase-ios-sdk"),
                .product(name: "FirebaseCore", package: "firebase-ios-sdk")
            ]
        ),
    ]
)

