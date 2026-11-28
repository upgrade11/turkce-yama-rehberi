//! YALNIZ GELİŞTİRME (debug) derlemesi: bu bilgisayardaki bir zip'i kurmayı dener. `lib.rs` bu modülü
//! `cfg(debug_assertions)` ile ekler; yayın derlemesinde bu kod hiç yoktur.
//!
//! `TURKCE_YAMA_DENEME` ortam değişkeni yerel bir ayar dosyasını gösterir. Kataloğa yalnızca bellekte bir
//! "Yerel deneme" kartı eklenir; adres izinli alandaki bir adrestir ve içeriği ağ yerine diskten verilir.
//! İzinli alan listesi değişmez; boyut, sha256, zip planı, yedek, doğrulama ve kaldırma gerçek koddur.
//! Arayüz yine yalnızca kimlik gönderir.
use crate::kurulum::indir::{Getirici, IndirHata, UreqGetirici, Yanit, IZINLI_ALANLAR};
use crate::tipler::*;
use serde::Deserialize;
use std::fs::File;
use std::io::{Seek, SeekFrom};
use std::path::{Path, PathBuf};

pub const AYAR: &str = "TURKCE_YAMA_DENEME";
const EKIP_ID: &str = "yerel-deneme";

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Deneme {
    pub oyun_id: String,
    pub zip: PathBuf,
    pub sha256: String,
    pub boyut: u64,
    pub kontrol_dosyasi: String,
    #[serde(default)]
    pub izinli_uzantilar: Vec<String>,
    #[serde(default)]
    pub notlar: Vec<String>,
}

fn dosyadan(yol: &Path) -> Result<Deneme, String> {
    let metin = std::fs::read_to_string(yol).map_err(|e| e.to_string())?;
    serde_json::from_str(metin.trim_start_matches('\u{feff}')).map_err(|e| e.to_string())
}

fn ortamdan() -> Option<Deneme> {
    let yol = PathBuf::from(std::env::var_os(AYAR)?);
    dosyadan(&yol).map_err(|e| log::warn!("deneme ayarı okunamadı ({}): {e}", yol.display())).ok()
}

fn adres(d: &Deneme) -> String {
    format!("https://{}/yerel-deneme/{}.zip", IZINLI_ALANLAR[0], d.sha256)
}

fn ekle(katalog: &mut Katalog, d: &Deneme) {
    if !katalog.oyunlar.iter().any(|o| o.id == d.oyun_id) {
        log::warn!("deneme: katalogda '{}' oyunu yok", d.oyun_id);
        return;
    }
    katalog.ekipler.push(Ekip {
        id: EKIP_ID.into(),
        ad: "Yerel deneme (yalnız bu bilgisayar)".into(),
        site: Some("https://example.com".into()),
        discord: None,
        iletisim: None,
        izin_durumu: IzinDurumu::IzinVerdi,
        not: None,
    });
    katalog.yamalar.push(Yama {
        id: format!("{}--{EKIP_ID}", d.oyun_id),
        oyun_id: d.oyun_id.clone(),
        ekip_id: EKIP_ID.into(),
        ucret: Ucret::Ucretsiz,
        fiyat_notu: None,
        yontem: Yontem::Elle,
        oyun_surumu: None,
        steam_build_id: None,
        yama_surumu: Some("deneme".into()),
        link: "https://example.com".into(),
        guncelleme_tarihi: None,
        son_kontrol_tarihi: "2026-11-28".into(),
        uyarilar: None,
        kurulum: Some(Kurulum {
            tur: KurulumTuru::Zip,
            izin_tarihi: "2026-11-28".into(),
            dosya: Some(KurulumDosyasi { url: adres(d), sha256: d.sha256.clone(), boyut: d.boyut }),
            hedef: Some(KurulumHedefi {
                kok: "oyun_klasoru".into(),
                alt_klasor: None,
                kontrol_dosyasi: d.kontrol_dosyasi.clone(),
                zip_ic_kok: None,
            }),
            izinli_uzantilar: Some(d.izinli_uzantilar.clone()),
            notlar: Some(d.notlar.clone()),
        }),
    });
}

/// Deneme ayarı varsa kataloğa deneme kartını ekler.
pub fn uygula(katalog: &mut Katalog) {
    if let Some(d) = ortamdan() {
        ekle(katalog, &d);
    }
}

/// Deneme adresini diskteki zip'ten, diğer her adresi gerçek ağdan verir.
pub struct DenemeGetirici(Option<Deneme>);

pub fn getirici() -> DenemeGetirici {
    DenemeGetirici(ortamdan())
}

impl Getirici for DenemeGetirici {
    fn al(&self, url: &str, baslangic: u64) -> Result<Yanit, IndirHata> {
        let Some(d) = self.0.as_ref().filter(|d| adres(d) == url) else { return UreqGetirici.al(url, baslangic) };
        let disk = |e: std::io::Error| IndirHata::Disk(e.to_string());
        let mut f = File::open(&d.zip).map_err(disk)?;
        let uzunluk = f.metadata().map_err(disk)?.len().saturating_sub(baslangic);
        f.seek(SeekFrom::Start(baslangic)).map_err(disk)?;
        let durum = if baslangic > 0 { 206 } else { 200 };
        Ok(Yanit::Icerik { durum, uzunluk: Some(uzunluk), okuyucu: Box::new(f) })
    }
}

