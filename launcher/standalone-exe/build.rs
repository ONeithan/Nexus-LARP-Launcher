use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let icon_path = manifest_dir
        .join("..")
        .join("src-tauri")
        .join("icons")
        .join("icon.ico");
    let icon_canonical = fs::canonicalize(&icon_path).unwrap_or(icon_path);
    // Strip Windows extended-length prefix (\\?\) because windres does not accept it inside .rc files
    let icon_str = icon_canonical
        .to_string_lossy()
        .trim_start_matches(r"\\?\")
        .replace('\\', "/");

    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=../src-tauri/icons/icon.ico");
    println!("cargo:rerun-if-changed=payload.zip");
    println!("cargo:rerun-if-changed=hydra.zip");

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR"));
    let rc_path = out_dir.join("app.rc");
    let res_path = out_dir.join("app.res");

    let rc_content = format!(
        r#"1 ICON "{icon}"

1 VERSIONINFO
FILEVERSION 1,0,13,0
PRODUCTVERSION 1,0,13,0
FILEFLAGSMASK 0x3fL
FILEFLAGS 0x0L
FILEOS 0x40004L
FILETYPE 0x1L
FILESUBTYPE 0x0L
BEGIN
  BLOCK "StringFileInfo"
  BEGIN
    BLOCK "040904B0"
    BEGIN
      VALUE "FileDescription", "Nexus LARP Launcher\0"
      VALUE "FileVersion", "1.0.13\0"
      VALUE "InternalName", "Nexus-LARP-Launcher\0"
      VALUE "OriginalFilename", "Nexus-LARP-Launcher.exe\0"
      VALUE "ProductName", "Nexus LARP Launcher\0"
      VALUE "ProductVersion", "1.0.13\0"
    END
  END
  BLOCK "VarFileInfo"
  BEGIN
    VALUE "Translation", 0x0409, 1200
  END
END
"#,
        icon = icon_str
    );

    fs::write(&rc_path, rc_content).expect("failed to write app.rc");

    let windres = env::var("WINDRES").unwrap_or_else(|_| "windres".to_string());
    let status = Command::new(&windres)
        .args(["-O", "coff"])
        .arg(&rc_path)
        .arg(&res_path)
        .status()
        .unwrap_or_else(|e| panic!("failed to invoke {windres}: {e}"));

    if !status.success() {
        panic!("{windres} exited with status {status}");
    }

    println!("cargo:rustc-link-arg={}", res_path.display());
}
