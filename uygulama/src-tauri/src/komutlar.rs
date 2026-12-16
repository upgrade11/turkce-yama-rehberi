//! Tauri komutları: ince katman. Tarama + katalog + eşleştirme burada birleşir.
use crate::hata::UygulamaHatasi;
use crate::kurulum::akis::{kaldir_akisi, kur_akisi, IslemKilidi};
use std::sync::Arc;
use crate::tipler::*;
use std::path::{Path, PathBuf};

fn veri_klasoru(app: &tauri::AppHandle) -> Result<PathBuf, UygulamaHatasi> {
    use tauri::Manager;
    app.path()
        .app_data_dir()
        .map_err(|_| UygulamaHatasi::yeni("veri_klasoru_yok", "Uygulama veri klasörü bulunamadı."))
}

fn katalog_yukle(veri: &Path, guncelle: bool) -> KatalogDurumu {
    #[cfg_attr(not(debug_assertions), allow(unused_mut))]
    let mut kd = crate::katalog::yukle(
        &crate::katalog::katalog_adresi(),
        veri,
        crate::katalog::GOMULU,
        &crate::katalog::indirme::UreqIndirici,
        guncelle,
    );
    #[cfg(debug_assertions)]
    crate::deneme::uygula(&mut kd.katalog);
    kd
}

/// Tarama, katalog ve eşleştirme sonucunu tek seferde üretir.
pub fn oyunlarim_hesapla(veri: &Path, guncelle: bool) -> OyunlarimSonucu {
    let (tarama, _uyarilar) = crate::tarayici::tara_hepsi(veri);
    let kd = katalog_yukle(veri, guncelle);
    let katalog = kd.katalog.clone();
    let mut sonuc = birlestir(tarama, kd);
    sonuc.kartsiz_kurulumlar = crate::kurulum::kontrol::durumlari_uygula(&mut sonuc.eslesmeler, &katalog, veri);
    sonuc
}

