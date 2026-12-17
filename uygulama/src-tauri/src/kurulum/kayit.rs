//! Kurulum kayıtları. Gerçek kaynak: her yedek klasöründeki `kurulum.json`. `veri/kurulumlar.json` yalnızca
//! hızlı özet (önbellek): bozulur ya da silinirse yedek klasörlerinden yeniden üretilir; tek bozuk kayıt
//! diğerlerini kilitlemez. Yazımlar atomiktir (geçici dosya + fsync + yeniden adlandırma).
use serde::{Deserialize, Serialize};
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub const KAYIT_ADI: &str = "kurulum.json";
pub const OZET_ADI: &str = "kurulumlar.json";
pub const GUNLUK_ADI: &str = "kurulum_gunlugu.jsonl";
pub const TMP_UZANTISI: &str = ".tr-yama-tmp";
pub const PART_SAKLAMA_GUN: u64 = 7;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum KayitDurumu { Basladi, Tamam }

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DosyaTuru { Yeni, Degisti }

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DosyaDurumu { Bekliyor, Yaziliyor, Yazildi }

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct KayitDosya {
    /// Oyun klasörüne göre göreli, `/` ile.
    pub yol: String,
    pub tur: DosyaTuru,
    pub durum: DosyaDurumu,
    /// Kurulan dosyanın sha256'sı.
    pub sha256: String,
    pub boyut: u64,
    /// `Degisti` ise yedeklenen orijinalin sha256'sı.
    pub yedek_sha256: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct KurulumKaydi {
    pub surum: u32,
    pub oyun_kimlik: String,
    pub yama_id: String,
    pub yama_surumu: Option<String>,
    pub zip_sha256: String,
    pub tarih: String,
    pub build_id: Option<u64>,
    pub oyun_klasoru: String,
    pub durum: KayitDurumu,
    /// true: tüm yedekler alındı ve doğrulandı. false iken oyun dosyalarına hiç dokunulmamıştır.
    pub yedek_tamam: bool,
    /// "Kaydı temizle" başladı: geri alırken kurulandan farklı (güncellenmiş) dosyalara dokunulmaz.
    #[serde(default)]
    pub temizleme: bool,
    /// Kurulumun açtığı (önceden olmayan) klasörler; kaldırmada boşsa silinir.
    pub yeni_klasorler: Vec<String>,
    pub dosyalar: Vec<KayitDosya>,
    /// Makine (.makine) yamalarına özgü kayıt: silinenler, fontlar, Steam dili vb. Zip yamalarında yok.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub makine: Option<super::makine::MakineKayit>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Ozet {
    pub oyun_kimlik: String,
    pub yama_id: String,
    pub yama_surumu: Option<String>,
    pub durum: KayitDurumu,
    pub tarih: String,
}

#[derive(Debug, Serialize, Deserialize, Default)]
struct OzetDosyasi {
    surum: u32,
    kurulumlar: Vec<Ozet>,
}

/// Dosya/klasör adı olarak güvenli parça üretir (`steam:570` → `steam_570`).
pub fn guvenli_ad(s: &str) -> String {
    let t: String = s.chars().map(|c| if c.is_alphanumeric() || c == '-' || c == '_' { c } else { '_' }).collect();
    let t = t.trim_matches('.').to_string();
    if t.is_empty() { "_".into() } else { t.chars().take(80).collect() }
}

pub fn yedekler_koku(veri: &Path) -> PathBuf {
    veri.join("yedekler")
}
pub fn yedek_dizini(veri: &Path, oyun_kimlik: &str, yama_id: &str) -> PathBuf {
    yedekler_koku(veri).join(guvenli_ad(oyun_kimlik)).join(guvenli_ad(yama_id))
}
pub fn kayit_yolu(yedek: &Path) -> PathBuf {
    yedek.join(KAYIT_ADI)
}
pub fn yedek_dosyalari(yedek: &Path) -> PathBuf {
    yedek.join("dosyalar")
}
pub fn indirilenler(veri: &Path) -> PathBuf {
    veri.join("indirilenler")
}

/// Geçici dosyaya yaz, diske işle, yerine taşı: kesinti anında ya eski ya yeni içerik kalır.
pub fn atomik_yaz(yol: &Path, icerik: &[u8]) -> std::io::Result<()> {
    if let Some(p) = yol.parent() {
        fs::create_dir_all(p)?;
    }
    let tmp = yol.with_file_name(format!("{}.tmp", yol.file_name().and_then(|s| s.to_str()).unwrap_or("x")));
    {
        let mut f = File::create(&tmp)?;
        f.write_all(icerik)?;
        f.sync_all()?;
    }
    fs::rename(&tmp, yol)
}

pub const KILIT_ADI: &str = "islem.kilit";

/// Programın iki kopyası aynı anda kurmasın, biri diğerinin geçici dosyalarını silmesin. Dosya paylaşımsız
/// açılır (Windows); dönen dosya açık kaldıkça başka kopya (ya da aynı süreç) alamaz. `None`: başkası tutuyor.
pub fn surec_kilidi(veri: &Path) -> std::io::Result<Option<File>> {
    fs::create_dir_all(veri)?;
    let mut o = OpenOptions::new();
    o.read(true).write(true).create(true).truncate(false);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        o.share_mode(0);
    }
    match o.open(veri.join(KILIT_ADI)) {
        Ok(f) => Ok(Some(f)),
        Err(e) if e.raw_os_error() == Some(32) => Ok(None), // ERROR_SHARING_VIOLATION
        Err(e) => Err(e),
    }
}

