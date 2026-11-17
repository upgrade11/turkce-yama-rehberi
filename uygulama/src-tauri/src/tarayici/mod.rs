//! Adim 9: yuklu oyunlari bulur. Yalnizca okuma; hicbir dosya degistirilmez, yonetici izni gerekmez.
//! Hata durumunda cokmez: bos liste + `uyarilar` doner (MIMARI.md bolum 5).
pub mod elle;
pub mod epic;
pub mod gog;
pub mod kayit_defteri;
pub mod steam;
pub mod steam_tarih;
pub mod vdf;

use crate::tipler::*;
use kayit_defteri::{GercekKayitDefteri, KayitDefteri};
use std::path::Path;

/// Tek magazanin tarama sonucu.
#[derive(Debug, Clone)]
pub struct MagazaSonucu {
    pub oyunlar: Vec<YukluOyun>,
    pub durum: MagazaDurumu,
    /// Kullaniciya/gunluge yazilabilecek Turkce uyarilar (dosya adlariyla).
    pub uyarilar: Vec<String>,
}

impl MagazaSonucu {
    pub fn yeni(magaza: Magaza, kod: MagazaDurumuKodu) -> Self {
        Self {
            oyunlar: vec![],
            durum: MagazaDurumu { magaza, durum: kod, oyun_sayisi: 0, atlanan_dosya: 0 },
            uyarilar: vec![],
        }
    }
    pub fn yuklu_degil(magaza: Magaza) -> Self {
        Self::yeni(magaza, MagazaDurumuKodu::YukluDegil)
    }
    pub fn okunamadi(magaza: Magaza, neden: String) -> Self {
        let mut s = Self::yeni(magaza, MagazaDurumuKodu::Okunamadi);
        s.uyarilar.push(neden);
        s
    }
    pub fn bulundu(magaza: Magaza, oyunlar: Vec<YukluOyun>, atlanan: u32, uyarilar: Vec<String>) -> Self {
        Self {
            durum: MagazaDurumu {
                magaza,
                durum: MagazaDurumuKodu::Bulundu,
                oyun_sayisi: oyunlar.len() as u32,
                atlanan_dosya: atlanan,
            },
            oyunlar,
            uyarilar,
        }
    }
}

/// Dort kaynagi da tarar. Hicbir kaynak digerini durduramaz; panik bile yakalanir.
/// `veri_klasoru`: elle_oyunlar.json'un durdugu uygulama veri klasoru.
pub fn tara_hepsi(veri_klasoru: &Path) -> (TaramaSonucu, Vec<String>) {
    tara_hepsi_ile(&GercekKayitDefteri, epic::varsayilan_konum(), veri_klasoru)
}

pub fn tara_hepsi_ile(
    kd: &dyn KayitDefteri,
    epic_klasoru: Option<std::path::PathBuf>,
    veri_klasoru: &Path,
) -> (TaramaSonucu, Vec<String>) {
    use std::panic::{catch_unwind, AssertUnwindSafe};
    let guvenli = |magaza: Magaza, f: &dyn Fn() -> MagazaSonucu| -> MagazaSonucu {
        catch_unwind(AssertUnwindSafe(f))
            .unwrap_or_else(|_| MagazaSonucu::okunamadi(magaza, format!("{magaza:?} taranırken beklenmeyen hata oluştu.")))
    };
    let sonuclar = [
        guvenli(Magaza::Steam, &|| match steam::konum_bul(kd) {
            Some(k) => steam::tara(&k),
            None => MagazaSonucu::yuklu_degil(Magaza::Steam),
        }),
        guvenli(Magaza::Epic, &|| match &epic_klasoru {
            Some(k) => epic::tara(k),
            None => MagazaSonucu::yuklu_degil(Magaza::Epic),
        }),
        guvenli(Magaza::Gog, &|| gog::tara(kd)),
        guvenli(Magaza::Elle, &|| elle::tara(veri_klasoru)),
    ];
    let mut oyunlar = vec![];
    let mut magazalar = vec![];
    let mut uyarilar = vec![];
    for s in sonuclar {
        oyunlar.extend(s.oyunlar);
        magazalar.push(s.durum);
        uyarilar.extend(s.uyarilar);
    }
    for u in &uyarilar {
        log::warn!("tarayıcı: {u}");
    }
    (TaramaSonucu { oyunlar, magazalar }, uyarilar)
}

#[cfg(test)]
pub mod test_yardim {
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU32, Ordering};
    static SAYAC: AtomicU32 = AtomicU32::new(0);

    /// Benzersiz, bos gecici klasor (testler bitince silinmez; temp altinda).
    pub fn gecici(ad: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!(
            "ty_tarayici_{}_{}_{}",
            ad,
            std::process::id(),
            SAYAC.fetch_add(1, Ordering::SeqCst)
        ));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(&p).unwrap();
        p
    }

    pub fn yaz(yol: &std::path::Path, icerik: &str) {
        if let Some(ana) = yol.parent() {
            std::fs::create_dir_all(ana).unwrap();
        }
        std::fs::write(yol, icerik).unwrap();
    }
}

#[cfg(test)]
mod testler {
    use super::kayit_defteri::SahteKayitDefteri;
    use super::test_yardim::*;
    use super::*;

    /// Gerçek bilgisayarı tarar (salt okunur): `cargo test gercek_tarama -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn gercek_tarama() {
        let veri = gecici("gercek_veri");
        let (s, u) = tara_hepsi(&veri);
        for m in &s.magazalar {
            println!("MAGAZA {:?}: {:?}, {} oyun, {} atlanan", m.magaza, m.durum, m.oyun_sayisi, m.atlanan_dosya);
        }
        for o in &s.oyunlar {
            println!("OYUN [{}] {} | build={:?} | {}", o.kimlik, o.ad, o.build_id, o.klasor);
        }
        for x in &u {
            println!("UYARI {x}");
        }
    }

    #[test]
    fn hicbir_magaza_yokken_bos_liste_ve_cokme_yok() {
        let veri = gecici("bos_veri");
        let (s, _) = tara_hepsi_ile(&SahteKayitDefteri::default(), None, &veri);
        assert!(s.oyunlar.is_empty());
        assert_eq!(s.magazalar.len(), 4);
        assert!(s.magazalar.iter().take(3).all(|m| matches!(m.durum, MagazaDurumuKodu::YukluDegil)));
    }
}
