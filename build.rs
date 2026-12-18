use std::process::Command;

const MDCOMP_LIBS: [&str; 9] = [
    "comper", "comperx", "enigma", "kosinski", "kosplus", "lzkn1", "nemesis", "rocket", "snkrle",
];

fn main() {
    slint_build::compile("ui/app-window.slint").expect("Slint build failed");

    Command::new("cmake")
        .args(["-S", ".", "-B", "build", "-G", "Unix Makefiles"])
        .current_dir("vendor/mdcomp")
        .status()
        .expect("[Error] Failed to build mdcomp makefiles");

    Command::new("cmake")
        .args(["--build", "build", "-j2"])
        .current_dir("vendor/mdcomp")
        .status()
        .expect("[Error] Failed to build mdcomp");

    println!("cargo:rustc-link-search=vendor/mdcomp/build/");
    for lib in MDCOMP_LIBS {
        println!("cargo:rustc-link-lib=dylib={lib}");

        // TODO: Are both of these needed?  Probably not?
        println!("cargo:rerun-if-changed=vendor/mdcomp/include/mdcomp/{lib}.hh");
        // println!("cargo:rerun-if-changed=vendor/mdcomp/build/{lib}.so");
    }

    cxx_build::bridge("src/compression.rs")
        .file("vendor/bridge.cpp")
        .include("vendor/mdcomp/include")
        .include("target/cxxbridge")
        .std("c++14")
        .compile("mdcomp-bridge");

    println!("cargo:rerun-if-changed=src/compression.rs");

    println!("cargo:rustc-link-arg=-Wl,-rpath,vendor/mdcomp/build");
}