pub fn kayit_yaz(yedek: &Path, k: &KurulumKaydi) -> std::io::Result<()> {
    let j = serde_json::to_vec_pretty(k).map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
    atomik_yaz(&kayit_yolu(yedek), &j)
}

pub fn kayit_oku(yedek: &Path) -> Result<KurulumKaydi, String> {
    let m = fs::read(kayit_yolu(yedek)).map_err(|e| e.to_string())?;
    serde_json::from_slice(&m).map_err(|e| e.to_string())
}

// ---- zaman ----
pub fn simdi_unix() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// Unix saniyesi → `YYYY-AA-GGTSS:DD:ssZ` (UTC).
pub fn iso(saniye: u64) -> String {
    let gun = (saniye / 86400) as i64;
    let sn = saniye % 86400;
    // Howard Hinnant "civil_from_days"
    let z = gun + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z", sn / 3600, sn % 3600 / 60, sn % 60)
}
pub fn simdi_iso() -> String {
    iso(simdi_unix())
}

// ---- listeleme ve özet önbelleği ----
fn ozet_of(k: &KurulumKaydi) -> Ozet {
    Ozet {
        oyun_kimlik: k.oyun_kimlik.clone(),
        yama_id: k.yama_id.clone(),
        yama_surumu: k.yama_surumu.clone(),
        durum: k.durum,
        tarih: k.tarih.clone(),
    }
}

pub struct Tarama {
    pub kayitlar: Vec<KurulumKaydi>,
    /// Okunamayan (bozuk) kayıt klasörleri; diğerlerini etkilemez.
    pub bozuklar: Vec<PathBuf>,
}

/// Yedek klasörlerini tarar (gerçek kaynak). `kurulum.json` olmayan klasör kayıt sayılmaz.
pub fn tara(veri: &Path) -> Tarama {
    let mut t = Tarama { kayitlar: vec![], bozuklar: vec![] };
    let Ok(oyunlar) = fs::read_dir(yedekler_koku(veri)) else { return t };
    for o in oyunlar.flatten() {
        let Ok(yamalar) = fs::read_dir(o.path()) else { continue };
        for y in yamalar.flatten() {
            let d = y.path();
            if !d.is_dir() || !kayit_yolu(&d).exists() {
                continue;
            }
            match kayit_oku(&d) {
                Ok(k) => t.kayitlar.push(k),
                Err(_) => t.bozuklar.push(d),
            }
        }
    }
    t.kayitlar.sort_by(|a, b| (&a.oyun_kimlik, &a.yama_id).cmp(&(&b.oyun_kimlik, &b.yama_id)));
    t
}

/// `kurulumlar.json` özetini taramadan yeniden yazar.
pub fn ozeti_yenile(veri: &Path) -> Vec<KurulumKaydi> {
    let t = tara(veri);
    let o = OzetDosyasi { surum: 1, kurulumlar: t.kayitlar.iter().map(ozet_of).collect() };
    if let Ok(j) = serde_json::to_vec_pretty(&o) {
        let _ = atomik_yaz(&veri.join(OZET_ADI), &j);
    }
    t.kayitlar
}

