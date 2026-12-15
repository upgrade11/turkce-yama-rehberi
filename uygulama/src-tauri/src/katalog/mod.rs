//! Adım 10: katalog indirir, doğrular, saklar. Sıra: internet → saklanan kopya → gömülü kopya.
pub mod dogrulama;
pub mod indirme;
pub mod saklama;

use crate::tipler::{KatalogDurumu, KatalogKaynagi, UyariKodu};
use dogrulama::{dogrula, DogrulamaHatasi};
use indirme::Indirici;
use std::path::Path;

/// Programla gelen kopya.
pub const GOMULU: &str = include_str!(concat!(env!("OUT_DIR"), "/katalog_gomulu.json"));

/// Gerçek depo adresi (15 Aralık 2026'da bağlandı). Geçersiz kılmak için ortam değişkeni.
pub const VARSAYILAN_ADRES: &str =
    "https://raw.githubusercontent.com/upgrade11/turkce-yama-rehberi/main/katalog/katalog.json";
pub const ADRES_AYARI: &str = "TURKCE_YAMA_KATALOG_URL";

pub fn katalog_adresi() -> String {
    std::env::var(ADRES_AYARI)
        .ok()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| VARSAYILAN_ADRES.to_string())
}

/// Adres hâlâ yer tutucuysa (depo açılmadıysa) ya da https değilse çevrimiçi liste ayarlanmamış sayılır.
pub fn adres_ayarli(adres: &str) -> bool {
    let a = adres.trim();
    a.starts_with("https://") && !a.contains("DEPO-ADI")
}

fn yeni_uyari(surum_yeni: bool, onceki: Option<UyariKodu>) -> Option<UyariKodu> {
    if surum_yeni { Some(UyariKodu::KatalogSurumuYeni) } else { onceki }
}

/// `guncelle=false` ise internete gitmez.
pub fn yukle(
    adres: &str,
    veri_klasoru: &Path,
    gomulu: &str,
    indirici: &dyn Indirici,
    guncelle: bool,
) -> KatalogDurumu {
    let mut uyari: Option<UyariKodu> = None;

    if !adres_ayarli(adres) {
        // Var olmayan adrese gidip "internet yok" demek yanıltıcı olur.
        uyari = Some(UyariKodu::KatalogAdresiYok);
    } else if guncelle {
        match indirici.indir(adres) {
            Err(e) => {
                log::warn!("katalog indirilemedi: {e}");
                uyari = Some(UyariKodu::InternetYok);
            }
            Ok(metin) => match dogrula(&metin) {
                Ok(d) => {
                    if let Err(e) = saklama::yaz(veri_klasoru, &metin) {
                        log::warn!("katalog saklanamadı: {e}");
                    }
                    return KatalogDurumu {
                        katalog: d.katalog,
                        kaynak: KatalogKaynagi::Internet,
                        indirme_tarihi: saklama::indirme_tarihi(veri_klasoru),
                        uyari: yeni_uyari(d.surum_yeni, None),
                    };
                }
                Err(h) => {
                    log::warn!("indirilen katalog geçersiz: {h:?}");
                    uyari = Some(match h {
                        DogrulamaHatasi::SurumYeni => UyariKodu::KatalogSurumuYeni,
                        DogrulamaHatasi::Bozuk(_) => UyariKodu::IndirilenKatalogBozuk,
                    });
                }
            },
        }
    }

    if let Some(metin) = saklama::oku(veri_klasoru) {
        match dogrula(&metin) {
            Ok(d) => {
                return KatalogDurumu {
                    katalog: d.katalog,
                    kaynak: KatalogKaynagi::Saklanan,
                    indirme_tarihi: saklama::indirme_tarihi(veri_klasoru),
                    uyari: yeni_uyari(d.surum_yeni, uyari),
                };
            }
            Err(_) => {
                saklama::sil(veri_klasoru);
                uyari = Some(UyariKodu::SaklananKatalogBozuk);
            }
        }
    }

    let d = dogrula(gomulu).expect("gömülü katalog geçersiz");
    KatalogDurumu {
        katalog: d.katalog,
        kaynak: KatalogKaynagi::Gomulu,
        indirme_tarihi: None,
        uyari,
    }
}

#[cfg(test)]
mod testler {
    use super::*;
    use crate::tipler::UyariKodu as U;
    use std::cell::Cell;
    use std::path::PathBuf;

    struct Sahte(Result<String, String>, Cell<u32>);
    impl Sahte {
        fn yeni(r: Result<&str, &str>) -> Self {
            Sahte(r.map(String::from).map_err(String::from), Cell::new(0))
        }
    }
    impl Indirici for Sahte {
        fn indir(&self, _: &str) -> Result<String, String> {
            self.1.set(self.1.get() + 1);
            self.0.clone()
        }
    }

