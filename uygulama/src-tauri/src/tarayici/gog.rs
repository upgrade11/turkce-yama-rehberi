//! GOG: HKLM\SOFTWARE\WOW6432Node\GOG.com\Games\<id> (gameID, gameName, path) + goggame-*.info ile ad doğrulama.
use super::kayit_defteri::{KayitDefteri, Kovan};
use super::MagazaSonucu;
use crate::tipler::*;
use std::path::Path;

const ANA_YOL: &str = r"SOFTWARE\WOW6432Node\GOG.com\Games";

/// Mağazanın "kökü" kayıt defteri olduğu için `kd` alır.
pub fn tara(kd: &dyn KayitDefteri) -> MagazaSonucu {
    let Some(altlar) = kd.alt_anahtarlar(Kovan::Hklm, ANA_YOL) else {
        return MagazaSonucu::yuklu_degil(Magaza::Gog);
    };
    let mut oyunlar = vec![];
    let mut atlanan = 0;
    let mut uyarilar = vec![];
    for alt in altlar {
        let yol = format!(r"{ANA_YOL}\{alt}");
        let id = kd.metin(Kovan::Hklm, &yol, "gameID").unwrap_or_else(|| alt.clone());
        let id = id.trim().to_string();
        let (Some(klasor), true) = (kd.metin(Kovan::Hklm, &yol, "path").filter(|p| !p.trim().is_empty()), !id.is_empty() && id.chars().all(|c| c.is_ascii_digit())) else {
            atlanan += 1;
            uyarilar.push(format!("GOG kaydı atlandı ({alt}): path veya gameID geçersiz."));
            continue;
        };
        let kayit_adi = kd.metin(Kovan::Hklm, &yol, "gameName").filter(|s| !s.trim().is_empty());
        let info_adi = info_adi_oku(Path::new(&klasor), &id);
        let Some(ad) = info_adi.or(kayit_adi) else {
            atlanan += 1;
            uyarilar.push(format!("GOG kaydı atlandı ({alt}): oyun adı yok."));
            continue;
        };
        if !oyunlar.iter().any(|o: &YukluOyun| o.gog_id.as_deref() == Some(&id)) {
            oyunlar.push(YukluOyun {
                kimlik: format!("gog:{id}"),
                magaza: Magaza::Gog,
                ad,
                klasor,
                steam_appid: None,
                build_id: None,
                epic_id: None,
                gog_id: Some(id),
                exe_adlari: vec![],
            });
        }
    }
    oyunlar.sort_by(|a, b| a.ad.to_lowercase().cmp(&b.ad.to_lowercase()));
    MagazaSonucu::bulundu(Magaza::Gog, oyunlar, atlanan, uyarilar)
}

/// `goggame-<id>.info` içindeki "name" (bozuksa/yoksa None; kayıt defteri adına dönülür).
fn info_adi_oku(klasor: &Path, id: &str) -> Option<String> {
    let m = std::fs::read_to_string(klasor.join(format!("goggame-{id}.info"))).ok()?;
    let v: serde_json::Value = serde_json::from_str(m.trim_start_matches('\u{feff}')).ok()?;
    v.get("name")?.as_str().map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
}

#[cfg(test)]
mod testler {
    use super::super::kayit_defteri::SahteKayitDefteri;
    use super::super::test_yardim::*;
    use super::*;

    fn kayit(kd: &mut SahteKayitDefteri, id: &str, ad: &str, yol: &str) {
        let k = format!(r"{ANA_YOL}\{id}");
        kd.deger_koy(Kovan::Hklm, &k, "gameID", id);
        kd.deger_koy(Kovan::Hklm, &k, "gameName", ad);
        kd.deger_koy(Kovan::Hklm, &k, "path", yol);
    }

    #[test]
    fn kayit_info_ve_bozuk_kayit() {
        let k1 = gecici("gog1");
        yaz(&k1.join("goggame-1207658924.info"), r#"{"name":"Gerçek Ad (info)","gameId":"1207658924"}"#);
        let k2 = gecici("gog2");
        yaz(&k2.join("goggame-1495134320.info"), "{ bozuk"); // kayit adina doner
        let mut kd = SahteKayitDefteri::default();
        kd.alt_koy(Kovan::Hklm, ANA_YOL, &["1207658924", "1495134320", "999", "abc"]);
        kayit(&mut kd, "1207658924", "Kayit Adi", &k1.to_string_lossy());
        kayit(&mut kd, "1495134320", "The Witcher 3", &k2.to_string_lossy());
        kd.deger_koy(Kovan::Hklm, &format!(r"{ANA_YOL}\999"), "gameName", "Yolsuz"); // path yok
        kayit(&mut kd, "abc", "Sayi Degil", "C:\\x");

        let s = tara(&kd);
        assert!(matches!(s.durum.durum, MagazaDurumuKodu::Bulundu));
        assert_eq!(s.oyunlar.len(), 2);
        assert_eq!(s.durum.atlanan_dosya, 2);
        let a = s.oyunlar.iter().find(|o| o.kimlik == "gog:1207658924").unwrap();
        assert_eq!(a.ad, "Gerçek Ad (info)");
        assert_eq!(a.gog_id.as_deref(), Some("1207658924"));
        assert_eq!(s.oyunlar.iter().find(|o| o.kimlik == "gog:1495134320").unwrap().ad, "The Witcher 3");
    }

    #[test]
    fn gog_yoksa_yuklu_degil() {
        assert!(matches!(tara(&SahteKayitDefteri::default()).durum.durum, MagazaDurumuKodu::YukluDegil));
    }
}