/// Özet dosyasından okur; yok/bozuk/tutarsızsa yedek klasörlerinden yeniden üretir.
pub fn ozet_oku(veri: &Path) -> Vec<Ozet> {
    let tarama: Vec<Ozet> = tara(veri).kayitlar.iter().map(ozet_of).collect();
    let dosyadan: Option<OzetDosyasi> =
        fs::read(veri.join(OZET_ADI)).ok().and_then(|b| serde_json::from_slice(&b).ok());
    match dosyadan {
        Some(d) if d.kurulumlar == tarama => d.kurulumlar,
        _ => {
            ozeti_yenile(veri);
            tarama
        }
    }
}

/// Bu oyunda kayıtlı kurulum (tamam ya da yarım).
pub fn oyun_kayitlari(veri: &Path, oyun_kimlik: &str) -> Vec<KurulumKaydi> {
    tara(veri).kayitlar.into_iter().filter(|k| k.oyun_kimlik == oyun_kimlik).collect()
}

// ---- günlük ----
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GunlukOlayi {
    pub tarih: String,
    /// "iptal", "hata", "yarim_kaldi", "geri_alindi", "kuruldu", "kaldirildi", "temizlik"
    pub olay: String,
    pub oyun_kimlik: String,
    pub yama_id: String,
    pub asama: Option<String>,
    pub sonuc: Option<String>,
}

impl GunlukOlayi {
    pub fn yeni(olay: &str, oyun_kimlik: &str, yama_id: &str, asama: Option<&str>, sonuc: Option<&str>) -> Self {
        Self {
            tarih: simdi_iso(),
            olay: olay.into(),
            oyun_kimlik: oyun_kimlik.into(),
            yama_id: yama_id.into(),
            asama: asama.map(Into::into),
            sonuc: sonuc.map(Into::into),
        }
    }
}

/// Yerel günlük (`kurulum_gunlugu.jsonl`); hiçbir yere gönderilmez. Yazılamazsa sessizce geçilir.
pub fn gunluge_yaz(veri: &Path, o: &GunlukOlayi) {
    let Ok(satir) = serde_json::to_string(o) else { return };
    let _ = fs::create_dir_all(veri);
    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(veri.join(GUNLUK_ADI)) {
        let _ = writeln!(f, "{satir}");
    }
}

pub fn gunluk_oku(veri: &Path) -> Vec<GunlukOlayi> {
    fs::read_to_string(veri.join(GUNLUK_ADI))
        .map(|s| s.lines().filter_map(|l| serde_json::from_str(l).ok()).collect())
        .unwrap_or_default()
}

// ---- açılış temizliği ----
#[derive(Debug, Default)]
pub struct TemizlikRaporu {
    /// Durumu `basladi` kalan (yarım) kurulumlar: kullanıcıya "Geri al" gösterilir.
    pub yarim: Vec<KurulumKaydi>,
    pub silinen_tmp: u32,
    pub silinen_part: u32,
    pub bozuk_kayit: Vec<PathBuf>,
}

fn rastgele_tmp_sil(dizin: &Path, sayac: &mut u32) {
    let Ok(l) = fs::read_dir(dizin) else { return };
    for e in l.flatten() {
        let ad = e.file_name().to_string_lossy().to_string();
        if ad.ends_with(".tmp") && fs::remove_file(e.path()).is_ok() {
            *sayac += 1;
        }
    }
}

