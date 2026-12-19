//! Kurma ve kaldırmanın baştan sona akışı (KURMA_PLANI.md bölüm 3). Komut katmanı yalnızca bunu çağırır.
//! Tüm girdiler Rust'taki katalog, tarayıcı ve kurulum kayıtlarından gelir; arayüzden yalnızca kimlikler alınır.
use super::indir::{indir_uzantili, Getirici, IndirHata};
use super::kayit::*;
use super::kontrol::{kayit_durumu, olc, on_kontrol, oyun_calisiyor, KontrolHatasi, OnKontrol};
use super::makine;
use super::yedek::{self, Asama, KaldirmaRaporu, KurulumIstegi, YedekHatasi};
use super::zip_plan::{arsiv_ac, plan_cikar, PlanAyari};
use crate::eslestirme::baslangic_durumu;
use crate::hata::UygulamaHatasi;
use crate::tipler::*;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

/// Aynı anda tek kurulum/kaldırma. `iptal` yalnızca süren işlemin bayrağıdır.
#[derive(Default)]
pub struct IslemKilidi {
    iptal: Mutex<Option<Arc<AtomicBool>>>,
}

pub struct Islem<'a> {
    kilit: &'a IslemKilidi,
    pub iptal: Arc<AtomicBool>,
}

impl IslemKilidi {
    pub fn al(&self) -> Result<Islem<'_>, UygulamaHatasi> {
        let mut g = self.iptal.lock().unwrap_or_else(|e| e.into_inner());
        if g.is_some() {
            return Err(hata("islem_suruyor", "Şu an başka bir kurulum ya da kaldırma sürüyor."));
        }
        let iptal = Arc::new(AtomicBool::new(false));
        *g = Some(iptal.clone());
        Ok(Islem { kilit: self, iptal })
    }
    pub fn iptal_et(&self) {
        if let Some(b) = self.iptal.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
            b.store(true, Ordering::Relaxed);
        }
    }
}

impl Drop for Islem<'_> {
    fn drop(&mut self) {
        *self.kilit.iptal.lock().unwrap_or_else(|e| e.into_inner()) = None;
    }
}

/// Süreçler arası kilit: programın ikinci bir kopyası açıksa aynı anda işlem yapılmaz. `IslemKilidi`
/// alındıktan sonra alınır; dönen dosya işlem bitene dek tutulmalı.
pub fn surec_kilidi_al(veri: &Path) -> Result<std::fs::File, UygulamaHatasi> {
    match surec_kilidi(veri) {
        Ok(Some(f)) => Ok(f),
        Ok(None) => Err(hata("islem_suruyor", "Programın başka bir penceresinde kurulum ya da kaldırma sürüyor.")),
        Err(_) => Err(hata("disk_hatasi", "Program veri klasörüne yazılamıyor.")),
    }
}

fn hata(kod: &str, mesaj: &str) -> UygulamaHatasi {
    UygulamaHatasi::yeni(kod, mesaj)
}
fn k_hata(e: KontrolHatasi) -> UygulamaHatasi {
    hata(e.kod(), &e.mesaj())
}
fn i_hata(e: IndirHata) -> UygulamaHatasi {
    hata(e.kod(), &e.mesaj())
}
fn y_hata(e: YedekHatasi) -> UygulamaHatasi {
    hata(e.kod(), &e.mesaj())
}
fn m_hata(e: makine::MakineHatasi) -> UygulamaHatasi {
    hata(e.kod(), &e.mesaj())
}

/// Bir kurulum kaydını kaldırır. Tamamlanmış ama dosyaları sonradan değişmiş kurulumda (oyun güncellenmiş)
/// güvenli temizleme yapılır: yalnızca hâlâ yamalı olan dosyalar geri alınır. Katalog gerekmez.
/// `guncel_klasor`: taramanın bu oyun için bugün bulduğu klasör. Kayıttaki klasör artık yoksa (oyun taşınmış)
/// kaldırma oraya güvenli temizleme kipinde uygulanır. Elle eklenen oyunların kimliği yeniden
/// kullanılabildiği için onlarda uygulanmaz.
pub fn kaldir_akisi(
    veri: &Path,
    oyun_kimlik: &str,
    yama_id: &str,
    guncel_klasor: Option<&Path>,
) -> Result<KaldirmaRaporu, UygulamaHatasi> {
    let mut kayit = oyun_kayitlari(veri, oyun_kimlik)
        .into_iter()
        .find(|k| k.yama_id == yama_id)
        .ok_or_else(|| y_hata(YedekHatasi::KayitYok))?;
    if kayit.yedek_tamam && !Path::new(&kayit.oyun_klasoru).is_dir() {
        match guncel_klasor.filter(|p| p.is_dir() && !oyun_kimlik.starts_with("elle:")) {
            Some(yeni) => kayit = yedek::klasoru_tasi(veri, oyun_kimlik, yama_id, yeni).map_err(y_hata)?,
            None => {
                return Err(hata(
                    "oyun_klasoru_yok",
                    &format!(
                        "Yamanın kurulduğu oyun klasörü bulunamadı ({}). Oyunu taşıdıysanız listeyi yenileyip tekrar \
                         deneyin. Orijinal dosyaların yedeği korunuyor.",
                        kayit.oyun_klasoru
                    ),
                ))
            }
        }
    }
    // Yedek bitmediyse oyuna hiç dokunulmamıştır; oyun açık olsa da kayıt silinebilir.
    if kayit.yedek_tamam {
        let ek: Vec<&str> = kayit.dosyalar.iter().map(|d| d.yol.as_str()).collect();
        if let Some(ad) = oyun_calisiyor(Path::new(&kayit.oyun_klasoru), &ek) {
            return Err(k_hata(KontrolHatasi::OyunCalisiyor(ad)));
        }
    }
    let bozulmus = kayit.durum == KayitDurumu::Tamam && !olc(&kayit).tutmayan.is_empty();
    let r = if bozulmus {
        yedek::kaydi_temizle(veri, oyun_kimlik, yama_id)
    } else {
        yedek::kaldir(veri, oyun_kimlik, yama_id)
    }
    .map_err(y_hata)?;
    if !r.basarisiz.is_empty() {
        return Err(hata(
            "geri_alinamadi",
            &format!("Şu dosyalar geri yüklenemedi: {}. Yedek korunuyor, tekrar deneyin.", r.basarisiz.join(", ")),
        ));
    }
    Ok(r)
}

