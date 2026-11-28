//! Adım 11: yüklü oyunları katalogdaki oyunlarla eşler (saf fonksiyon, dosya/ağ yok).
//! Kural: önce mağaza kimliği (steam_appid / epic_id / gog_id), elle eklenenler exe adına göre.
//! Oyun adına göre eşleştirme YAPILMAZ.
pub mod surum;

use crate::tipler::*;

fn exe_eslesir(oyun: &YukluOyun, kat: &Oyun) -> bool {
    let Some(adlar) = &kat.exe_adlari else { return false };
    oyun.exe_adlari
        .iter()
        .any(|a| adlar.iter().any(|b| !b.is_empty() && a.eq_ignore_ascii_case(b)))
}

fn katalog_oyunu<'a>(oyun: &YukluOyun, katalog: &'a Katalog) -> Option<&'a Oyun> {
    katalog.oyunlar.iter().find(|k| match oyun.magaza {
        Magaza::Steam => oyun.steam_appid.is_some() && k.steam_appid == oyun.steam_appid,
        Magaza::Epic => oyun.epic_id.is_some() && k.epic_id == oyun.epic_id,
        Magaza::Gog => oyun.gog_id.is_some() && k.gog_id == oyun.gog_id,
        Magaza::Elle => exe_eslesir(oyun, k),
    })
}

/// Ücretsiz önce; sonra güncelleme tarihi yeni olan önce (tarihsiz en sona). Sabit sıralama.
fn kartlari_sirala(kartlar: &mut [YamaKarti]) {
    kartlar.sort_by(|a, b| {
        let ucretsiz = |k: &YamaKarti| !matches!(k.yama.ucret, Ucret::Ucretsiz);
        ucretsiz(a)
            .cmp(&ucretsiz(b))
            // "YYYY-AA-GG" metin olarak karşılaştırılabilir; None < Some olduğu için ters çevrilir.
            .then_with(|| b.yama.guncelleme_tarihi.cmp(&a.yama.guncelleme_tarihi))
    });
}

pub fn eslestir(yuklu: &[YukluOyun], katalog: &Katalog) -> Vec<OyunEslesmesi> {
    yuklu
        .iter()
        .map(|oyun| {
            let Some(k) = katalog_oyunu(oyun, katalog) else {
                return OyunEslesmesi {
                    oyun: oyun.clone(),
                    katalog_oyun_id: None,
                    durum: EslesmeDurumu::KatalogdaYok,
                    kartlar: vec![],
                };
            };
            // Resmi Türkçesi olan oyunda yama gösterilmez (MIMARI.md bölüm 2).
            if k.resmi_turkce {
                return OyunEslesmesi {
                    oyun: oyun.clone(),
                    katalog_oyun_id: Some(k.id.clone()),
                    durum: EslesmeDurumu::ResmiTurkce,
                    kartlar: vec![],
                };
            }
            let mut kartlar: Vec<YamaKarti> = katalog
                .yamalar
                .iter()
                .filter(|y| y.oyun_id == k.id)
                .filter_map(|y| {
                    let ekip = katalog.ekipler.iter().find(|e| e.id == y.ekip_id)?;
                    // Yapılmasını istemeyen ekibin yaması gösterilmez.
                    if matches!(ekip.izin_durumu, IzinDurumu::Istemiyor) {
                        return None;
                    }
                    Some(YamaKarti {
                        kurulum_durumu: baslangic_durumu(ekip, y),
                        kurulu_surum: None,
                        kurulum_tarihi: None,
                        oyun_guncellendi: false,
                        yama: y.clone(),
                        ekip: ekip.clone(),
                        surum_uyarisi: surum::uyari(oyun, y),
                        beklenen_build: y.steam_build_id,
                        mevcut_build: oyun.build_id,
                    })
                })
                .collect();
            kartlari_sirala(&mut kartlar);
            let durum = if kartlar.is_empty() {
                EslesmeDurumu::YamaYok
            } else {
                EslesmeDurumu::YamaVar
            };
            OyunEslesmesi { oyun: oyun.clone(), katalog_oyun_id: Some(k.id.clone()), durum, kartlar }
        })
        .collect()
}

