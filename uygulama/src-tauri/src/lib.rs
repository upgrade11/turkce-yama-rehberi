mod eslestirme;
mod hata;
mod katalog;
mod komutlar;
mod tarayici;
mod surum;
mod tipler;

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_log::Builder::default().build())
        .invoke_handler(tauri::generate_handler![
            komutlar::oyunlarim,
            komutlar::katalogu_yenile,
            komutlar::elle_oyun_ekle,
            komutlar::elle_oyun_sil,
            komutlar::link_ac,
            komutlar::program_surumu,
            komutlar::steam_son_guncelleme,
            surum::yeni_surum_var,
        ])
        .run(tauri::generate_context!())
        .expect("uygulama başlatılamadı");
}

#[cfg(test)]
mod testler {
    #[test]
    fn gomulu_katalog_okunuyor() {
        let m = crate::katalog::GOMULU;
        let k: crate::tipler::Katalog = serde_json::from_str(m).expect("gömülü katalog okunamadı");
        assert_eq!(k.sema_surumu, 1);
    }
}