/// Kurar. Aynı yamanın eski ya da bozulmuş kurulumu varsa ("Güncelle" / "Yeniden kur") yeni dosya inip
/// doğrulandıktan sonra eskisi kaldırılır.
pub fn kur_akisi(
    veri: &Path,
    oyun: &YukluOyun,
    yama: &Yama,
    getirici: &dyn Getirici,
    iptal: &AtomicBool,
    olay: &mut dyn FnMut(KurulumIlerleme),
) -> Result<(), UygulamaHatasi> {
    let kurulamaz = || hata("kurulamaz", "Bu yama programın içinden kurulamıyor. Ekibin sayfasından indirebilirsiniz.");
    if baslangic_durumu(yama) != KurulumDurumu::Kurulabilir {
        return Err(kurulamaz());
    }
    let k = yama.kurulum.as_ref().ok_or_else(kurulamaz)?;
    let (Some(dosya), Some(hedef)) = (k.dosya.as_ref(), k.hedef.as_ref()) else { return Err(kurulamaz()) };
    if hedef.kok != "oyun_klasoru" {
        return Err(kurulamaz());
    }

    let mevcut = oyun_kayitlari(veri, &oyun.kimlik);
    let yenileme = match mevcut.as_slice() {
        [] => false,
        [e] if e.yama_id == yama.id => match kayit_durumu(e, yama, true) {
            KurulumDurumu::KuruluEski | KurulumDurumu::KuruluBozulmus => true,
            KurulumDurumu::Yarim => {
                return Err(hata("yarim_kurulum", "Önceki kurulum yarım kalmış. Önce \"Geri al\" düğmesine basın."))
            }
            _ => return Err(k_hata(KontrolHatasi::ZatenKurulu)),
        },
        _ => return Err(k_hata(KontrolHatasi::ZatenKurulu)),
    };

    let klasor = PathBuf::from(&oyun.klasor);
    on_kontrol(&OnKontrol {
        veri,
        oyun_kimlik: &oyun.kimlik,
        oyun_klasoru: &klasor,
        kontrol_dosyasi: &hedef.kontrol_dosyasi,
        alt_klasor: hedef.alt_klasor.as_deref(),
        boyut: dosya.boyut,
        yenileme,
    })
    .map_err(k_hata)?;

    let mut son = None;
    let mut bildir = |asama: KurulumAsamasi, yuzde: u8| {
        if son != Some((asama, yuzde)) {
            son = Some((asama, yuzde));
            olay(KurulumIlerleme { yama_id: yama.id.clone(), asama, yuzde });
        }
    };
    let gunluk = |olay: &str, asama: &str, sonuc: &str| {
        gunluge_yaz(veri, &GunlukOlayi::yeni(olay, &oyun.kimlik, &yama.id, Some(asama), Some(sonuc)));
    };

    let makine = k.tur == KurulumTuru::Makine;
    let uzanti = if makine { "makine" } else { "zip" };

    bildir(KurulumAsamasi::Indiriliyor, 0);
    let paket = indir_uzantili(getirici, &dosya.url, &dosya.sha256, dosya.boyut, &indirilenler(veri), uzanti, iptal, &mut |n, t| {
        bildir(KurulumAsamasi::Indiriliyor, (n.saturating_mul(100) / t.max(1)).min(100) as u8);
        if n >= t {
            bildir(KurulumAsamasi::Dogrulaniyor, 100);
        }
    })
    .map_err(|e| {
        gunluk(if e == IndirHata::Iptal { "iptal" } else { "hata" }, "indirme", e.kod());
        i_hata(e)
    })?;
    bildir(KurulumAsamasi::Dogrulaniyor, 100);
    if iptal.load(Ordering::Relaxed) {
        gunluk("iptal", "dogrulama", "oyuna dokunulmadı");
        return Err(y_hata(YedekHatasi::Iptal));
    }

    // Makine paketi: yenileme ön kontrolünden ÖNCE çözülür (arsiv_ac+plan_cikar geçici zip'i okur).
    let mut gecici: Option<makine::Hazirlik> = None;
    if makine {
        let h = makine::hazirla(veri, &paket, &yama.id).map_err(|e| {
            gunluk("hata", "hazirlik", e.kod());
            m_hata(e)
        })?;
        gecici = Some(h);
    }
    let zip = match &gecici {
        Some(h) => h.zip_yolu.clone(),
        None => paket,
    };

    let ayar = PlanAyari {
        zip_ic_kok: hedef.zip_ic_kok.clone(),
        alt_klasor: hedef.alt_klasor.clone(),
        izinli_uzantilar: k.izinli_uzantilar.clone().unwrap_or_default(),
        makine_paketi: makine,
    };
    // İndirme uzun sürmüş olabilir: oyun bu arada açılmış mı.
    if let Some(ad) = oyun_calisiyor(&klasor, &[&hedef.kontrol_dosyasi]) {
        return Err(k_hata(KontrolHatasi::OyunCalisiyor(ad)));
    }
    if yenileme {
        // Eski kurulum, yeni arşiv sorunsuz okunmadan kaldırılmaz.
        arsiv_ac(&zip)
            .and_then(|mut a| plan_cikar(&mut a, &ayar))
            .map_err(|e| y_hata(YedekHatasi::Plan(e)))?;
        kaldir_akisi(veri, &oyun.kimlik, &yama.id, Some(&klasor))?;
    }

    let istek = KurulumIstegi {
        oyun_kimlik: oyun.kimlik.clone(),
        yama_id: yama.id.clone(),
        yama_surumu: yama.yama_surumu.clone(),
        zip_sha256: dosya.sha256.clone(),
        build_id: oyun.build_id,
        oyun_klasoru: klasor,
        zip_yolu: zip,
        ayar,
    };
    yedek::kur(
        veri,
        &istek,
        // Eski yama kaldırıldıktan sonra iptal kabul edilmez: kullanıcı yamasız kalmasın.
        &|| !yenileme && iptal.load(Ordering::Relaxed),
        &mut |a, yuzde| {
            let asama = match a {
                Asama::Yedekleniyor => KurulumAsamasi::Yedekleniyor,
                Asama::Kopyalaniyor => KurulumAsamasi::Kopyalaniyor,
            };
            bildir(asama, yuzde);
        },
    )
    .map_err(|e| {
        let mut h = y_hata(e);
        if yenileme {
            h.mesaj.push_str(" Eski yama kaldırılmıştı; oyun şu an yamasız.");
        }
        h
    })?;

    // Makine adımları (delete/run/font/dil...): dosya kopyalandıktan sonra çalışır.
    // Hata olursa tüm kurulum geri alınır; başarıda yalnız geçici klasör silinir
    // (geçici zip'i yedek::kur zaten siler, .makine indirme dosyası sha önbelleği olarak kalır).
    if let Some(h) = &gecici {
        let adimlar = k.makine.as_ref().map(|m| m.adimlar.clone()).unwrap_or_default();
        let yedek_klasoru = yedek_dizini(veri, &oyun.kimlik, &yama.id);
        let ortam = makine::Ortam::uret(&istek.oyun_klasoru, &h.kok, &yedek_klasoru, oyun.steam_appid);
        if let Err(e) = makine::adimlari_calistir(&ortam, &adimlar) {
            gunluk("hata", "adimlar", e.kod());
            if kaldir_akisi(veri, &oyun.kimlik, &yama.id, Some(&istek.oyun_klasoru)).is_err() {
                log::warn!("makine adımı hatası: geri alma da başarısız oldu");
            }
            let _ = std::fs::remove_file(&h.zip_yolu);
            let _ = std::fs::remove_dir_all(&h.kok);
            return Err(m_hata(e));
        }
    }
    if let Some(h) = &gecici {
        let _ = std::fs::remove_dir_all(&h.kok);
    }

    bildir(KurulumAsamasi::Bitti, 100);
    Ok(())
}