/// Kurulabilirlik: ekip izin vermiş + zip türü + dosya ve hedef bilgisi tam. Kurulu olup olmadığını `kurulum::kontrol` ekler.
pub fn baslangic_durumu(ekip: &Ekip, y: &Yama) -> KurulumDurumu {
    let ok = matches!(ekip.izin_durumu, IzinDurumu::IzinVerdi)
        && y.kurulum.as_ref().is_some_and(|k| {
            k.tur == KurulumTuru::Zip && k.dosya.is_some() && k.hedef.is_some()
        });
    if ok { KurulumDurumu::Kurulabilir } else { KurulumDurumu::Kurulamaz }
}

#[cfg(test)]
mod testler {
    use super::*;

    fn oyun(m: Magaza, kimlik: &str) -> YukluOyun {
        YukluOyun {
            kimlik: kimlik.into(), magaza: m, ad: "X".into(), klasor: "C:\\x".into(),
            steam_appid: None, build_id: None, epic_id: None, gog_id: None, exe_adlari: vec![],
        }
    }
    fn steam(appid: u32, build: Option<u64>) -> YukluOyun {
        YukluOyun { steam_appid: Some(appid), build_id: build, ..oyun(Magaza::Steam, &format!("steam:{appid}")) }
    }
    fn kat_oyun(id: &str) -> Oyun {
        Oyun { id: id.into(), ad: id.into(), steam_appid: None, epic_id: None, gog_id: None, exe_adlari: None, resmi_turkce: false }
    }
    fn ekip(id: &str, izin: IzinDurumu) -> Ekip {
        Ekip { id: id.into(), ad: id.into(), site: None, discord: None, iletisim: None, izin_durumu: izin, not: None }
    }
    fn yama(id: &str, oyun: &str, ekip: &str, build: Option<u64>) -> Yama {
        Yama {
            id: id.into(), oyun_id: oyun.into(), ekip_id: ekip.into(), ucret: Ucret::Ucretsiz, fiyat_notu: None,
            yontem: Yontem::Elle, oyun_surumu: None, steam_build_id: build, yama_surumu: None,
            link: "https://example.com".into(), guncelleme_tarihi: Some("2026-11-01".into()),
            son_kontrol_tarihi: "2026-11-01".into(), uyarilar: None, kurulum: None,
        }
    }
    fn katalog(oyunlar: Vec<Oyun>, ekipler: Vec<Ekip>, yamalar: Vec<Yama>) -> Katalog {
        Katalog { sema_surumu: 1, katalog_tarihi: "2026-11-16".into(), ornek: None, oyunlar, ekipler, yamalar }
    }

    #[test]
    fn eslesen_oyun() {
        let mut o = kat_oyun("a"); o.steam_appid = Some(10);
        let k = katalog(vec![o], vec![ekip("e", IzinDurumu::IzinVerdi)], vec![yama("y", "a", "e", Some(5))]);
        let s = eslestir(&[steam(10, Some(5))], &k);
        assert_eq!(s[0].katalog_oyun_id.as_deref(), Some("a"));
        assert!(matches!(s[0].durum, EslesmeDurumu::YamaVar));
        assert!(matches!(s[0].kartlar[0].surum_uyarisi, SurumUyarisi::Uyumlu));
    }

    #[test]
    fn eslesmeyen_oyun_ada_bakilmaz() {
        let mut o = kat_oyun("a"); o.steam_appid = Some(10); o.ad = "X".into();
        let k = katalog(vec![o], vec![], vec![]);
        let s = eslestir(&[steam(99, None)], &k); // adı "X" ama kimliği farklı
        assert!(s[0].katalog_oyun_id.is_none());
        assert!(matches!(s[0].durum, EslesmeDurumu::KatalogdaYok));
        assert!(s[0].kartlar.is_empty());
    }

    #[test]
    fn birden_cok_yama_ve_istemeyen_ekip() {
        let mut o = kat_oyun("a"); o.epic_id = Some("Ep".into());
        let k = katalog(
            vec![o],
            vec![ekip("e1", IzinDurumu::IzinVerdi), ekip("e2", IzinDurumu::Bilgilendirilmedi), ekip("e3", IzinDurumu::Istemiyor)],
            vec![yama("y1", "a", "e1", None), yama("y2", "a", "e2", None), yama("y3", "a", "e3", None)],
        );
        let mut g = oyun(Magaza::Epic, "epic:1"); g.epic_id = Some("Ep".into());
        let s = eslestir(&[g], &k);
        assert_eq!(s[0].kartlar.len(), 2);
        assert!(s[0].kartlar.iter().all(|c| matches!(c.surum_uyarisi, SurumUyarisi::Desteklenmiyor)));
    }

