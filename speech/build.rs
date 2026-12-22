//! Compiles the bridge to CTranslate2 and makes the import library of its DLL from the names the bridge calls
//! (ctranslate2.def). The DLL is the official one of the Python package of this version, loaded when it is first needed.

use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-changed=src/bridge.cpp");
    println!("cargo:rerun-if-changed=ctranslate2.def");
    let out = PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    let target = std::env::var("TARGET").unwrap();
    cc::Build::new()
        .cpp(true)
        .std("c++17")
        .include("ctranslate2/include")
        .flag("/EHsc")
        .flag("/utf-8")
        .warnings(false)
        .file("src/bridge.cpp")
        .compile("bridge");
    let lib = cc::windows_registry::find_tool(&target, "lib.exe").expect("Visual Studio's lib.exe");
    let made =
        lib.to_command().args(["/nologo", "/def:ctranslate2.def", "/machine:x64"]).arg(format!("/out:{}", out.join("ctranslate2.lib").display())).status();
    assert!(made.is_ok_and(|s| s.success()), "the import library of ctranslate2.dll was not made");
    println!("cargo:rustc-link-search=native={}", out.display());
    println!("cargo:rustc-link-lib=dylib=ctranslate2");
    println!("cargo:rustc-link-lib=dylib=delayimp");
    println!("cargo:rustc-link-arg=/DELAYLOAD:ctranslate2.dll");
}
