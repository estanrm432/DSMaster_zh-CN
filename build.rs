fn main() {
    println!("cargo:rerun-if-changed=assets/dsmaster.rc");
    println!("cargo:rerun-if-changed=assets/dsmaster.manifest");
    println!("cargo:rerun-if-changed=assets/icon.ico");
    println!("cargo:rerun-if-env-changed=CARGO_PKG_VERSION");
    #[cfg(target_os = "windows")]
    {
        let major = std::env::var("CARGO_PKG_VERSION_MAJOR").unwrap_or_else(|_| "0".to_owned());
        let minor = std::env::var("CARGO_PKG_VERSION_MINOR").unwrap_or_else(|_| "0".to_owned());
        let patch = std::env::var("CARGO_PKG_VERSION_PATCH").unwrap_or_else(|_| "0".to_owned());
        let macros = [
            format!("VER_MAJOR={major}"),
            format!("VER_MINOR={minor}"),
            format!("VER_PATCH={patch}"),
        ];
        embed_resource::compile("assets/dsmaster.rc", &macros)
            .manifest_required()
            .unwrap();
    }
}