    #[test]
    fn yama_yok_ve_resmi_turkce() {
        let mut a = kat_oyun("a"); a.gog_id = Some("1".into());
        let mut b = kat_oyun("b"); b.gog_id = Some("2".into()); b.resmi_turkce = true;
        let k = katalog(vec![a, b], vec![], vec![]);
        let mut g1 = oyun(Magaza::Gog, "gog:1"); g1.gog_id = Some("1".into());
        let mut g2 = oyun(Magaza::Gog, "gog:2"); g2.gog_id = Some("2".into());
        let s = eslestir(&[g1, g2], &k);
        assert!(matches!(s[0].durum, EslesmeDurumu::YamaYok));
        assert!(matches!(s[1].durum, EslesmeDurumu::ResmiTurkce));
    }

    #[test]
    fn surum_farki_ve_bilinmeyen() {
        let mut o = kat_oyun("a"); o.steam_appid = Some(10);
        let k = katalog(
            vec![o],
            vec![ekip("e", IzinDurumu::IzinVerdi)],
            vec![yama("y1", "a", "e", Some(5)), yama("y2", "a", "e", None)],
        );
        let s = eslestir(&[steam(10, Some(7))], &k);
        assert!(matches!(s[0].kartlar[0].surum_uyarisi, SurumUyarisi::Farkli));
        assert_eq!(s[0].kartlar[0].beklenen_build, Some(5));
        assert_eq!(s[0].kartlar[0].mevcut_build, Some(7));
        assert!(matches!(s[0].kartlar[1].surum_uyarisi, SurumUyarisi::Bilinmiyor));
        // oyunun build'i okunamadıysa da bilinmiyor
        let s = eslestir(&[steam(10, None)], &k);
        assert!(matches!(s[0].kartlar[0].surum_uyarisi, SurumUyarisi::Bilinmiyor));
    }

    #[test]
    fn elle_eklenen_exe_adina_gore() {
        let mut o = kat_oyun("a"); o.exe_adlari = Some(vec!["Game.EXE".into()]);
        let k = katalog(vec![o], vec![], vec![]);
        let mut g = oyun(Magaza::Elle, "elle:1"); g.exe_adlari = vec!["readme.txt".into(), "game.exe".into()];
        let mut h = oyun(Magaza::Elle, "elle:2"); h.exe_adlari = vec!["baska.exe".into()];
        let s = eslestir(&[g, h], &k);
        assert_eq!(s[0].katalog_oyun_id.as_deref(), Some("a"));
        assert!(s[1].katalog_oyun_id.is_none());
    }

    #[test]
    fn resmi_turkcede_kart_gosterilmez() {
        let mut o = kat_oyun("a"); o.steam_appid = Some(10); o.resmi_turkce = true;
        let k = katalog(vec![o], vec![ekip("e", IzinDurumu::IzinVerdi)], vec![yama("y", "a", "e", None)]);
        let s = eslestir(&[steam(10, None)], &k);
        assert!(matches!(s[0].durum, EslesmeDurumu::ResmiTurkce));
        assert!(s[0].kartlar.is_empty());
    }

    #[test]
    fn kartlar_ucretsiz_once_sonra_yeni_tarih() {
        let mut o = kat_oyun("a"); o.steam_appid = Some(10);
        let mut eski = yama("eski", "a", "e", None); eski.guncelleme_tarihi = Some("2025-01-01".into());
        let mut yeni = yama("yeni", "a", "e", None); yeni.guncelleme_tarihi = Some("2026-10-01".into());
        let mut tarihsiz = yama("tarihsiz", "a", "e", None); tarihsiz.guncelleme_tarihi = None;
        let mut ucretli = yama("ucretli", "a", "e", None); ucretli.ucret = Ucret::Ucretli;
        ucretli.guncelleme_tarihi = Some("2026-11-15".into());
        let k = katalog(vec![o], vec![ekip("e", IzinDurumu::IzinVerdi)], vec![ucretli, tarihsiz, eski, yeni]);
        let s = eslestir(&[steam(10, None)], &k);
        let sira: Vec<&str> = s[0].kartlar.iter().map(|c| c.yama.id.as_str()).collect();
        assert_eq!(sira, ["yeni", "eski", "tarihsiz", "ucretli"]);
    }
}
