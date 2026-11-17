//! Elle ekleme: kullanıcı klasör seçer → klasör + 2 alt seviyede .exe adları toplanır →
//! `elle_oyunlar.json` (uygulama veri klasörü). Tanıma eşleştirmenin işidir.
use super::MagazaSonucu;
use crate::hata::UygulamaHatasi;
use crate::tipler::*;
use serde::{Deserialize, Serialize};
use std::path::Path;

const DOSYA: &str = "elle_oyunlar.json";

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Kayit {
    sira: u32,
    ad: String,
    klasor: String,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct Depo {
    oyunlar: Vec<Kayit>,
}

/// Dosya yok/bozuksa boş depo + (varsa) uyarı.
fn depo_oku(veri: &Path) -> (Depo, Option<String>) {
    let yol = veri.join(DOSYA);
    match std::fs::read_to_string(&yol) {
        Ok(m) => match serde_json::from_str::<Depo>(m.trim_start_matches('\u{feff}')) {
            Ok(d) => (d, None),
            Err(e) => (Depo::default(), Some(format!("{DOSYA} bozuk, boş sayıldı: {e}"))),
        },
        Err(_) => (Depo::default(), None),
    }
}

fn depo_yaz(veri: &Path, d: &Depo) -> Result<(), UygulamaHatasi> {
    let hata = |m: String| UygulamaHatasi::yeni("elle_kayit_yazilamadi", &format!("Oyun listesi kaydedilemedi: {m}"));
    std::fs::create_dir_all(veri).map_err(|e| hata(e.to_string()))?;
    let m = serde_json::to_string_pretty(d).map_err(|e| hata(e.to_string()))?;
    // Once gecici dosyaya yaz: yarim yazilmis dosya eski listeyi bozmasin.
    let gecici = veri.join(format!("{DOSYA}.tmp"));
    std::fs::write(&gecici, m).map_err(|e| hata(e.to_string()))?;
    std::fs::rename(&gecici, veri.join(DOSYA)).map_err(|e| hata(e.to_string()))
}

/// Klasör ve 2 alt seviyedeki .exe adları (küçük harf, tekil, sıralı). Okunamayanlar sessizce atlanır.
pub fn exe_adlari(klasor: &Path) -> Vec<String> {
    fn gez(k: &Path, derinlik: u32, cikti: &mut Vec<String>) {
        let Ok(g) = std::fs::read_dir(k) else { return };
        for e in g.flatten() {
            let yol = e.path();
            let Ok(tur) = e.file_type() else { continue };
            if tur.is_dir() {
                if derinlik < 2 {
                    gez(&yol, derinlik + 1, cikti);
                }
            } else if let Some(ad) = yol.file_name().and_then(|s| s.to_str()) {
                if ad.to_ascii_lowercase().ends_with(".exe") {
                    cikti.push(ad.to_lowercase());
                }
            }
        }
    }
    let mut c = vec![];
    gez(klasor, 0, &mut c);
    c.sort();
    c.dedup();
    c
}

fn oyuna_cevir(k: &Kayit) -> YukluOyun {
    YukluOyun {
        kimlik: format!("elle:{}", k.sira),
        magaza: Magaza::Elle,
        ad: k.ad.clone(),
        klasor: k.klasor.clone(),
        steam_appid: None,
        build_id: None,
        epic_id: None,
        gog_id: None,
        exe_adlari: exe_adlari(Path::new(&k.klasor)),
    }
}

/// Klasörü ekler (aynı klasör zaten varsa mevcut kaydı döner). Ad = klasör adı.
pub fn ekle(veri: &Path, klasor: &str) -> Result<YukluOyun, UygulamaHatasi> {
    let yol = Path::new(klasor);
    if !yol.is_dir() {
        return Err(UygulamaHatasi::yeni("klasor_yok", "Seçilen klasör bulunamadı."));
    }
    let (mut d, _) = depo_oku(veri);
    if let Some(var) = d.oyunlar.iter().find(|k| k.klasor.eq_ignore_ascii_case(klasor)) {
        return Ok(oyuna_cevir(var));
    }
    let ad = yol.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| klasor.to_string());
    let sira = d.oyunlar.iter().map(|k| k.sira).max().unwrap_or(0) + 1;
    let k = Kayit { sira, ad, klasor: klasor.to_string() };
    d.oyunlar.push(k.clone());
    depo_yaz(veri, &d)?;
    Ok(oyuna_cevir(&k))
}