pub fn birlestir(tarama: TaramaSonucu, kd: KatalogDurumu) -> OyunlarimSonucu {
    OyunlarimSonucu {
        eslesmeler: crate::eslestirme::eslestir(&tarama.oyunlar, &kd.katalog),
        magazalar: tarama.magazalar,
        katalog_kaynagi: kd.kaynak,
        katalog_tarihi: kd.katalog.katalog_tarihi,
        uyarilar: kd.uyari.into_iter().collect(),
        kartsiz_kurulumlar: vec![],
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

/// Saf fonksiyon: katalogdan öneri formu için özet üretir (Tauri'siz de test edilebilir).
pub fn ozet_hesapla(k: &Katalog) -> KatalogOzet {
    KatalogOzet {
        oyunlar: k
            .oyunlar
            .iter()
            .map(|o| KisaOyun {
                id: o.id.clone(),
                ad: o.ad.clone(),
                steam_appid: o.steam_appid,
                resmi_turkce: o.resmi_turkce,
            })
            .collect(),
        yamalar: k
            .yamalar
            .iter()
            .map(|y| KisaYama {
                id: y.id.clone(),
                oyun_id: y.oyun_id.clone(),
                ekip_id: y.ekip_id.clone(),
                ucret: y.ucret.clone(),
                yontem: y.yontem.clone(),
                link: y.link.clone(),
                fiyat_notu: y.fiyat_notu.clone(),
                yama_surumu: y.yama_surumu.clone(),
                dublaj_var: y.dublaj_var,
            })
            .collect(),
        ekipler: k
            .ekipler
            .iter()
            .map(|e| KisaEkip { id: e.id.clone(), ad: e.ad.clone() })
            .collect(),
        beklenenler: k.beklenenler.clone(),
    }
}

/// Öneri formunun açılışta çağırdığı komut: ağa gitmez, yerel kataloğu kullanır.
#[tauri::command]
pub fn katalog_ozet(app: tauri::AppHandle) -> Result<KatalogOzet, UygulamaHatasi> {
    let veri = veri_klasoru(&app)?;
    Ok(ozet_hesapla(&katalog_yukle(&veri, false).katalog))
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

/// Oyunu başlat: Steam appid varsa steam://run ile Steam üzerinden, değilse klasörü aç.
#[tauri::command]
pub fn oyunu_baslat(app: tauri::AppHandle, steam_appid: Option<u32>, klasor: String) -> Result<(), UygulamaHatasi> {
    use tauri_plugin_opener::OpenerExt;
    if let Some(id) = steam_appid {
        if app.opener().open_url(format!("steam://run/{id}"), None::<&str>).is_ok() {
            return Ok(());
        }
    }
    // Steam açılamadı ya da oyun Steam dışı: klasörü aç.
    let yol = std::path::PathBuf::from(&klasor);
    if !yol.exists() {
        return Err(UygulamaHatasi::yeni("klasor_yok", "Oyun klasörü bulunamadı."));
    }
    app.opener()
        .open_path(klasor, None::<&str>)
        .map_err(|_| UygulamaHatasi::yeni("baslatilamadi", "Oyun başlatılamadı."))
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

// ---- kurma / kaldırma ----
// Arayüzden yalnızca kimlikler gelir; adres, yol ve sha256 Rust'taki katalog, tarama ve kayıtlardan okunur.

/// Disk/ağ işini kilit altında ayrı iş parçacığında yürütür.
async fn kilitli<T: Send + 'static>(
    kilit: Arc<IslemKilidi>,
    veri: PathBuf,
    is: impl FnOnce(&std::sync::atomic::AtomicBool) -> Result<T, UygulamaHatasi> + Send + 'static,
) -> Result<T, UygulamaHatasi> {
    tauri::async_runtime::spawn_blocking(move || {
        let islem = kilit.al()?;
        let _surec = crate::kurulum::akis::surec_kilidi_al(&veri)?;
        is(&islem.iptal)
    })
    .await
    .map_err(|_| UygulamaHatasi::yeni("beklenmeyen", "İşlem beklenmedik şekilde durdu."))?
}

#[tauri::command]
pub async fn yama_kur(
    app: tauri::AppHandle,
    kilit: tauri::State<'_, Arc<IslemKilidi>>,
    yama_id: String,
    oyun_kimlik: String,
) -> Result<(), UygulamaHatasi> {
    use tauri::Emitter;
    let veri = veri_klasoru(&app)?;
    kilitli(kilit.inner().clone(), veri.clone(), move |iptal| {
        let (tarama, _) = crate::tarayici::tara_hepsi(&veri);
        let eslesmeler = crate::eslestirme::eslestir(&tarama.oyunlar, &katalog_yukle(&veri, false).katalog);
        let (oyun, kart) = eslesmeler
            .iter()
            .filter(|e| e.oyun.kimlik == oyun_kimlik)
            .find_map(|e| e.kartlar.iter().find(|k| k.yama.id == yama_id).map(|k| (&e.oyun, k)))
            .ok_or_else(|| UygulamaHatasi::yeni("kurulamaz", "Bu yama ya da oyun artık listede yok. Yeniden tarayın."))?;
        #[cfg(not(debug_assertions))]
        let getirici = crate::kurulum::indir::UreqGetirici;
        #[cfg(debug_assertions)]
        let getirici = crate::deneme::getirici();
        kur_akisi(&veri, oyun, &kart.yama, &getirici, iptal, &mut |i| {
            let _ = app.emit("kurulum_ilerleme", i);
        })
    })
    .await
}

/// Kaldırır, yarım kurulumu geri alır ya da (oyun güncellenmişse) kaydı güvenle temizler. Katalog gerekmez.
#[tauri::command]
pub async fn yama_kaldir(
    app: tauri::AppHandle,
    kilit: tauri::State<'_, Arc<IslemKilidi>>,
    yama_id: String,
    oyun_kimlik: String,
) -> Result<KaldirmaSonucu, UygulamaHatasi> {
    let veri = veri_klasoru(&app)?;
    kilitli(kilit.inner().clone(), veri.clone(), move |_| {
        // Oyun taşındıysa bugünkü klasörü (yalnızca kayıttaki klasör yoksa kullanılır).
        let (tarama, _) = crate::tarayici::tara_hepsi(&veri);
        let guncel = tarama.oyunlar.iter().find(|o| o.kimlik == oyun_kimlik).map(|o| PathBuf::from(&o.klasor));
        kaldir_akisi(&veri, &oyun_kimlik, &yama_id, guncel.as_deref())
            .map(|r| KaldirmaSonucu { dokunulmayan: r.dokunulmayan })
    })
    .await
}

#[tauri::command]
pub fn kurulum_iptal(kilit: tauri::State<'_, Arc<IslemKilidi>>) {
    kilit.iptal_et();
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
