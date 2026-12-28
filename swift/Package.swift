// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "RiceMathExpmath",
    products: [
        .library(name: "RiceMathExpmath", targets: ["RiceMathExpmath"]),
        .executable(name: "RiceMathExpmathExample", targets: ["RiceMathExpmathExample"]),
    ],
    targets: [
        .systemLibrary(name: "CRiceMathExpmath", path: "Sources/CRiceMathExpmath"),
        .target(name: "RiceMathExpmath", dependencies: ["CRiceMathExpmath"]),
        .executableTarget(name: "RiceMathExpmathExample", dependencies: ["RiceMathExpmath"]),
        .testTarget(
            name: "RiceMathExpmathTests",
            dependencies: ["RiceMathExpmath"],
            path: "tests/RiceMathExpmathTests"
        ),
    ],
    swiftLanguageModes: [.v6]
)
