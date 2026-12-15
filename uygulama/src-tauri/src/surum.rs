//! "Yeni sürüm var" uyarısı. Yalnızca bilgi verir; indirme/kurma yapmaz.
//! Adresler ortam değişkeninden (veya derleme anında) gelir; yoksa sessizce atlanır.
use crate::katalog::indirme::{Indirici, UreqIndirici};
use serde::Serialize;

pub const SURUM_ADRESI_AYARI: &str = "TURKCE_YAMA_SURUM_URL";
pub const INDIRME_SAYFASI_AYARI: &str = "TURKCE_YAMA_INDIRME_URL";

/// Gerçek depo adresleri (15 Aralık 2026'da bağlandı). Geçersiz kılmak için ortam değişkeni.
/// `surum.txt` yalnızca sürüm numarasını içerir (ör. "0.4.0"); her yeni sürümde güncellenir.
pub const VARSAYILAN_SURUM_URL: &str =
    "https://raw.githubusercontent.com/upgrade11/turkce-yama-rehberi/main/surum.txt";
pub const VARSAYILAN_INDIRME_URL: &str =
    "https://github.com/upgrade11/turkce-yama-rehberi/releases/latest";

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct YeniSurum {
    pub surum: String,
    pub indirme_sayfasi: String,
}

/// "v1.2.3" / "1.2.3\n" → [1,2,3]; okunamazsa None.
fn ayristir(s: &str) -> Option<Vec<u64>> {
    let s = s.trim().trim_start_matches(['v', 'V']);
    if s.is_empty() {
        return None;
    }
    s.split('.').map(|p| p.parse::<u64>().ok()).collect()
}

fn daha_yeni(uzak: &[u64], mevcut: &[u64]) -> bool {
    let n = uzak.len().max(mevcut.len());
    for i in 0..n {
        let (u, m) = (uzak.get(i).copied().unwrap_or(0), mevcut.get(i).copied().unwrap_or(0));
        if u != m {
            return u > m;
        }
    }
    false
}

/// Her hata (adres yok, internet yok, bozuk yanıt) sessizce `None` verir.
pub fn kontrol(
    surum_adresi: Option<&str>,
    indirme_sayfasi: Option<&str>,
    mevcut: &str,
    indirici: &dyn Indirici,
) -> Option<YeniSurum> {
    let adres = surum_adresi?;
    let sayfa = indirme_sayfasi?;
    let metin = indirici.indir(adres).ok()?;
    let ilk = metin.lines().next()?.trim().to_string();
    let uzak = ayristir(&ilk)?;
    let yerel = ayristir(mevcut)?;
    daha_yeni(&uzak, &yerel).then(|| YeniSurum {
        surum: ilk.trim_start_matches(['v', 'V']).to_string(),
        indirme_sayfasi: sayfa.to_string(),
    })
}

fn adres_veya_varsayilan(ad: &str, varsayilan: &str) -> String {
    std::env::var(ad)
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| varsayilan.to_string())
}

#[tauri::command]
pub fn yeni_surum_var() -> Option<YeniSurum> {
    let adres = adres_veya_varsayilan(SURUM_ADRESI_AYARI, VARSAYILAN_SURUM_URL);
    let sayfa = adres_veya_varsayilan(INDIRME_SAYFASI_AYARI, VARSAYILAN_INDIRME_URL);
    kontrol(Some(&adres), Some(&sayfa), env!("CARGO_PKG_VERSION"), &UreqIndirici)
}

#[cfg(test)]
mod testler {
    use super::*;

    struct Sahte(Result<String, String>);
    impl Indirici for Sahte {
        fn indir(&self, _: &str) -> Result<String, String> {
            self.0.clone()
        }
    }
    fn k(yanit: Result<&str, &str>, adres: Option<&str>) -> Option<YeniSurum> {
        let s = Sahte(yanit.map(String::from).map_err(String::from));
        kontrol(adres, Some("https://ornek.test/indir"), "0.1.0", &s)
    }
    const A: Option<&str> = Some("https://ornek.test/surum.txt");

    #[test]
    fn yeni_surum_bulunur() {
        let y = k(Ok("v0.2.0\n"), A).unwrap();
        assert_eq!(y.surum, "0.2.0");
        assert_eq!(y.indirme_sayfasi, "https://ornek.test/indir");
    }
    #[test]
    fn ayni_veya_eski_surumde_sessiz() {
        assert!(k(Ok("0.1.0"), A).is_none());
        assert!(k(Ok("0.0.9"), A).is_none());
    }
    #[test]
    fn surum_karsilastirmasi_sayisal() {
        assert!(k(Ok("0.10.0"), A).is_some());
        assert!(k(Ok("0.1.0.1"), A).is_some());
    }
    #[test]
    fn adres_yoksa_atlanir() {
        assert!(k(Ok("9.9.9"), None).is_none());
    }
    #[test]
    fn hata_ve_bozuk_yanit_sessiz() {
        assert!(k(Err("internet yok"), A).is_none());
        assert!(k(Ok("<html>404</html>"), A).is_none());
        assert!(k(Ok(""), A).is_none());
    }
}
