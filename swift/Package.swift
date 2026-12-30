// swift-tools-version:6.0
import PackageDescription

let package = Package(
    name: "RiceMathAgn",
    products: [
        .library(name: "RiceMathAgn", targets: ["RiceMathAgn"]),
        .executable(name: "RiceMathAgnExample", targets: ["RiceMathAgnExample"]),
    ],
    targets: [
        .systemLibrary(name: "CRiceMathAgn", path: "Sources/CRiceMathAgn"),
        .target(name: "RiceMathAgn", dependencies: ["CRiceMathAgn"]),
        .executableTarget(name: "RiceMathAgnExample", dependencies: ["RiceMathAgn"]),
        .testTarget(
            name: "RiceMathAgnTests",
            dependencies: ["RiceMathAgn"],
            path: "tests/RiceMathAgnTests"
        ),
    ],
    swiftLanguageModes: [.v6]
)
