const SOURCES: [&str; 6] = [
    "native/core_simulator/connection.m",
    "native/core_simulator/input.m",
    "native/core_simulator/screen.m",
    "native/macos/controls.m",
    "native/macos/dock.m",
    "native/macos/system.m",
];

fn main() {
    println!("cargo:rerun-if-changed=native");
    cc::Build::new().files(SOURCES).flag("-fobjc-arc").flag("-fblocks").compile("native");
    for framework in ["AppKit", "Foundation", "CoreVideo", "VideoToolbox", "CoreMedia", "IOSurface"] {
        println!("cargo:rustc-link-lib=framework={framework}");
    }
}