    fn gecici(ad: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!("tyr_katalog_{}_{ad}", std::process::id()));
        let _ = std::fs::remove_dir_all(&p);
        p
    }

    const ADRES: &str = "https://ornek.test/katalog.json";
    /// Eski yer tutucu adres; `adres_ayarli` bunu reddetmeli.
    const YER_TUTUCU: &str = "https://raw.githubusercontent.com/DEPO-ADI/turkce-yama/main/katalog.json";
    const A: &str = r#"{"sema_surumu":1,"katalog_tarihi":"2026-11-16","oyunlar":[],"ekipler":[],"yamalar":[]}"#;
    const B: &str = r#"{"sema_surumu":1,"katalog_tarihi":"2026-11-20","oyunlar":[],"ekipler":[],"yamalar":[]}"#;

    #[test]
    fn gomulu_katalog_gecerli() {
        assert!(dogrula(GOMULU).is_ok());
    }

    #[test]
    fn ilk_acilis_internet_yok_gomulu() {
        let d = gecici("ilk");
        let k = yukle(ADRES, &d, A, &Sahte::yeni(Err("bağlantı yok")), true);
        assert!(matches!(k.kaynak, KatalogKaynagi::Gomulu));
        assert!(matches!(k.uyari, Some(U::InternetYok)));
        assert!(saklama::oku(&d).is_none());
    }

    #[test]
    fn internet_var_saklar() {
        let d = gecici("var");
        let k = yukle(ADRES, &d, A, &Sahte::yeni(Ok(B)), true);
        assert!(matches!(k.kaynak, KatalogKaynagi::Internet));
        assert_eq!(k.katalog.katalog_tarihi, "2026-11-20");
        assert!(k.uyari.is_none());
        assert_eq!(saklama::oku(&d).as_deref(), Some(B));
        assert!(!d.join("katalog.json.tmp").exists());
    }

    #[test]
    fn internet_yok_saklanan_kullanilir() {
        let d = gecici("saklanan");
        saklama::yaz(&d, B).unwrap();
        let k = yukle(ADRES, &d, A, &Sahte::yeni(Err("yok")), true);
        assert!(matches!(k.kaynak, KatalogKaynagi::Saklanan));
        assert_eq!(k.katalog.katalog_tarihi, "2026-11-20");
        assert!(matches!(k.uyari, Some(U::InternetYok)));
    }

    #[test]
    fn bozuk_indirme_eskiyi_korur() {
        let d = gecici("bozuk");
        saklama::yaz(&d, B).unwrap();
        let k = yukle(ADRES, &d, A, &Sahte::yeni(Ok("{ bozuk")), true);
        assert!(matches!(k.kaynak, KatalogKaynagi::Saklanan));
        assert!(matches!(k.uyari, Some(U::IndirilenKatalogBozuk)));
        assert_eq!(saklama::oku(&d).as_deref(), Some(B));
    }

    #[test]
    fn saklanan_bozuksa_gomulu_ve_silinir() {
        let d = gecici("sakbozuk");
        saklama::yaz(&d, "çöp").unwrap();
        let k = yukle(ADRES, &d, A, &Sahte::yeni(Err("yok")), false);
        assert!(matches!(k.kaynak, KatalogKaynagi::Gomulu));
        assert!(matches!(k.uyari, Some(U::SaklananKatalogBozuk)));
        assert!(saklama::oku(&d).is_none());
        // sonraki geçerli indirme yeniden yazar
        yukle(ADRES, &d, A, &Sahte::yeni(Ok(B)), true);
        assert_eq!(saklama::oku(&d).as_deref(), Some(B));
    }

    #[test]
    fn guncelle_false_internete_gitmez() {
        let d = gecici("offline");
        let s = Sahte::yeni(Ok(B));
        let k = yukle(ADRES, &d, A, &s, false);
        assert_eq!(s.1.get(), 0);
        assert!(matches!(k.kaynak, KatalogKaynagi::Gomulu));
        assert!(k.uyari.is_none());
    }

    #[test]
    fn adres_ayarlanmadiysa_internete_gitmez_dogru_uyari() {
        assert!(!adres_ayarli(YER_TUTUCU));
        assert!(adres_ayarli(VARSAYILAN_ADRES)); // gerçek adres artık ayarlı sayılır
        assert!(!adres_ayarli("http://ornek.test/k.json"));
        assert!(adres_ayarli(ADRES));
        let d = gecici("adresyok");
        let s = Sahte::yeni(Ok(B));
        let k = yukle(YER_TUTUCU, &d, A, &s, true);
        assert_eq!(s.1.get(), 0);
        assert!(matches!(k.kaynak, KatalogKaynagi::Gomulu));
        assert!(matches!(k.uyari, Some(U::KatalogAdresiYok)));
        // guncelle=false iken de aynı bilgi verilir
        let k = yukle(YER_TUTUCU, &d, A, &s, false);
        assert!(matches!(k.uyari, Some(U::KatalogAdresiYok)));
    }
}