/// Açılışta: kayıt özetini yeniden üretir, yarım kurulumları bulup günlüğe yazar (otomatik geri ALMAZ),
/// yarım kalan `.tr-yama-tmp` ve `kurulum.json.tmp` artıklarını siler, 7 günden eski `.part`ları siler,
/// `kurulum.json`'u olmayan artık yedek klasörlerini kaldırır.
pub fn acilis_temizligi(veri: &Path) -> TemizlikRaporu {
    let mut r = TemizlikRaporu::default();
    // Programın başka bir kopyası şu an kuruyor/kaldırıyorsa onun dosyalarına dokunulmaz.
    let _kilit = match surec_kilidi(veri) {
        Ok(None) => return r,
        Ok(Some(f)) => Some(f),
        Err(_) => None,
    };
    // kurulum.json'u olmayan (yarım silinmiş / hiç başlamamış) klasörler
    if let Ok(oyunlar) = fs::read_dir(yedekler_koku(veri)) {
        for o in oyunlar.flatten() {
            let Ok(yamalar) = fs::read_dir(o.path()) else { continue };
            for y in yamalar.flatten() {
                let d = y.path();
                if d.is_dir() {
                    rastgele_tmp_sil(&d, &mut r.silinen_tmp);
                    if !kayit_yolu(&d).exists() {
                        let _ = fs::remove_dir_all(&d);
                    }
                }
            }
            let _ = fs::remove_dir(o.path()); // boşsa
        }
    }
    let t = tara(veri);
    r.bozuk_kayit = t.bozuklar;
    for k in t.kayitlar {
        if k.durum == KayitDurumu::Basladi {
            // Oyun klasöründe planlanan yolların `.tr-yama-tmp` artıkları (yalnızca kayıttaki yollar).
            for d in &k.dosyalar {
                // Kayıttaki yol da denetlenir (elle değiştirilmiş kayıt oyun klasörü dışını işaret edemez).
                let Ok(tmp) = super::zip_plan::guvenli_hedef(Path::new(&k.oyun_klasoru), &format!("{}{TMP_UZANTISI}", d.yol))
                else {
                    continue;
                };
                if tmp.is_file() && fs::remove_file(&tmp).is_ok() {
                    r.silinen_tmp += 1;
                }
            }
            let asama = if k.yedek_tamam { "kopyalama" } else { "yedekleme" };
            gunluge_yaz(veri, &GunlukOlayi::yeni("yarim_kaldi", &k.oyun_kimlik, &k.yama_id, Some(asama), None));
            r.yarim.push(k);
        }
    }
    rastgele_tmp_sil(veri, &mut r.silinen_tmp);
    // eski .part'lar
    if let Ok(l) = fs::read_dir(indirilenler(veri)) {
        for e in l.flatten() {
            let ad = e.file_name().to_string_lossy().to_string();
            if !ad.ends_with(".part") {
                continue;
            }
            let eski = e
                .metadata()
                .and_then(|m| m.modified())
                .ok()
                .and_then(|t| SystemTime::now().duration_since(t).ok())
                .is_some_and(|f| f > Duration::from_secs(PART_SAKLAMA_GUN * 86400));
            if eski && fs::remove_file(e.path()).is_ok() {
                r.silinen_part += 1;
            }
        }
    }
    ozeti_yenile(veri);
    r
}

#[cfg(test)]
mod testler {
    use super::*;

    pub fn ornek(oyun: &str, yama: &str, durum: KayitDurumu) -> KurulumKaydi {
        KurulumKaydi {
            surum: 1,
            oyun_kimlik: oyun.into(),
            yama_id: yama.into(),
            yama_surumu: Some("1.0".into()),
            zip_sha256: "0".repeat(64),
            tarih: "2026-11-17T10:00:00Z".into(),
            build_id: Some(5),
            oyun_klasoru: "C:/yok".into(),
            durum,
            yedek_tamam: true, temizleme: false,
            yeni_klasorler: vec![],
            dosyalar: vec![],
            makine: None,
        }
    }

    fn yaz(veri: &Path, k: &KurulumKaydi) -> PathBuf {
        let d = yedek_dizini(veri, &k.oyun_kimlik, &k.yama_id);
        fs::create_dir_all(&d).unwrap();
        kayit_yaz(&d, k).unwrap();
        d
    }

    #[test]
    fn iso_tarih_dogru() {
        assert_eq!(iso(0), "1970-01-01T00:00:00Z");
        assert_eq!(iso(1_700_000_000), "2023-11-14T22:13:20Z");
        assert_eq!(iso(951_782_400), "2000-02-29T00:00:00Z");
    }

    #[test]
    fn guvenli_ad_kacisi_engeller() {
        assert_eq!(guvenli_ad("steam:570"), "steam_570");
        assert_eq!(guvenli_ad("../../x"), "______x");
        assert!(!guvenli_ad("..\\..\\Windows").contains(['\\', '/', ':']));
        assert_eq!(guvenli_ad(".."), "__");
        assert_eq!(guvenli_ad(""), "_");
    }

    #[test]
    fn kayit_gidis_donus_ve_ozet() {
        let d = tempfile::tempdir().unwrap();
        let k = ornek("steam:1", "y1", KayitDurumu::Tamam);
        yaz(d.path(), &k);
        assert_eq!(ozet_oku(d.path()).len(), 1);
        assert!(d.path().join(OZET_ADI).exists());
        assert_eq!(oyun_kayitlari(d.path(), "steam:1")[0], k);
        assert!(oyun_kayitlari(d.path(), "steam:2").is_empty());
    }

