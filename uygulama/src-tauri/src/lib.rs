// Yerel zip deneme yolu: yayın derlemesinde yok.
#[cfg(debug_assertions)]
mod deneme;
mod eslestirme;
mod hata;
mod katalog;
mod komutlar;
mod kurulum;
mod tarayici;
mod surum;
mod tipler;

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_log::Builder::default().build())
        .manage(std::sync::Arc::new(kurulum::akis::IslemKilidi::default()))
        .setup(|app| {
            // Yalnızca açılışta (henüz hiçbir kurulum sürmezken): artıklar ve yarım kalanlar.
            use tauri::Manager;
            if let Ok(veri) = app.path().app_data_dir() {
                kurulum::kayit::acilis_temizligi(&veri);
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            komutlar::oyunlarim,
            komutlar::katalog_ozet,
            komutlar::katalogu_yenile,
            komutlar::elle_oyun_ekle,
            komutlar::elle_oyun_sil,
            komutlar::link_ac,
            komutlar::oyunu_baslat,
            komutlar::program_surumu,
            komutlar::steam_son_guncelleme,
            komutlar::yama_kur,
            komutlar::yama_kaldir,
            komutlar::kurulum_iptal,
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
        assert_eq!(k.sema_surumu, crate::katalog::dogrulama::TANINAN_SEMA as u32);
    }

    #[test]
    fn ozet_hesapla_sayilari_eslestiriyor() {
        let m = crate::katalog::GOMULU;
        let k: crate::tipler::Katalog = serde_json::from_str(m).expect("gömülü katalog okunamadı");
        let o = crate::komutlar::ozet_hesapla(&k);
        assert_eq!(o.oyunlar.len(), k.oyunlar.len());
        assert_eq!(o.yamalar.len(), k.yamalar.len());
        assert_eq!(o.ekipler.len(), k.ekipler.len());
    }
}