/// `kimlik`: "elle:<sıra>". Kayıt yoksa sessizce başarılı.
pub fn sil(veri: &Path, kimlik: &str) -> Result<(), UygulamaHatasi> {
    let Some(sira) = kimlik.strip_prefix("elle:").and_then(|s| s.parse::<u32>().ok()) else {
        return Err(UygulamaHatasi::yeni("gecersiz_kimlik", "Geçersiz oyun kimliği."));
    };
    let (mut d, _) = depo_oku(veri);
    let once = d.oyunlar.len();
    d.oyunlar.retain(|k| k.sira != sira);
    if d.oyunlar.len() != once {
        depo_yaz(veri, &d)?;
    }
    Ok(())
}

/// Kayıtlı elle oyunlar. Klasörü silinmiş oyun listede kalır (exe_adlari boş) + uyarı.
pub fn tara(veri: &Path) -> MagazaSonucu {
    let (d, uyari) = depo_oku(veri);
    let mut uyarilar: Vec<String> = uyari.into_iter().collect();
    let atlanan = uyarilar.len() as u32;
    let mut oyunlar = vec![];
    for k in &d.oyunlar {
        if !Path::new(&k.klasor).is_dir() {
            uyarilar.push(format!("Elle eklenen klasör bulunamadı: {}", k.klasor));
        }
        oyunlar.push(oyuna_cevir(k));
    }
    MagazaSonucu::bulundu(Magaza::Elle, oyunlar, atlanan, uyarilar)
}

#[cfg(test)]
mod testler {
    use super::super::test_yardim::*;
    use super::*;

    #[test]
    fn ekle_tara_sil_ve_exe_derinligi() {
        let veri = gecici("elle_veri");
        let oyun = gecici("elle_oyun");
        yaz(&oyun.join("Oyun.EXE"), "");
        yaz(&oyun.join("bin/x64/Cekirdek.exe"), "");
        yaz(&oyun.join("a/b/c/cok_derin.exe"), "");
        yaz(&oyun.join("not.txt"), "");
        let o = ekle(&veri, &oyun.to_string_lossy()).unwrap();
        assert_eq!(o.kimlik, "elle:1");
        assert_eq!(o.exe_adlari, vec!["cekirdek.exe", "oyun.exe"]);
        // ayni klasor ikinci kez eklenmez
        assert_eq!(ekle(&veri, &oyun.to_string_lossy()).unwrap().kimlik, "elle:1");

        let s = tara(&veri);
        assert_eq!(s.oyunlar.len(), 1);
        assert!(s.uyarilar.is_empty());

        sil(&veri, "elle:1").unwrap();
        assert!(tara(&veri).oyunlar.is_empty());
        assert!(sil(&veri, "steam:5").is_err());
    }

    #[test]
    fn silinmis_klasor_listede_kalir_ve_bozuk_dosya_cokertmez() {
        let veri = gecici("elle_veri2");
        let oyun = gecici("elle_oyun2");
        ekle(&veri, &oyun.to_string_lossy()).unwrap();
        std::fs::remove_dir_all(&oyun).unwrap();
        let s = tara(&veri);
        assert_eq!(s.oyunlar.len(), 1);
        assert!(s.oyunlar[0].exe_adlari.is_empty());
        assert_eq!(s.uyarilar.len(), 1);

        yaz(&veri.join(DOSYA), "{ bozuk");
        let s = tara(&veri);
        assert!(s.oyunlar.is_empty());
        assert_eq!(s.durum.atlanan_dosya, 1);
        // bozuk dosya uzerine yeni ekleme calisir
        let yeni = gecici("elle_oyun3");
        assert!(ekle(&veri, &yeni.to_string_lossy()).is_ok());
    }

    #[test]
    fn olmayan_klasor_reddedilir() {
        let veri = gecici("elle_veri3");
        assert!(ekle(&veri, "Z:\\yok_klasor").is_err());
    }
}
