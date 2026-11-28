//! Tauri komutları: ince katman. Tarama + katalog + eşleştirme burada birleşir.
use crate::hata::UygulamaHatasi;
use crate::tipler::*;
use std::path::{Path, PathBuf};

fn veri_klasoru(app: &tauri::AppHandle) -> Result<PathBuf, UygulamaHatasi> {
    use tauri::Manager;
    app.path()
        .app_data_dir()
        .map_err(|_| UygulamaHatasi::yeni("veri_klasoru_yok", "Uygulama veri klasörü bulunamadı."))
}

fn katalog_yukle(veri: &Path, guncelle: bool) -> KatalogDurumu {
    crate::katalog::yukle(
        &crate::katalog::katalog_adresi(),
        veri,
        crate::katalog::GOMULU,
        &crate::katalog::indirme::UreqIndirici,
        guncelle,
    )
}

/// Tarama, katalog ve eşleştirme sonucunu tek seferde üretir.
pub fn oyunlarim_hesapla(veri: &Path, guncelle: bool) -> OyunlarimSonucu {
    let (tarama, _uyarilar) = crate::tarayici::tara_hepsi(veri);
    let kd = katalog_yukle(veri, guncelle);
    let mut sonuc = birlestir(tarama, kd);
    crate::kurulum::kontrol::durumlari_uygula(&mut sonuc.eslesmeler, veri);
    sonuc
}

pub fn birlestir(tarama: TaramaSonucu, kd: KatalogDurumu) -> OyunlarimSonucu {
    OyunlarimSonucu {
        eslesmeler: crate::eslestirme::eslestir(&tarama.oyunlar, &kd.katalog),
        magazalar: tarama.magazalar,
        katalog_kaynagi: kd.kaynak,
        katalog_tarihi: kd.katalog.katalog_tarihi,
        uyarilar: kd.uyari.into_iter().collect(),
    }
}

#[tauri::command]
pub async fn oyunlarim(app: tauri::AppHandle, guncelle: bool) -> Result<OyunlarimSonucu, UygulamaHatasi> {
    let veri = veri_klasoru(&app)?;
    // Disk/ağ işi: arayüz donmasın diye ayrı iş parçacığında.
    tauri::async_runtime::spawn_blocking(move || oyunlarim_hesapla(&veri, guncelle))
        .await
        .map_err(|_| UygulamaHatasi::yeni("beklenmeyen", "Oyun listesi hazırlanamadı."))
}

#[tauri::command]
pub async fn katalogu_yenile(app: tauri::AppHandle) -> Result<KatalogDurumu, UygulamaHatasi> {
    let veri = veri_klasoru(&app)?;
    tauri::async_runtime::spawn_blocking(move || katalog_yukle(&veri, true))
        .await
        .map_err(|_| UygulamaHatasi::yeni("beklenmeyen", "Katalog yenilenemedi."))
}

#[tauri::command]
pub fn elle_oyun_ekle(app: tauri::AppHandle, klasor: String) -> Result<YukluOyun, UygulamaHatasi> {
    crate::tarayici::elle::ekle(&veri_klasoru(&app)?, &klasor)
}

#[tauri::command]
pub fn elle_oyun_sil(app: tauri::AppHandle, kimlik: String) -> Result<(), UygulamaHatasi> {
    crate::tarayici::elle::sil(&veri_klasoru(&app)?, &kimlik)
}

/// Yalnızca http/https; boşluk/kontrol karakteri içeren adres reddedilir.
fn link_gecerli(url: &str) -> bool {
    let k = url.to_ascii_lowercase();
    let Some(govde) = k.strip_prefix("https://").or_else(|| k.strip_prefix("http://")) else {
        return false;
    };
    !govde.is_empty() && !url.chars().any(|c| c.is_whitespace() || c.is_control())
}

#[tauri::command]
pub fn link_ac(app: tauri::AppHandle, url: String) -> Result<(), UygulamaHatasi> {
    use tauri_plugin_opener::OpenerExt;
    let hata = || UygulamaHatasi::yeni("link_acilamadi", "Bu bağlantı açılamadı.");
    if !link_gecerli(&url) {
        return Err(hata());
    }
    app.opener().open_url(url, None::<&str>).map_err(|_| hata())
}

/// Steam oyununun yerel son güncelleme zamanı (Unix saniyesi); bilinmiyorsa null.
#[tauri::command]
pub fn steam_son_guncelleme(klasor: String, steam_appid: u32) -> Option<u64> {
    crate::tarayici::steam_tarih::son_guncelleme_klasorden(std::path::Path::new(&klasor), steam_appid)
}

#[tauri::command]
pub fn program_surumu() -> Result<ProgramSurumu, UygulamaHatasi> {
    Ok(ProgramSurumu { mevcut: env!("CARGO_PKG_VERSION").into(), en_yeni: None })
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn birlestir_tek_sonuc_verir() {
        let kd = katalog_yukle(&std::env::temp_dir().join("tyr_komut_yok"), false);
        let tarama = TaramaSonucu { oyunlar: vec![], magazalar: vec![] };
        let s = birlestir(tarama, kd);
        assert!(s.eslesmeler.is_empty());
        assert!(!s.katalog_tarihi.is_empty());
    }

    #[test]
    fn link_denetimi() {
        assert!(link_gecerli("https://example.com/a"));
        assert!(link_gecerli("http://example.com"));
        assert!(!link_gecerli("file:///C:/x.exe"));
        assert!(!link_gecerli("javascript:alert(1)"));
        assert!(!link_gecerli("https://"));
        assert!(!link_gecerli("https://a.com/ b"));
    }
}
