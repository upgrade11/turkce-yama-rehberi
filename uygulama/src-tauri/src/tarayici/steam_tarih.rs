//! Steam oyununun yerel son güncelleme zamanı: appmanifest_<appid>.acf içindeki `LastUpdated` (Unix saniyesi).
//! Yalnızca okur, ağ gerekmez.
use super::vdf;
use std::path::Path;

/// `steamapps`: kütüphanenin steamapps klasörü. Alan yok/geçersiz/0 ise `None`.
pub fn son_guncelleme(steamapps: &Path, appid: u32) -> Option<u64> {
    let m = std::fs::read_to_string(steamapps.join(format!("appmanifest_{appid}.acf"))).ok()?;
    let v = vdf::oku(&m).ok()?;
    v.al("AppState")?.metin("LastUpdated")?.trim().parse::<u64>().ok().filter(|&t| t > 0)
}

/// Oyun klasöründen (`<steamapps>/common/<installdir>`) steamapps klasörünü bulur.
pub fn son_guncelleme_klasorden(oyun_klasoru: &Path, appid: u32) -> Option<u64> {
    son_guncelleme(oyun_klasoru.parent()?.parent()?, appid)
}

#[cfg(test)]
mod testler {
    use super::*;

    fn acf(alan: &str) -> String {
        format!("\"AppState\"\n{{\n\"appid\" \"7\"\n\"name\" \"X\"\n{alan}\n}}\n")
    }
    fn kur(icerik: Option<String>) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("steam_tarih_{}", std::process::id())).join(format!("{:?}", std::thread::current().id()).replace(['(', ')'], ""));
        let sa = d.join("steamapps");
        std::fs::create_dir_all(sa.join("common").join("X")).unwrap();
        let f = sa.join("appmanifest_7.acf");
        let _ = std::fs::remove_file(&f);
        if let Some(i) = icerik {
            std::fs::write(f, i).unwrap();
        }
        sa
    }

    #[test]
    fn okur() {
        let sa = kur(Some(acf("\"LastUpdated\" \"1700000000\"")));
        assert_eq!(son_guncelleme(&sa, 7), Some(1700000000));
        assert_eq!(son_guncelleme_klasorden(&sa.join("common").join("X"), 7), Some(1700000000));
    }
    #[test]
    fn eksik_bozuk_sifir() {
        assert_eq!(son_guncelleme(&kur(None), 7), None);
        assert_eq!(son_guncelleme(&kur(Some(acf(""))), 7), None);
        assert_eq!(son_guncelleme(&kur(Some(acf("\"LastUpdated\" \"abc\""))), 7), None);
        assert_eq!(son_guncelleme(&kur(Some(acf("\"LastUpdated\" \"0\""))), 7), None);
        assert_eq!(son_guncelleme(&kur(Some("\"AppState\" { bozuk".into())), 7), None);
    }
}