    #[test]
    fn ozet_silinirse_ya_da_bozulursa_yeniden_uretilir() {
        let d = tempfile::tempdir().unwrap();
        yaz(d.path(), &ornek("steam:1", "y1", KayitDurumu::Tamam));
        yaz(d.path(), &ornek("steam:2", "y2", KayitDurumu::Basladi));
        ozet_oku(d.path());
        fs::remove_file(d.path().join(OZET_ADI)).unwrap();
        assert_eq!(ozet_oku(d.path()).len(), 2);
        assert!(d.path().join(OZET_ADI).exists());
        fs::write(d.path().join(OZET_ADI), b"{ bozuk").unwrap();
        assert_eq!(ozet_oku(d.path()).len(), 2);
        let j: OzetDosyasi = serde_json::from_slice(&fs::read(d.path().join(OZET_ADI)).unwrap()).unwrap();
        assert_eq!(j.kurulumlar.len(), 2);
    }

    #[test]
    fn eski_ozet_gercekle_celisirse_gercek_kazanir() {
        let d = tempfile::tempdir().unwrap();
        yaz(d.path(), &ornek("steam:1", "y1", KayitDurumu::Tamam));
        ozet_oku(d.path());
        let dizin = yedek_dizini(d.path(), "steam:1", "y1");
        fs::remove_dir_all(dizin).unwrap();
        assert!(ozet_oku(d.path()).is_empty());
    }

    #[test]
    fn tek_bozuk_kayit_digerlerini_kilitlemez() {
        let d = tempfile::tempdir().unwrap();
        yaz(d.path(), &ornek("steam:1", "y1", KayitDurumu::Tamam));
        let bozuk = yaz(d.path(), &ornek("steam:2", "y2", KayitDurumu::Tamam));
        fs::write(kayit_yolu(&bozuk), b"{ yarim").unwrap();
        let t = tara(d.path());
        assert_eq!(t.kayitlar.len(), 1);
        assert_eq!(t.bozuklar.len(), 1);
        assert!(oyun_kayitlari(d.path(), "steam:1").len() == 1);
    }

    #[test]
    fn atomik_yaz_eskiyi_ya_da_yeniyi_birakir_ve_tmp_kalmaz() {
        let d = tempfile::tempdir().unwrap();
        let y = d.path().join("a.json");
        atomik_yaz(&y, b"bir").unwrap();
        atomik_yaz(&y, b"iki").unwrap();
        assert_eq!(fs::read(&y).unwrap(), b"iki");
        assert!(!d.path().join("a.json.tmp").exists());
    }

    #[test]
    fn acilista_yarim_kurulum_bulunur_ve_gunluge_yazilir() {
        let d = tempfile::tempdir().unwrap();
        yaz(d.path(), &ornek("steam:1", "y1", KayitDurumu::Tamam));
        yaz(d.path(), &ornek("steam:2", "y2", KayitDurumu::Basladi));
        let r = acilis_temizligi(d.path());
        assert_eq!(r.yarim.len(), 1);
        assert_eq!(r.yarim[0].oyun_kimlik, "steam:2");
        let g = gunluk_oku(d.path());
        assert_eq!(g.len(), 1);
        assert_eq!(g[0].olay, "yarim_kaldi");
        assert_eq!(g[0].asama.as_deref(), Some("kopyalama"));
    }

    #[test]
    fn acilis_artik_tmp_ve_yetim_klasorleri_temizler() {
        let d = tempfile::tempdir().unwrap();
        let k = ornek("steam:1", "y1", KayitDurumu::Tamam);
        let dizin = yaz(d.path(), &k);
        fs::write(dizin.join("kurulum.json.tmp"), b"x").unwrap();
        fs::write(d.path().join("kurulumlar.json.tmp"), b"x").unwrap();
        // kurulum.json'u olmayan yetim klasör
        let yetim = yedek_dizini(d.path(), "steam:9", "yetim");
        fs::create_dir_all(yetim.join("dosyalar")).unwrap();
        fs::write(yetim.join("dosyalar").join("a.txt"), b"x").unwrap();
        let r = acilis_temizligi(d.path());
        assert_eq!(r.silinen_tmp, 2);
        assert!(!dizin.join("kurulum.json.tmp").exists());
        assert!(!yetim.exists());
        assert!(dizin.join(KAYIT_ADI).exists());
    }