#[cfg(test)]
mod testler {
    use super::super::indir::{sha256_dosya, Yanit, IZINLI_ALANLAR};
    use super::*;
    use std::cell::Cell;
    use std::fs;
    use std::io::{Cursor, Write};

    struct Sahte {
        veri: Vec<u8>,
        cagri: Cell<u32>,
    }
    impl Getirici for Sahte {
        fn al(&self, _url: &str, bas: u64) -> Result<Yanit, IndirHata> {
            self.cagri.set(self.cagri.get() + 1);
            let kalan = self.veri[bas as usize..].to_vec();
            Ok(Yanit::Icerik {
                durum: if bas > 0 { 206 } else { 200 },
                uzunluk: Some(kalan.len() as u64),
                okuyucu: Box::new(Cursor::new(kalan)),
            })
        }
    }

    fn zip_yap(dosyalar: &[(&str, &str)]) -> Vec<u8> {
        let mut z = zip::ZipWriter::new(Cursor::new(Vec::new()));
        for (ad, icerik) in dosyalar {
            z.start_file(*ad, zip::write::SimpleFileOptions::default()).unwrap();
            z.write_all(icerik.as_bytes()).unwrap();
        }
        z.finish().unwrap().into_inner()
    }

    struct Ortam {
        t: tempfile::TempDir,
        veri: PathBuf,
        oyun: YukluOyun,
    }
    impl Ortam {
        fn yeni() -> Self {
            let t = tempfile::tempdir().unwrap();
            let veri = t.path().join("veri");
            let klasor = t.path().join("oyun");
            fs::create_dir_all(&klasor).unwrap();
            fs::write(klasor.join("oyun.dat"), "x").unwrap();
            fs::write(klasor.join("metin.txt"), "english").unwrap();
            let oyun = YukluOyun {
                kimlik: "steam:1".into(), magaza: Magaza::Steam, ad: "O".into(),
                klasor: klasor.to_string_lossy().into(), steam_appid: Some(1), build_id: Some(7),
                epic_id: None, gog_id: None, exe_adlari: vec![],
            };
            Self { t, veri, oyun }
        }
        fn oku(&self, yol: &str) -> String {
            fs::read_to_string(Path::new(&self.oyun.klasor).join(yol)).unwrap_or_default()
        }
        fn yaz(&self, yol: &str, icerik: &str) {
            fs::write(Path::new(&self.oyun.klasor).join(yol), icerik).unwrap();
        }
        fn kur(&self, yama: &Yama, g: &Sahte) -> Result<(), UygulamaHatasi> {
            kur_akisi(&self.veri, &self.oyun, yama, g, &AtomicBool::new(false), &mut |_| {})
        }
        fn kayit_var(&self) -> bool {
            !oyun_kayitlari(&self.veri, "steam:1").is_empty()
        }
    }

    fn yama(o: &Ortam, surum: &str, zip: &[u8]) -> (Yama, Sahte) {
        let gecici = o.t.path().join("ozet.bin");
        fs::write(&gecici, zip).unwrap();
        let yama = Yama {
            id: "y".into(), oyun_id: "o".into(), ekip_id: "e".into(), ucret: Ucret::Ucretsiz, fiyat_notu: None,
            yontem: Yontem::Elle, oyun_surumu: None, steam_build_id: None, yama_surumu: Some(surum.into()),
            link: "https://example.com".into(), guncelleme_tarihi: None, son_kontrol_tarihi: "2026-11-01".into(),
            uyarilar: None,
            dublaj_var: None,
            kurulum: Some(Kurulum {
                tur: KurulumTuru::Zip,
                izin_tarihi: "2026-11-01".into(),
                dosya: Some(KurulumDosyasi {
                    url: format!("https://{}/a.zip", IZINLI_ALANLAR[0]),
                    sha256: sha256_dosya(&gecici).unwrap(),
                    boyut: zip.len() as u64,
                }),
                hedef: Some(KurulumHedefi {
                    kok: "oyun_klasoru".into(), alt_klasor: None,
                    kontrol_dosyasi: "oyun.dat".into(), zip_ic_kok: None,
                }),
                izinli_uzantilar: None,
                notlar: None,
                makine: None,
            }),
        };
        (yama, Sahte { veri: zip.to_vec(), cagri: Cell::new(0) })
    }

    /// Küçük tar frame'i (Python tarfile+zstandard ile üretildi): a.txt="merhaba", b/c.txt="dunya".
    const FRAME_KUCUK_TAR: &str = "28b52ffd600027d50200b2c30c11a0edb84966f2b1a92a3cba7315acdff414d34555741cd3b24312e88c98bdd50ec0e386f15770b2bbaad71f7d29ab6fd981030e20a097efffcf3db80f40256354aabb7c00a9a957399de27fa63d3800070c0ab09d2e1c";