#[cfg(test)]
mod testler {
    use super::*;
    use crate::eslestirme::{baslangic_durumu, eslestir};
    use crate::kurulum::akis::{kaldir_akisi, kur_akisi};
    use crate::kurulum::indir::sha256_dosya;
    use std::fs;
    use std::io::Write;
    use std::sync::atomic::AtomicBool;

    const DOSYALAR: [&str; 3] = ["dinput8.dll", "yama.asi", "yama.font"];

    struct Ortam {
        _t: tempfile::TempDir,
        veri: PathBuf,
        oyun: PathBuf,
        ayar: Deneme,
    }

    fn ortam() -> Ortam {
        let t = tempfile::tempdir().unwrap();
        let (veri, oyun, zip) = (t.path().join("veri"), t.path().join("oyun"), t.path().join("d.zip"));
        fs::create_dir_all(&oyun).unwrap();
        fs::write(oyun.join("RDR2.exe"), "oyun").unwrap();
        fs::write(oyun.join("dinput8.dll"), "eski yukleyici").unwrap();
        let mut z = zip::ZipWriter::new(File::create(&zip).unwrap());
        for ad in DOSYALAR {
            z.start_file(ad, zip::write::SimpleFileOptions::default()).unwrap();
            z.write_all(b"yeni").unwrap();
        }
        z.finish().unwrap();
        // Ayar dosyadan, BOM'lu JSON olarak da okunur.
        let json = serde_json::json!({
            "oyun_id": "red-dead-redemption-2", "zip": zip, "sha256": sha256_dosya(&zip).unwrap(),
            "boyut": fs::metadata(&zip).unwrap().len(), "kontrol_dosyasi": "RDR2.exe",
            "izinli_uzantilar": [".dll", ".asi"],
        });
        let ayar_yolu = t.path().join("deneme.json");
        fs::write(&ayar_yolu, format!("\u{feff}{json}")).unwrap();
        let ayar = dosyadan(&ayar_yolu).unwrap();
        Ortam { _t: t, veri, oyun, ayar }
    }

    fn kur(o: &Ortam, d: &Deneme) -> Result<(), crate::hata::UygulamaHatasi> {
        let mut katalog = crate::katalog::dogrulama::dogrula(crate::katalog::GOMULU).unwrap().katalog;
        ekle(&mut katalog, d);
        let yuklu = YukluOyun {
            kimlik: "steam:1174180".into(), magaza: Magaza::Steam, ad: "RDR2".into(),
            klasor: o.oyun.to_string_lossy().into(), steam_appid: Some(1174180), build_id: None,
            epic_id: None, gog_id: None, exe_adlari: vec![],
        };
        let e = eslestir(std::slice::from_ref(&yuklu), &katalog);
        let kart = e[0].kartlar.iter().find(|k| k.ekip.id == EKIP_ID).expect("deneme kartı yok");
        assert_eq!(baslangic_durumu(&kart.ekip, &kart.yama), KurulumDurumu::Kurulabilir);
        let g = DenemeGetirici(Some(d.clone()));
        kur_akisi(&o.veri, &yuklu, &kart.ekip, &kart.yama, &g, &AtomicBool::new(false), &mut |_| {})
    }

    fn oku(o: &Ortam, ad: &str) -> Option<String> {
        fs::read_to_string(o.oyun.join(ad)).ok()
    }

    #[test]
    fn yerel_zip_gercek_akisla_kurulur_ve_kaldirilir() {
        let o = ortam();
        kur(&o, &o.ayar).unwrap();
        for ad in DOSYALAR {
            assert_eq!(oku(&o, ad).as_deref(), Some("yeni"), "{ad}");
        }
        kaldir_akisi(&o.veri, "steam:1174180", "red-dead-redemption-2--yerel-deneme", None).unwrap();
        assert_eq!(oku(&o, "dinput8.dll").as_deref(), Some("eski yukleyici"));
        assert_eq!(oku(&o, "yama.asi"), None);
        assert_eq!(oku(&o, "yama.font"), None);
    }

    #[test]
    fn gercek_denetimler_gevsemez() {
        let o = ortam();
        let mut d = o.ayar.clone();
        d.sha256 = "0".repeat(64);
        assert_eq!(kur(&o, &d).unwrap_err().kod, "dosya_bozuk");
        let mut d = o.ayar.clone();
        d.izinli_uzantilar = vec![".dll".into()]; // .asi izni yok
        assert_eq!(kur(&o, &d).unwrap_err().kod, "zip_guvensiz");
        assert_eq!(oku(&o, "dinput8.dll").as_deref(), Some("eski yukleyici"));
        assert_eq!(oku(&o, "yama.asi"), None);
    }
}
