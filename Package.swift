// swift-tools-version: 5.9
import PackageDescription

let package = Package(
    name: "MacAppUpdater",
    platforms: [.macOS(.v13)],
    products: [.library(name: "MacAppUpdater", targets: ["MacAppUpdater"])],
    targets: [
        .target(name: "MacAppUpdater"),
        .testTarget(name: "MacAppUpdaterTests", dependencies: ["MacAppUpdater"])
    ]
)
