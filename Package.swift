// swift-tools-version: 5.9
import PackageDescription

let package = Package(
    name: "OpenPad",
    platforms: [
        .macOS(.v14)
    ],
    products: [
        .executable(name: "OpenPad", targets: ["OpenPad"]),
        .library(name: "OpenPadCore", targets: ["OpenPadCore"])
    ],
    targets: [
        .target(
            name: "OpenPadCore",
            path: "Sources/OpenPadCore"
        ),
        .executableTarget(
            name: "OpenPad",
            dependencies: ["OpenPadCore"],
            path: "Sources/OpenPad"
        ),
        .testTarget(
            name: "OpenPadCoreTests",
            dependencies: ["OpenPadCore"],
            path: "Tests/OpenPadCoreTests"
        )
    ]
)
