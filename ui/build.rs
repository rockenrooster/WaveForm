//! Embeds the icon, version information and application manifest. The four-part version lives in
//! ui/VERSION (build.ps1 and release.ps1 write it); Cargo's own version field cannot hold it.

use std::env;
use std::fs;
use std::path::PathBuf;

fn main() {
    let dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("manifest dir"));
    let out = PathBuf::from(env::var("OUT_DIR").expect("out dir"));

    let version_file = dir.join("VERSION");
    println!("cargo:rerun-if-changed={}", version_file.display());
    let version = fs::read_to_string(&version_file).expect("ui/VERSION").trim().to_string();
    let parts: Vec<u16> = version.split('.').map(|part| part.parse().expect("numeric version part")).collect();
    assert_eq!(parts.len(), 4, "ui/VERSION must be x.y.z.w");
    println!("cargo:rustc-env=WAVEFORM_VERSION={version}");

    let icon = dir.join("assets/WaveForm.ico");
    println!("cargo:rerun-if-changed={}", icon.display());
    let comma = format!("{},{},{},{}", parts[0], parts[1], parts[2], parts[3]);
    let script = format!(
        r#"#pragma code_page(65001)
1 ICON "{icon}"
1 VERSIONINFO
FILEVERSION {comma}
PRODUCTVERSION {comma}
FILEFLAGSMASK 0x3fL
FILEFLAGS 0x0L
FILEOS 0x40004L
FILETYPE 0x1L
FILESUBTYPE 0x0L
BEGIN
    BLOCK "StringFileInfo"
    BEGIN
        BLOCK "040904b0"
        BEGIN
            VALUE "CompanyName", "StaticTrapeze"
            VALUE "FileDescription", "WaveForm"
            VALUE "FileVersion", "{version}"
            VALUE "InternalName", "WaveForm"
            VALUE "OriginalFilename", "WaveForm.exe"
            VALUE "ProductName", "WaveForm"
            VALUE "ProductVersion", "{version}"
        END
    END
    BLOCK "VarFileInfo"
    BEGIN
        VALUE "Translation", 0x409, 1200
    END
END
"#,
        icon = icon.display().to_string().replace('\\', "/"),
    );
    let rc = out.join("app.rc");
    fs::write(&rc, script).expect("write app.rc");
    embed_resource::compile(&rc, embed_resource::NONE).manifest_required().expect("compile resources");

    let manifest = dir.join("app.manifest");
    println!("cargo:rerun-if-changed={}", manifest.display());
    println!("cargo:rustc-link-arg-bins=/MANIFEST:EMBED");
    println!("cargo:rustc-link-arg-bins=/MANIFESTINPUT:{}", manifest.display());
    println!("cargo:rustc-link-arg-bins=/MANIFESTUAC:NO");
}
