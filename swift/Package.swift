// swift-tools-version:6.0
import PackageDescription

let package = Package(
    name: "RiceMathSpectralCore",
    products: [
        .library(name: "RiceMathSpectralCore", targets: ["RiceMathSpectralCore"]),
        .executable(name: "RiceMathSpectralCoreExample", targets: ["RiceMathSpectralCoreExample"]),
    ],
    targets: [
        .systemLibrary(name: "CRiceMathSpectralCore", path: "Sources/CRiceMathSpectralCore"),
        .target(name: "RiceMathSpectralCore", dependencies: ["CRiceMathSpectralCore"]),
        .executableTarget(name: "RiceMathSpectralCoreExample", dependencies: ["RiceMathSpectralCore"]),
        .testTarget(
            name: "RiceMathSpectralCoreTests",
            dependencies: ["RiceMathSpectralCore", "CRiceMathSpectralCore"],
            path: "tests/RiceMathSpectralCoreTests"),
    ],
    swiftLanguageModes: [.v6]
)