    /// Makine çeviri yaması: MKPK v2 paket + tek `delete` adımı (b/c.txt silinir).
    fn makine_yama(o: &Ortam) -> (Yama, Sahte) {
        let mut paket = b"MKPK".to_vec();
        paket.push(2); // v2: anahtar gerekmez
        let bayt: Vec<u8> = (0..FRAME_KUCUK_TAR.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&FRAME_KUCUK_TAR[i..i + 2], 16).unwrap())
            .collect();
        paket.extend_from_slice(&bayt);
        let gecici = o.t.path().join("makine.bin");
        fs::write(&gecici, &paket).unwrap();
        let yama = Yama {
            id: "y".into(), oyun_id: "o".into(), ekip_id: "e".into(), ucret: Ucret::Ucretsiz, fiyat_notu: None,
            yontem: Yontem::Elle, oyun_surumu: None, steam_build_id: None, yama_surumu: Some("1.0".into()),
            link: "https://example.com".into(), guncelleme_tarihi: None, son_kontrol_tarihi: "2026-11-01".into(),
            uyarilar: None,
            dublaj_var: None,
            kurulum: Some(Kurulum {
                tur: KurulumTuru::Makine,
                izin_tarihi: "2026-11-01".into(),
                dosya: Some(KurulumDosyasi {
                    url: format!("https://{}/a.makine", IZINLI_ALANLAR[0]),
                    sha256: sha256_dosya(&gecici).unwrap(),
                    boyut: paket.len() as u64,
                }),
                hedef: Some(KurulumHedefi {
                    kok: "oyun_klasoru".into(), alt_klasor: None,
                    kontrol_dosyasi: "".into(), zip_ic_kok: None,
                }),
                izinli_uzantilar: None,
                notlar: None,
                makine: Some(KurulumMakine {
                    tur: "direct".into(),
                    adimlar: vec![MakineAdimi {
                        action: "delete".into(), src: None, dest: Some("b/c.txt".into()),
                        exe: None, fallback: None, args: None, work_dir: None, language: None,
                    }],
                }),
            }),
        };
        (yama, Sahte { veri: paket, cagri: Cell::new(0) })
    }

    #[test]
    fn makine_paketi_kurulumu_ve_geri_almasi() {
        let o = Ortam::yeni();
        // Orijinal durum: b/c.txt oyun klasöründe (delete adımı silecek).
        fs::create_dir_all(Path::new(&o.oyun.klasor).join("b")).unwrap();
        fs::write(Path::new(&o.oyun.klasor).join("b/c.txt"), "dunya").unwrap();

        let (y, g) = makine_yama(&o);
        o.kur(&y, &g).unwrap();
        assert_eq!(o.oku("a.txt"), "merhaba");
        assert!(!Path::new(&o.oyun.klasor).join("b/c.txt").exists());
        let kayit = oyun_kayitlari(&o.veri, "steam:1").remove(0);
        let m = kayit.makine.expect("makine kaydı olmalı");
        assert_eq!(m.silinenler.len(), 1);
        // Geçici açma klasörü kurulumdan sonra temizlenir.
        assert!(!o.veri.join("indirilenler/_gecici/makine_y").exists());

        kaldir_akisi(&o.veri, "steam:1", "y", None).unwrap();
        assert_eq!(o.oku("b/c.txt"), "dunya");
        assert!(!Path::new(&o.oyun.klasor).join("a.txt").exists());
    }

    #[test]
    fn kur_ilerleme_ve_kaldir() {
        let o = Ortam::yeni();
        let (y, g) = yama(&o, "1.0", &zip_yap(&[("metin.txt", "turkce"), ("yeni.txt", "y")]));
        let mut asamalar = vec![];
        kur_akisi(&o.veri, &o.oyun, &y, &g, &AtomicBool::new(false), &mut |i| {
            assert_eq!(i.yama_id, "y");
            asamalar.push(i.asama);
        })
        .unwrap();
        asamalar.dedup();
        use KurulumAsamasi::*;
        assert_eq!(asamalar, [Indiriliyor, Dogrulaniyor, Yedekleniyor, Kopyalaniyor, Bitti]);
        assert_eq!(o.oku("metin.txt"), "turkce");
        assert_eq!(o.kur(&y, &g).unwrap_err().kod, "zaten_kurulu");
        kaldir_akisi(&o.veri, "steam:1", "y", None).unwrap();
        assert_eq!(o.oku("metin.txt"), "english");
        assert!(!o.kayit_var());
        assert_eq!(kaldir_akisi(&o.veri, "steam:1", "y", None).unwrap_err().kod, "kayit_yok");
    }

    #[test]
    fn indirirken_iptal_oyuna_dokunmaz_ve_gunluge_yazilir() {
        let o = Ortam::yeni();
        let (y, g) = yama(&o, "1.0", &zip_yap(&[("metin.txt", "turkce")]));
        let e = kur_akisi(&o.veri, &o.oyun, &y, &g, &AtomicBool::new(true), &mut |_| {}).unwrap_err();
        assert_eq!(e.kod, "iptal");
        assert_eq!(o.oku("metin.txt"), "english");
        assert!(!o.kayit_var());
        assert!(gunluk_oku(&o.veri).iter().any(|g| g.olay == "iptal"));
    }

    #[test]
    fn guncelle_eskisini_kaldirip_yenisini_kurar() {
        let o = Ortam::yeni();
        let (y1, g1) = yama(&o, "1.0", &zip_yap(&[("metin.txt", "bir"), ("eski.txt", "e")]));
        o.kur(&y1, &g1).unwrap();
        let (y2, g2) = yama(&o, "2.0", &zip_yap(&[("metin.txt", "iki")]));
        o.kur(&y2, &g2).unwrap();
        assert_eq!(o.oku("metin.txt"), "iki");
        assert_eq!(o.oku("eski.txt"), "");
        kaldir_akisi(&o.veri, "steam:1", "y", None).unwrap();
        assert_eq!(o.oku("metin.txt"), "english");
    }

    #[test]
    fn guncellemede_bozuk_arsiv_eski_yamayi_birakir() {
        let o = Ortam::yeni();
        let (y1, g1) = yama(&o, "1.0", &zip_yap(&[("metin.txt", "bir")]));
        o.kur(&y1, &g1).unwrap();
        let (y2, g2) = yama(&o, "2.0", &zip_yap(&[("../disari.txt", "x")]));
        assert_eq!(o.kur(&y2, &g2).unwrap_err().kod, "zip_guvensiz");
        assert_eq!(o.oku("metin.txt"), "bir");
        assert!(o.kayit_var());
    }

    #[test]
    fn bozulmus_kurulumu_temizlemek_guncellenmis_dosyaya_dokunmaz() {
        let o = Ortam::yeni();
        o.yaz("iki.txt", "two");
        let (y, g) = yama(&o, "1.0", &zip_yap(&[("metin.txt", "turkce"), ("iki.txt", "iki")]));
        o.kur(&y, &g).unwrap();
        o.yaz("metin.txt", "english v2"); // oyun güncellendi
        let r = kaldir_akisi(&o.veri, "steam:1", "y", None).unwrap();
        assert_eq!(r.dokunulmayan, ["metin.txt"]);
        assert_eq!(o.oku("metin.txt"), "english v2");
        assert_eq!(o.oku("iki.txt"), "two");
        assert!(!o.kayit_var());
    }

    #[test]
    fn yeniden_kur_yeni_oyun_dosyasini_yedekler() {
        let o = Ortam::yeni();
        let (y, g) = yama(&o, "1.0", &zip_yap(&[("metin.txt", "turkce")]));
        o.kur(&y, &g).unwrap();
        o.yaz("metin.txt", "english v2");
        o.kur(&y, &g).unwrap();
        assert_eq!(o.oku("metin.txt"), "turkce");
        kaldir_akisi(&o.veri, "steam:1", "y", None).unwrap();
        assert_eq!(o.oku("metin.txt"), "english v2");
    }

    /// K8: Steam kütüphanesi taşınınca kayıt eski klasörü gösterir; kaldırma yeni klasörde güvenle çalışır.
    #[test]
    fn tasinan_oyunda_kaldirma_yeni_klasorde_calisir() {
        let mut o = Ortam::yeni();
        o.yaz("iki.txt", "two");
        let (y, g) = yama(&o, "1.0", &zip_yap(&[("metin.txt", "turkce"), ("iki.txt", "iki"), ("yeni.txt", "y")]));
        o.kur(&y, &g).unwrap();
        let yeni = o.t.path().join("tasindi");
        fs::rename(&o.oyun.klasor, &yeni).unwrap();
        fs::write(yeni.join("iki.txt"), "two v2").unwrap(); // taşındıktan sonra güncellenmiş dosya

        let e = kaldir_akisi(&o.veri, "steam:1", "y", None).unwrap_err();
        assert_eq!(e.kod, "oyun_klasoru_yok");
        assert!(o.kayit_var(), "klasör bulunamayınca kayıt ve yedek korunur");

        let r = kaldir_akisi(&o.veri, "steam:1", "y", Some(&yeni)).unwrap();
        assert_eq!(r.dokunulmayan, ["iki.txt"]);
        assert_eq!(fs::read_to_string(yeni.join("metin.txt")).unwrap(), "english");
        assert_eq!(fs::read_to_string(yeni.join("iki.txt")).unwrap(), "two v2");
        assert!(!yeni.join("yeni.txt").exists());
        assert!(!o.kayit_var());

        // taşınan oyuna yeniden kurulum da artık engellenmez
        o.oyun.klasor = yeni.to_string_lossy().into();
        o.kur(&y, &g).unwrap();
    }

    /// Elle eklenen oyunun kimliği başka bir oyuna verilmiş olabilir: kayıt oraya taşınmaz.
    #[test]
    fn elle_oyunda_tasima_yapilmaz() {
        let mut o = Ortam::yeni();
        o.oyun.kimlik = "elle:1".into();
        o.oyun.magaza = Magaza::Elle;
        let (y, g) = yama(&o, "1.0", &zip_yap(&[("metin.txt", "turkce")]));
        o.kur(&y, &g).unwrap();
        let baska = o.t.path().join("baska");
        fs::rename(&o.oyun.klasor, o.t.path().join("silindi")).unwrap();
        fs::create_dir_all(&baska).unwrap();
        assert_eq!(kaldir_akisi(&o.veri, "elle:1", "y", Some(&baska)).unwrap_err().kod, "oyun_klasoru_yok");
    }

    #[test]
    fn tek_seferde_tek_islem() {
        let k = IslemKilidi::default();
        k.iptal_et(); // boştayken etkisiz
        let a = k.al().unwrap();
        assert_eq!(k.al().err().unwrap().kod, "islem_suruyor");
        k.iptal_et();
        assert!(a.iptal.load(Ordering::Relaxed));
        drop(a);
        assert!(!k.al().unwrap().iptal.load(Ordering::Relaxed));
    }

    #[cfg(windows)]
    #[test]
    fn ikinci_program_kopyasi_ayni_anda_islem_yapamaz() {
        let t = tempfile::tempdir().unwrap();
        let tutulan = surec_kilidi_al(t.path()).unwrap();
        assert_eq!(surec_kilidi_al(t.path()).unwrap_err().kod, "islem_suruyor");
        drop(tutulan);
        assert!(surec_kilidi_al(t.path()).is_ok());
    }

    /// Uçtan uca: gerçek katalog + gerçek GitHub release üzerinden Mafia II DE yamasını indir, kur, kaldır.
    #[test]
    #[ignore = "ağ gerekir"]
    fn gercek_mafia_ii_yamasi_indir_kur_kaldir() {
        use crate::katalog::dogrulama::dogrula;
        use super::super::indir::UreqGetirici;
        use std::io::Read as _;

        // Gerçek katalogdan yamayı bul.
        let katalog_yolu = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../katalog/katalog.json");
        let metin = fs::read_to_string(&katalog_yolu).unwrap();
        let dogrulanmis = dogrula(&metin).expect("katalog doğrulanamadı");
        let yama = dogrulanmis
            .katalog
            .yamalar
            .iter()
            .find(|y| y.id == "mafia-ii-definitive-edition--oyun-ceviri")
            .expect("Mafia II DE yaması katalogda yok");

        // Sahte oyun klasörü: kontrol dosyası + orijinal text_default.sds.
        let t = tempfile::tempdir().unwrap();
        let veri = t.path().join("veri");
        let oyun_klasoru = t.path().join("oyun");
        fs::create_dir_all(oyun_klasoru.join("pc/sds/text")).unwrap();
        fs::write(oyun_klasoru.join("pc/Mafia II Definitive Edition.exe"), b"sahte-exe").unwrap();
        let orijinal = "orijinal icerik".to_string();
        fs::write(oyun_klasoru.join("pc/sds/text/text_default.sds"), &orijinal).unwrap();

        let oyun = YukluOyun {
            kimlik: "steam:1030830".into(), magaza: Magaza::Steam, ad: "Mafia II DE".into(),
            klasor: oyun_klasoru.to_string_lossy().into(), steam_appid: Some(1030830),
            build_id: None, epic_id: None, gog_id: None, exe_adlari: vec![],
        };

        // Kur: gerçek ağdan indir (GitHub release → imzalı yönlendirme zinciri dahil).
        kur_akisi(&veri, &oyun, yama, &UreqGetirici, &AtomicBool::new(false), &mut |_| {}).unwrap();

        // Yerel paketle kopyasıyla karşılaştır: her dosya birebir gelmiş olmalı.
        let yerel_zip = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../paketler/mafia-ii-definitive-edition-turkce-yama-v1.0.zip");
        let mut arsiv = zip::ZipArchive::new(fs::File::open(&yerel_zip).unwrap()).unwrap();
        assert_eq!(arsiv.len(), 14);
        for i in 0..arsiv.len() {
            let mut girdi = arsiv.by_index(i).unwrap();
            let ad = girdi.name().to_string();
            let mut beklenen = Vec::new();
            girdi.read_to_end(&mut beklenen).unwrap();
            let gelen = fs::read(oyun_klasoru.join(&ad)).unwrap_or_else(|e| panic!("{ad} kurulmadı: {e}"));
            assert_eq!(gelen, beklenen, "{ad} içeriği yerel paketle aynı değil");
        }

        // Kaldır: orijinal içerik geri gelmeli, yamanın ekledikleri silinmeli.
        kaldir_akisi(&veri, "steam:1030830", &yama.id, None).unwrap();
        assert_eq!(
            fs::read_to_string(oyun_klasoru.join("pc/sds/text/text_default.sds")).unwrap(),
            orijinal
        );
        assert!(!oyun_klasoru.join("EDIT/maps/loading/start.dds").exists());
        assert!(!oyun_klasoru.join("pc/Mafia2Launcher/Launcher.exe").exists());
        assert_eq!(fs::read(oyun_klasoru.join("pc/Mafia II Definitive Edition.exe")).unwrap(), b"sahte-exe");
    }

    /// Uçtan uca #1 (6f-2): Lies of P — direct türü makine çeviri yaması.
    /// Gerçek katalog + gerçek ağ (cdn.makineceviri.org) + sahte oyun klasörü.
    /// Direct türde adım listesi boş: paket tamamen zip planıyla yazılır;
    /// bu test makine.rs'in böyle bir paketi doğru kurguladığını da doğrular.
    #[test]
    #[ignore = "ağ gerekir"]
    fn gercek_lies_of_p_yamasi_indir_kur_kaldir() {
        use crate::katalog::dogrulama::dogrula;
        use super::super::indir::UreqGetirici;

        // Gerçek katalogdan yamayı bul.
        let katalog_yolu = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../katalog/katalog.json");
        let metin = fs::read_to_string(&katalog_yolu).unwrap();
        let dogrulanmis = dogrula(&metin).expect("katalog doğrulanamadı");
        let yama = dogrulanmis
            .katalog
            .yamalar
            .iter()
            .find(|y| y.id == "lies-of-p--makine-ceviri")
            .expect("Lies of P makine çeviri yaması katalogda yok");

        // Sahte oyun klasörü: boş. Direct tür yalnız dosya ekler, bir şeyin üzerine yazmaz.
        let t = tempfile::tempdir().unwrap();
        let veri = t.path().join("veri");
        let oyun_klasoru = t.path().join("oyun");
        fs::create_dir_all(&oyun_klasoru).unwrap();

        let oyun = YukluOyun {
            kimlik: "steam:1627720".into(), magaza: Magaza::Steam, ad: "Lies of P".into(),
            klasor: oyun_klasoru.to_string_lossy().into(), steam_appid: Some(1627720),
            build_id: None, epic_id: None, gog_id: None, exe_adlari: vec![],
        };

        // Kur: gerçek ağdan indir (CDN).
        kur_akisi(&veri, &oyun, yama, &UreqGetirici, &AtomicBool::new(false), &mut |_| {}).unwrap();

        // .makine indirme dosyası sha önbelleği olarak indirilenler/'de kalmalı.
        let dosya = yama.kurulum.as_ref().and_then(|k| k.dosya.as_ref()).expect("dosya bloğu yok");
        let inen = indirilenler(&veri).join(format!("{}.makine", dosya.sha256));
        assert!(inen.exists(), ".makine indirme dosyası önbellek olarak bırakılmamış");

        // İndirilen paketi kendi kodumuzla çöz, referans al: her dosya birebir kurulmuş olmalı.
        let referans = t.path().join("referans");
        fs::create_dir_all(&referans).unwrap();
        let mkpk = fs::read(&inen).unwrap();
        let anahtar = if mkpk.get(4) == Some(&1) { Some(makine::gercek_anahtar().unwrap()) } else { None };
        let ham = makine::mkpk_coz(&mkpk, anahtar.as_ref()).unwrap();
        let tar_bayt = makine::zstd_coze(&ham).unwrap();
        assert!(makine::tar_ac(&tar_bayt, &referans).unwrap() >= 1);

        // Paketin bilinen içeriği: LiesofP/Content/Paks/TR_P.pak.
        let beklenen_yol = Path::new("LiesofP").join("Content").join("Paks").join("TR_P.pak");
        let kurulan = fs::read(oyun_klasoru.join(&beklenen_yol)).expect("TR_P.pak kurulmadı");
        assert_eq!(kurulan, fs::read(referans.join(&beklenen_yol)).unwrap(), "TR_P.pak pakettekiyle aynı değil");

        // Referanstaki tüm dosyalar oyun klasöründe birebir bulunmalı.
        fn topla(dizin: &Path, kok: &Path, cikti: &mut Vec<PathBuf>) {
            for girdi in fs::read_dir(dizin).unwrap() {
                let p = girdi.unwrap().path();
                if p.is_dir() {
                    topla(&p, kok, cikti);
                } else {
                    cikti.push(p.strip_prefix(kok).unwrap().to_path_buf());
                }
            }
        }
        let mut referanstakiler = Vec::new();
        topla(&referans, &referans, &mut referanstakiler);
        let mut kurulanlar = Vec::new();
        topla(&oyun_klasoru, &oyun_klasoru, &mut kurulanlar);
        referanstakiler.sort();
        kurulanlar.sort();
        assert_eq!(kurulanlar, referanstakiler, "kurulan dosya listesi paketle aynı değil");

        // Geçici hazırlık kalıntıları temizlenmiş olmalı: kok klasörü ve Stored zip silinir.
        let gecici = indirilenler(&veri).join("_gecici");
        assert!(!gecici.join("makine_lies-of-p--makine-ceviri").exists(), "geçici kok klasörü silinmemiş");
        assert!(!gecici.join("makine_lies-of-p--makine-ceviri.zip").exists(), "geçici zip silinmemiş");

        // Kaldır: oyun klasörü yeniden boş olmalı (direct tür yalnız dosya ekledi).
        kaldir_akisi(&veri, "steam:1627720", &yama.id, None).unwrap();
        let mut kalan = Vec::new();
        topla(&oyun_klasoru, &oyun_klasoru, &mut kalan);
        assert!(kalan.is_empty(), "kaldırmadan sonra dosya kaldı: {kalan:?}");
    }

    /// Uçtan uca #2 (6f-3): Sekiro — script+copy türü makine çeviri yaması.
    /// Gerçek katalog + gerçek ağ (cdn.makineceviri.org) + sahte oyun klasörü.
    /// Katalogda 3 adım var: copy dinput8.dll, copy modengine.ini, copyDir mods.
    /// Bu test adımların üçünü de uçtan uca doğrular: kurulum sonrası yazılmaları,
    /// kaldırma sonrası geri alınmaları, sha önbelleğinin korunması ve _gecici temizliği.
    #[test]
    #[ignore = "ağ gerekir"]
    fn gercek_sekiro_yamasi_indir_kur_kaldir() {
        use crate::katalog::dogrulama::dogrula;
        use super::super::indir::UreqGetirici;

        // Gerçek katalogdan yamayı bul.
        let katalog_yolu = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../katalog/katalog.json");
        let metin = fs::read_to_string(&katalog_yolu).unwrap();
        let dogrulanmis = dogrula(&metin).expect("katalog doğrulanamadı");
        let yama = dogrulanmis
            .katalog
            .yamalar
            .iter()
            .find(|y| y.id == "sekiro-shadows-die-twice--makine-ceviri")
            .expect("Sekiro makine çeviri yaması katalogda yok");

        // Sahte oyun klasörü: boş. Script+copy türü yalnız dosya ekler.
        let t = tempfile::tempdir().unwrap();
        let veri = t.path().join("veri");
        let oyun_klasoru = t.path().join("oyun");
        fs::create_dir_all(&oyun_klasoru).unwrap();

        let oyun = YukluOyun {
            kimlik: "steam:814380".into(), magaza: Magaza::Steam, ad: "Sekiro".into(),
            klasor: oyun_klasoru.to_string_lossy().into(), steam_appid: Some(814380),
            build_id: None, epic_id: None, gog_id: None, exe_adlari: vec![],
        };

        // Kur: gerçek ağdan indir (CDN).
        kur_akisi(&veri, &oyun, yama, &UreqGetirici, &AtomicBool::new(false), &mut |_| {}).unwrap();

        // .makine indirme dosyası sha önbelleği olarak indirilenler/'de kalmalı.
        let dosya = yama.kurulum.as_ref().and_then(|k| k.dosya.as_ref()).expect("dosya bloğu yok");
        let inen = indirilenler(&veri).join(format!("{}.makine", dosya.sha256));
        assert!(inen.exists(), ".makine indirme dosyası önbellek olarak bırakılmamış");

        // İndirilen paketi kendi kodumuzla çöz, referans al: her dosya birebir kurulmuş olmalı.
        let referans = t.path().join("referans");
        fs::create_dir_all(&referans).unwrap();
        let mkpk = fs::read(&inen).unwrap();
        let anahtar = if mkpk.get(4) == Some(&1) { Some(makine::gercek_anahtar().unwrap()) } else { None };
        let ham = makine::mkpk_coz(&mkpk, anahtar.as_ref()).unwrap();
        let tar_bayt = makine::zstd_coze(&ham).unwrap();
        assert!(makine::tar_ac(&tar_bayt, &referans).unwrap() >= 1);

        // Katalogdaki üç adımın hedefleri: dinput8.dll, modengine.ini ve mods/ (içeriğiyle).
        for ad in ["dinput8.dll", "modengine.ini"] {
            let kurulan = fs::read(oyun_klasoru.join(ad)).unwrap_or_else(|e| panic!("{ad} kurulmadı: {e}"));
            assert_eq!(kurulan, fs::read(referans.join(ad)).unwrap(), "{ad} pakettekiyle aynı değil");
        }
        let mods = oyun_klasoru.join("mods");
        assert!(mods.is_dir(), "mods/ klasörü kurulmamış");

        // Referanstaki tüm dosyalar (mods/ içeriği dahil) oyun klasöründe birebir bulunmalı.
        fn topla(dizin: &Path, kok: &Path, cikti: &mut Vec<PathBuf>) {
            for girdi in fs::read_dir(dizin).unwrap() {
                let p = girdi.unwrap().path();
                if p.is_dir() {
                    topla(&p, kok, cikti);
                } else {
                    cikti.push(p.strip_prefix(kok).unwrap().to_path_buf());
                }
            }
        }
        let mut referanstakiler = Vec::new();
        topla(&referans, &referans, &mut referanstakiler);
        let mut kurulanlar = Vec::new();
        topla(&oyun_klasoru, &oyun_klasoru, &mut kurulanlar);
        referanstakiler.sort();
        kurulanlar.sort();
        assert_eq!(kurulanlar, referanstakiler, "kurulan dosya listesi paketle aynı değil");

        // Geçici hazırlık kalıntıları temizlenmiş olmalı: kok klasörü ve Stored zip silinir.
        let gecici = indirilenler(&veri).join("_gecici");
        assert!(!gecici.join("makine_sekiro-shadows-die-twice--makine-ceviri").exists(), "geçici kok klasörü silinmemiş");
        assert!(!gecici.join("makine_sekiro-shadows-die-twice--makine-ceviri.zip").exists(), "geçici zip silinmemiş");

        // Kaldır: oyun klasörü yeniden boş olmalı (script+copy türü yalnız dosya ekledi).
        kaldir_akisi(&veri, "steam:814380", &yama.id, None).unwrap();
        let mut kalan = Vec::new();
        topla(&oyun_klasoru, &oyun_klasoru, &mut kalan);
        assert!(kalan.is_empty(), "kaldırmadan sonra dosya kaldı: {kalan:?}");

        // sha önbelleği kaldırma sonrası da korunmalı.
        assert!(inen.exists(), ".makine indirme dosyası kaldırmadan sonra silinmiş");
    }

    /// Uçtan uca #3 (6f-4): Kena — overlay türü makine çeviri yaması.
    /// Gerçek katalog + gerçek ağ (cdn.makineceviri.org) + sahte oyun klasörü.
    /// Overlay türünde adım listesi boş: paket tamamen zip planıyla yazılır
    /// (makine.rs adimlari_calistir 'overlay' => {} — dosyalar zaten kurulmuş olur).
    /// Bu test böyle bir paketi uçtan uca doğrular: kurulum sonrası birebir yazılmalar,
    /// kaldırma sonrası geri alınmalar, sha önbelleğinin korunması ve _gecici temizliği.
    #[test]
    #[ignore = "ağ gerekir"]
    fn gercek_kena_yamasi_indir_kur_kaldir() {
        use crate::katalog::dogrulama::dogrula;
        use super::super::indir::UreqGetirici;

        // Gerçek katalogdan yamayı bul.
        let katalog_yolu = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../katalog/katalog.json");
        let metin = fs::read_to_string(&katalog_yolu).unwrap();
        let dogrulanmis = dogrula(&metin).expect("katalog doğrulanamadı");
        let yama = dogrulanmis
            .katalog
            .yamalar
            .iter()
            .find(|y| y.id == "kena-bridge-of-spirits--makine-ceviri")
            .expect("Kena makine çeviri yaması katalogda yok");
        // Overlay türü doğrulaması: adım listesi boş olmalı.
        let makine = yama.kurulum.as_ref().and_then(|k| k.makine.as_ref()).expect("makine bloğu yok");
        assert_eq!(makine.tur, "overlay", "Kena kaydı overlay türünde değil");
        assert!(makine.adimlar.is_empty(), "overlay kaydında adım listesi boş değil");

        // Sahte oyun klasörü: boş. Overlay türü yalnız dosya ekler.
        let t = tempfile::tempdir().unwrap();
        let veri = t.path().join("veri");
        let oyun_klasoru = t.path().join("oyun");
        fs::create_dir_all(&oyun_klasoru).unwrap();

        let oyun = YukluOyun {
            kimlik: "steam:1954200".into(), magaza: Magaza::Steam, ad: "Kena".into(),
            klasor: oyun_klasoru.to_string_lossy().into(), steam_appid: Some(1954200),
            build_id: None, epic_id: None, gog_id: None, exe_adlari: vec![],
        };

        // Kur: gerçek ağdan indir (CDN).
        kur_akisi(&veri, &oyun, yama, &UreqGetirici, &AtomicBool::new(false), &mut |_| {}).unwrap();

        // .makine indirme dosyası sha önbelleği olarak indirilenler/'de kalmalı.
        let dosya = yama.kurulum.as_ref().and_then(|k| k.dosya.as_ref()).expect("dosya bloğu yok");
        let inen = indirilenler(&veri).join(format!("{}.makine", dosya.sha256));
        assert!(inen.exists(), ".makine indirme dosyası önbellek olarak bırakılmamış");

        // İndirilen paketi kendi kodumuzla çöz, referans al: her dosya birebir kurulmuş olmalı.
        let referans = t.path().join("referans");
        fs::create_dir_all(&referans).unwrap();
        let mkpk = fs::read(&inen).unwrap();
        let anahtar = if mkpk.get(4) == Some(&1) { Some(makine::gercek_anahtar().unwrap()) } else { None };
        let ham = makine::mkpk_coz(&mkpk, anahtar.as_ref()).unwrap();
        let tar_bayt = makine::zstd_coze(&ham).unwrap();
        assert!(makine::tar_ac(&tar_bayt, &referans).unwrap() >= 1);

        // Referanstaki tüm dosyalar oyun klasöründe birebir bulunmalı.
        fn topla(dizin: &Path, kok: &Path, cikti: &mut Vec<PathBuf>) {
            for girdi in fs::read_dir(dizin).unwrap() {
                let p = girdi.unwrap().path();
                if p.is_dir() {
                    topla(&p, kok, cikti);
                } else {
                    cikti.push(p.strip_prefix(kok).unwrap().to_path_buf());
                }
            }
        }
        let mut referanstakiler = Vec::new();
        topla(&referans, &referans, &mut referanstakiler);
        assert!(!referanstakiler.is_empty(), "paket boş çıktı — çözümüm hatası olabilir");
        let mut kurulanlar = Vec::new();
        topla(&oyun_klasoru, &oyun_klasoru, &mut kurulanlar);
        referanstakiler.sort();
        kurulanlar.sort();
        assert_eq!(kurulanlar, referanstakiler, "kurulan dosya listesi paketle aynı değil");

        // Geçici hazırlık kalıntıları temizlenmiş olmalı: kok klasörü ve Stored zip silinir.
        let gecici = indirilenler(&veri).join("_gecici");
        assert!(!gecici.join("makine_kena-bridge-of-spirits--makine-ceviri").exists(), "geçici kok klasörü silinmemiş");
        assert!(!gecici.join("makine_kena-bridge-of-spirits--makine-ceviri.zip").exists(), "geçici zip silinmemiş");

        // Kaldır: oyun klasörü yeniden boş olmalı (overlay türü yalnız dosya ekledi).
        kaldir_akisi(&veri, "steam:1954200", &yama.id, None).unwrap();
        let mut kalan = Vec::new();
        topla(&oyun_klasoru, &oyun_klasoru, &mut kalan);
        assert!(kalan.is_empty(), "kaldırmadan sonra dosya kaldı: {kalan:?}");

        // sha önbelleği kaldırma sonrası da korunmalı.
        assert!(inen.exists(), ".makine indirme dosyası kaldırmadan sonra silinmiş");
    }
}
