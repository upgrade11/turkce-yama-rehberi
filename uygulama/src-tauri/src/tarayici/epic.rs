//! Epic: ProgramData\Epic\EpicGamesLauncher\Data\Manifests\*.item (JSON). `epic_id` = AppName.
use super::MagazaSonucu;
use crate::tipler::*;
use std::path::{Path, PathBuf};

pub fn varsayilan_konum() -> Option<PathBuf> {
    let pd = std::env::var_os("ProgramData").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(r"C:\ProgramData"));
    let p = pd.join("Epic").join("EpicGamesLauncher").join("Data").join("Manifests");
    p.is_dir().then_some(p)
}

/// `kok`: Manifests klasörü.
pub fn tara(kok: &Path) -> MagazaSonucu {
    if !kok.is_dir() {
        return MagazaSonucu::yuklu_degil(Magaza::Epic);
    }
    let girdiler = match std::fs::read_dir(kok) {
        Ok(g) => g,
        Err(e) => return MagazaSonucu::okunamadi(Magaza::Epic, format!("Epic manifest klasörü okunamadı: {e}")),
    };
    let mut oyunlar: Vec<YukluOyun> = vec![];
    let mut atlanan = 0;
    let mut uyarilar = vec![];
    for g in girdiler.flatten() {
        let ad = g.file_name().to_string_lossy().to_string();
        if !ad.to_ascii_lowercase().ends_with(".item") {
            continue;
        }
        match manifest_oku(&g.path()) {
            Ok(Some(o)) => {
                if !oyunlar.iter().any(|x| x.kimlik == o.kimlik) {
                    oyunlar.push(o);
                }
            }
            Ok(None) => {} // oyun degil (eklenti/yarim kurulum)
            Err(e) => {
                atlanan += 1;
                uyarilar.push(format!("Epic manifesti atlandı ({ad}): {e}"));
            }
        }
    }
    oyunlar.sort_by(|a, b| a.ad.to_lowercase().cmp(&b.ad.to_lowercase()));
    MagazaSonucu::bulundu(Magaza::Epic, oyunlar, atlanan, uyarilar)
}

fn metin(v: &serde_json::Value, k: &str) -> Option<String> {
    v.get(k)?.as_str().map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
}

/// `Ok(None)`: geçerli ama listelenmeyecek (kurulum klasörü yok, ek içerik).
fn manifest_oku(dosya: &Path) -> Result<Option<YukluOyun>, String> {
    let m = std::fs::read_to_string(dosya).map_err(|e| e.to_string())?;
    let m = m.trim_start_matches('\u{feff}');
    let v: serde_json::Value = serde_json::from_str(m).map_err(|e| e.to_string())?;
    let app_name = metin(&v, "AppName").ok_or("AppName yok")?;
    let ad = metin(&v, "DisplayName").ok_or("DisplayName yok")?;
    let klasor = match metin(&v, "InstallLocation") {
        Some(k) => k,
        None => return Ok(None),
    };
    // Ek icerik (DLC/baslatici) ana oyundan ayrilir.
    if v.get("MainGameAppName").and_then(|x| x.as_str()).map_or(false, |m| !m.is_empty() && m != app_name) {
        return Ok(None);
    }
    Ok(Some(YukluOyun {
        kimlik: format!("epic:{app_name}"),
        magaza: Magaza::Epic,
        ad,
        klasor,
        steam_appid: None,
        build_id: None,
        epic_id: Some(app_name),
        gog_id: None,
        exe_adlari: vec![],
    }))
}

#[cfg(test)]
mod testler {
    use super::super::test_yardim::*;
    use super::*;

    #[test]
    fn gecerli_bozuk_ve_eksik() {
        let k = gecici("epic");
        yaz(
            &k.join("A1.item"),
            r#"{"DisplayName":"Alan Wake 2","InstallLocation":"D:\\Epic\\AlanWake2","AppName":"Quail","CatalogNamespace":"n","CatalogItemId":"i","AppVersionString":"1.0","MainGameAppName":"Quail"}"#,
        );
        yaz(&k.join("B2.item"), "{ bozuk json");
        yaz(&k.join("C3.item"), r#"{"DisplayName":"Adsiz AppName"}"#);
        yaz(&k.join("D4.item"), r#"{"DisplayName":"DLC","InstallLocation":"D:\\x","AppName":"dlc1","MainGameAppName":"Quail"}"#);
        yaz(&k.join("not.txt"), "yok say");
        let s = tara(&k);
        assert!(matches!(s.durum.durum, MagazaDurumuKodu::Bulundu));
        assert_eq!(s.durum.atlanan_dosya, 2);
        assert_eq!(s.oyunlar.len(), 1);
        let o = &s.oyunlar[0];
        assert_eq!(o.kimlik, "epic:Quail");
        assert_eq!(o.epic_id.as_deref(), Some("Quail"));
        assert_eq!(o.ad, "Alan Wake 2");
        assert_eq!(s.uyarilar.len(), 2);
    }

    #[test]
    fn klasor_yoksa_yuklu_degil() {
        let s = tara(Path::new("Z:\\yok_epic"));
        assert!(matches!(s.durum.durum, MagazaDurumuKodu::YukluDegil));
        assert!(s.oyunlar.is_empty());
    }
}
