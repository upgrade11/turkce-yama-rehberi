use std::{env, fs, path::PathBuf};

fn main() {
    // Gömülü katalog: derleme sırasında ../../katalog/katalog.json'dan alınır (elle kopya yok).
    let kaynak = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap()).join("../../katalog/katalog.json");
    println!("cargo:rerun-if-changed={}", kaynak.display());
    let hedef = PathBuf::from(env::var("OUT_DIR").unwrap()).join("katalog_gomulu.json");
    fs::copy(&kaynak, &hedef).expect("katalog/katalog.json okunamadı");
    tauri_build::build()
}
