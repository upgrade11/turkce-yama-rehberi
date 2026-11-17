//! Katalog doğrulama: çökmemek için gereken kadar (tam şema denetimi GitHub tarafında).
use crate::tipler::Katalog;
use std::collections::HashSet;

/// Programın tanıdığı şema sürümü.
pub const TANINAN_SEMA: u32 = 2;

#[derive(Debug, PartialEq, Eq)]
pub enum DogrulamaHatasi {
    /// JSON okunamadı, zorunlu alan eksik veya bağlantılar tutarsız.
    Bozuk(String),
    /// Şema sürümü programdan yeni ve okunamadı.
    SurumYeni,
}

pub struct Dogrulanmis {
    pub katalog: Katalog,
    /// Şema sürümü programdan yeni ama yine de okunabildi.
    pub surum_yeni: bool,
}

pub fn dogrula(metin: &str) -> Result<Dogrulanmis, DogrulamaHatasi> {
    let ham: serde_json::Value =
        serde_json::from_str(metin).map_err(|e| DogrulamaHatasi::Bozuk(e.to_string()))?;
    let surum = ham
        .get("sema_surumu")
        .and_then(|v| v.as_u64())
        .ok_or_else(|| DogrulamaHatasi::Bozuk("sema_surumu yok".into()))?;
    let yeni = surum > TANINAN_SEMA as u64;
    if surum == 0 {
        return Err(DogrulamaHatasi::Bozuk("sema_surumu 0".into()));
    }
    let katalog: Katalog = match serde_json::from_value(ham) {
        Ok(k) => k,
        Err(_) if yeni => return Err(DogrulamaHatasi::SurumYeni),
        Err(e) => return Err(DogrulamaHatasi::Bozuk(e.to_string())),
    };
    if katalog.katalog_tarihi.trim().is_empty() {
        return Err(DogrulamaHatasi::Bozuk("katalog_tarihi boş".into()));
    }
    let oyunlar: HashSet<&str> = katalog.oyunlar.iter().map(|o| o.id.as_str()).collect();
    let ekipler: HashSet<&str> = katalog.ekipler.iter().map(|e| e.id.as_str()).collect();
    if oyunlar.len() != katalog.oyunlar.len() || ekipler.len() != katalog.ekipler.len() {
        return Err(DogrulamaHatasi::Bozuk("yinelenen id".into()));
    }
    if katalog.oyunlar.iter().any(|o| o.id.is_empty() || o.ad.trim().is_empty())
        || katalog.ekipler.iter().any(|e| e.id.is_empty() || e.ad.trim().is_empty())
    {
        return Err(DogrulamaHatasi::Bozuk("boş id veya ad".into()));
    }
    for y in &katalog.yamalar {
        if y.link.trim().is_empty() {
            return Err(DogrulamaHatasi::Bozuk(format!("{}: link boş", y.id)));
        }
        if !oyunlar.contains(y.oyun_id.as_str()) {
            return Err(DogrulamaHatasi::Bozuk(format!("{}: oyun_id yok", y.id)));
        }
        if !ekipler.contains(y.ekip_id.as_str()) {
            return Err(DogrulamaHatasi::Bozuk(format!("{}: ekip_id yok", y.id)));
        }
    }
    Ok(Dogrulanmis { katalog, surum_yeni: yeni })
}

#[cfg(test)]
mod testler {
    use super::*;

    pub const GECERLI: &str = r#"{
      "sema_surumu": 1, "katalog_tarihi": "2026-11-16",
      "oyunlar": [{"id":"oyun-a","ad":"Oyun A","steam_appid":1,"resmi_turkce":false}],
      "ekipler": [{"id":"ekip-a","ad":"Ekip A","site":"https://a.example","izin_durumu":"izin_verdi"}],
      "yamalar": [{"id":"oyun-a--ekip-a","oyun_id":"oyun-a","ekip_id":"ekip-a","ucret":"ucretsiz",
        "yontem":"elle","link":"https://a.example/y","guncelleme_tarihi":"2026-11-01","son_kontrol_tarihi":"2026-11-16"}]
    }"#;

    #[test]
    fn gecerli_kabul() {
        let d = dogrula(GECERLI).unwrap();
        assert!(!d.surum_yeni);
        assert_eq!(d.katalog.yamalar.len(), 1);
    }

    #[test]
    fn bozuk_json_red() {
        assert!(matches!(dogrula("{ yarim"), Err(DogrulamaHatasi::Bozuk(_))));
        assert!(matches!(dogrula(""), Err(DogrulamaHatasi::Bozuk(_))));
    }

    #[test]
    fn olmayan_oyun_red() {
        let m = GECERLI.replace(r#""oyun_id":"oyun-a""#, r#""oyun_id":"yok""#);
        assert!(matches!(dogrula(&m), Err(DogrulamaHatasi::Bozuk(_))));
    }

    #[test]
    fn yeni_surum() {
        let m = GECERLI.replace(r#""sema_surumu": 1"#, r#""sema_surumu": 3"#);
        assert!(dogrula(&m).unwrap().surum_yeni);
        // okunamayan yeni sürüm
        assert_eq!(dogrula(r#"{"sema_surumu":3,"baska":1}"#).err(), Some(DogrulamaHatasi::SurumYeni));
    }

    const KURULUM: &str = r#","kurulum":{"tur":"zip","izin_tarihi":"2026-11-16",
      "dosya":{"url":"https://dosya.turkceyama.invalid/a/y-1.zip","sha256":"0000000000000000000000000000000000000000000000000000000000000000","boyut":10},
      "hedef":{"kok":"oyun_klasoru","kontrol_dosyasi":"a.exe"},"bilinmeyen_yeni_alan":1}"#;

    #[test]
    fn sema2_kurulum_taninir() {
        let m = GECERLI.replace(r#""sema_surumu": 1"#, r#""sema_surumu": 2"#)
            .replace(r#""son_kontrol_tarihi":"2026-11-16""#, &format!(r#""son_kontrol_tarihi":"2026-11-16"{}"#, KURULUM));
        let d = dogrula(&m).unwrap();
        assert!(!d.surum_yeni);
        let k = d.katalog.yamalar[0].kurulum.as_ref().unwrap();
        assert_eq!(k.tur, crate::tipler::KurulumTuru::Zip);
        assert_eq!(k.dosya.as_ref().unwrap().boyut, 10);
    }

    /// Eski program (şema 1 tanıyan) v2 dosyayı okuyabilmeli: kurulum alanını yok sayan eski yapı.
    #[test]
    fn eski_program_v2_okur() {
        #[derive(serde::Deserialize)]
        #[allow(dead_code)]
        struct EskiYama { id: String, link: String }
        #[derive(serde::Deserialize)]
        #[allow(dead_code)]
        struct EskiKatalog { sema_surumu: u32, yamalar: Vec<EskiYama> }
        let m = GECERLI.replace(r#""sema_surumu": 1"#, r#""sema_surumu": 2"#)
            .replace(r#""son_kontrol_tarihi":"2026-11-16""#, &format!(r#""son_kontrol_tarihi":"2026-11-16"{}"#, KURULUM));
        let k: EskiKatalog = serde_json::from_str(&m).unwrap();
        assert_eq!(k.sema_surumu, 2);
        assert_eq!(k.yamalar.len(), 1);
    }

    #[test]
    fn ornek_katalog_v2_okunur() {
        let m = include_str!("../../../../katalog/katalog.ornek.json");
        let d = dogrula(m).unwrap();
        assert!(d.katalog.yamalar.iter().any(|y| y.kurulum.is_some()));
    }
}