    #[test]
    fn acilis_oyun_klasorundeki_planlanan_tmp_artigini_siler() {
        let d = tempfile::tempdir().unwrap();
        let oyun = tempfile::tempdir().unwrap();
        let mut k = ornek("steam:1", "y1", KayitDurumu::Basladi);
        k.oyun_klasoru = oyun.path().to_string_lossy().to_string();
        k.dosyalar.push(KayitDosya {
            yol: "a.txt".into(), tur: DosyaTuru::Yeni, durum: DosyaDurumu::Yaziliyor,
            sha256: "0".repeat(64), boyut: 1, yedek_sha256: None,
        });
        yaz(d.path(), &k);
        fs::write(oyun.path().join("a.txt.tr-yama-tmp"), b"yarim").unwrap();
        fs::write(oyun.path().join("baska.tr-yama-tmp"), b"bizim degil").unwrap();
        let r = acilis_temizligi(d.path());
        assert_eq!(r.silinen_tmp, 1);
        assert!(!oyun.path().join("a.txt.tr-yama-tmp").exists());
        assert!(oyun.path().join("baska.tr-yama-tmp").exists(), "kayıtta olmayan dosyaya dokunulmaz");
    }

    /// K8: başka bir kopya işlem yaparken açılış temizliği hiçbir şey silmez.
    #[cfg(windows)]
    #[test]
    fn surec_kilidi_tutulurken_acilis_temizligi_dokunmaz() {
        let d = tempfile::tempdir().unwrap();
        let tutulan = surec_kilidi(d.path()).unwrap().expect("ilk alış");
        assert!(surec_kilidi(d.path()).unwrap().is_none(), "ikinci alış reddedilmeli");
        let yetim = yedekler_koku(d.path()).join("steam_1").join("y1");
        fs::create_dir_all(&yetim).unwrap();
        fs::write(d.path().join("x.tmp"), b"suren islem").unwrap();
        acilis_temizligi(d.path());
        assert!(yetim.exists() && d.path().join("x.tmp").exists());
        drop(tutulan);
        acilis_temizligi(d.path());
        assert!(!yetim.exists() && !d.path().join("x.tmp").exists());
        assert!(surec_kilidi(d.path()).unwrap().is_some());
    }

    /// K8: elle bozulmuş kayıttaki `..` yolu oyun klasörü dışındaki dosyayı sildirmemeli.
    #[test]
    fn acilis_kayittaki_kacis_yolunu_izlemez() {
        let d = tempfile::tempdir().unwrap();
        let ust = tempfile::tempdir().unwrap();
        let oyun = ust.path().join("oyun");
        fs::create_dir_all(&oyun).unwrap();
        let mut k = ornek("steam:1", "y1", KayitDurumu::Basladi);
        k.oyun_klasoru = oyun.to_string_lossy().to_string();
        k.dosyalar.push(KayitDosya {
            yol: "../disari.txt".into(), tur: DosyaTuru::Yeni, durum: DosyaDurumu::Yaziliyor,
            sha256: "0".repeat(64), boyut: 1, yedek_sha256: None,
        });
        yaz(d.path(), &k);
        fs::write(ust.path().join("disari.txt.tr-yama-tmp"), b"x").unwrap();
        let r = acilis_temizligi(d.path());
        assert_eq!(r.silinen_tmp, 0);
        assert!(ust.path().join("disari.txt.tr-yama-tmp").exists());
    }

    #[test]
    fn eski_part_silinir_yeni_kalir() {
        let d = tempfile::tempdir().unwrap();
        let ind = indirilenler(d.path());
        fs::create_dir_all(&ind).unwrap();
        let eski = ind.join("a.zip.part");
        let yeni = ind.join("b.zip.part");
        fs::write(&eski, b"x").unwrap();
        fs::write(&yeni, b"x").unwrap();
        let f = File::options().write(true).open(&eski).unwrap();
        f.set_modified(SystemTime::now() - Duration::from_secs(8 * 86400)).unwrap();
        let r = acilis_temizligi(d.path());
        assert_eq!(r.silinen_part, 1);
        assert!(!eski.exists() && yeni.exists());
    }

    #[test]
    fn gunluk_ekleme_modunda_birikir() {
        let d = tempfile::tempdir().unwrap();
        gunluge_yaz(d.path(), &GunlukOlayi::yeni("iptal", "steam:1", "y1", Some("indirme"), Some("geri alındı")));
        gunluge_yaz(d.path(), &GunlukOlayi::yeni("hata", "steam:1", "y1", None, None));
        let g = gunluk_oku(d.path());
        assert_eq!(g.len(), 2);
        assert_eq!(g[0].olay, "iptal");
        assert_eq!(g[0].sonuc.as_deref(), Some("geri alındı"));
    }
}
