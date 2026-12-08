// swift-tools-version: 5.10
import PackageDescription

let package = Package(
    name: "BrimMac",
    platforms: [
        .macOS(.v13),
    ],
    products: [
        .executable(
            name: "Brim",
            targets: ["BrimMac"]
        ),
    ],
    targets: [
        .executableTarget(
            name: "BrimMac",
            path: "Sources/BrimMac"
        ),
        .testTarget(
            name: "BrimMacTests",
            dependencies: ["BrimMac"],
            path: "Tests/BrimMacTests"
        ),
    ]
)
