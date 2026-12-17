//! Zip içeriğinden YAZMA PLANI çıkarır. Hiçbir şey diske yazılmadan önce tüm girdiler denetlenir; tek bir
//! geçersiz girdi bile planın tamamını reddeder. Savunulan saldırılar: zip slip (`..`, mutlak yol, sürücü,
//! UNC, ters eğik çizgi), Windows özel adları, alternatif veri akışı (`:`), symlink, zip bombası (sayı, boyut,
//! oran, yalan söyleyen başlık), çakışan/yinelenen adlar, çalıştırılabilir uzantılar.
use super::indir::sha256_dosya;
use super::kayit::TMP_UZANTISI;
use sha2::{Digest, Sha256};
use std::collections::HashSet;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use zip::ZipArchive;

pub const EN_COK_GIRDI: usize = 20_000;
pub const EN_COK_ACILMIS_BOYUT: u64 = 4 * 1024 * 1024 * 1024;
pub const EN_COK_ORAN: u64 = 100;
pub const EN_COK_YOL_UZUNLUGU: usize = 240;
/// Açık izin olmadan reddedilen uzantılar; `izinli_uzantilar` ile açılabilir (şema listesiyle AYNI, testi var).
/// `.asi`: ASI loader'ın oyuna yüklediği DLL. `.js`: RPG Maker / NW.js oyunlarında yama dosyası olabilir ama
/// kod çalıştırır. `.jar`: Java oyun/mod kodu.
pub const IZINLENEBILIR_UZANTILAR: &[&str] =
    &[".exe", ".dll", ".asi", ".bat", ".cmd", ".ps1", ".vbs", ".scr", ".js", ".jar"];
/// Hiçbir koşulda kabul edilmeyen uzantılar: kurulum paketi, kısayol, kayıt defteri, betik, sürücü (`.sys`,
/// `.drv`) ve ActiveX (`.ocx`). Bir Türkçe yamanın bunlara ihtiyacı yoktur.
pub const HER_ZAMAN_YASAK_UZANTILAR: &[&str] = &[
    ".msi", ".msp", ".com", ".lnk", ".hta", ".reg", ".wsf", ".wsh", ".pif", ".cpl", ".jse", ".vbe", ".sys",
    ".drv", ".ocx",
];
const ESKI_ADLAR: &[&str] = &[
    "CON", "PRN", "AUX", "NUL", "COM0", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8", "COM9",
    "LPT0", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9", "CONIN$", "CONOUT$",
    // Windows üst simge rakamlı aygıt adlarını da ayırır.
    "COM¹", "COM²", "COM³", "LPT¹", "LPT²", "LPT³",
];

#[derive(Debug, PartialEq, Eq)]
pub enum PlanHatasi {
    /// Zip açılamadı / bozuk / şifreli / desteklenmeyen sıkıştırma.
    BozukZip(String),
    GecersizYol(String),
    Symlink(String),
    YasakUzanti(String),
    CokGirdi,
    CokBuyuk,
    BombaOrani,
    BoyutUyusmuyor(String),
    Cakisma(String),
    Bos,
    Disk(String),
}

impl PlanHatasi {
    pub fn kod(&self) -> &'static str {
        match self {
            Self::BozukZip(_) | Self::BoyutUyusmuyor(_) | Self::Bos => "zip_bozuk",
            Self::Disk(_) => "disk_hatasi",
            _ => "zip_guvensiz",
        }
    }
    pub fn mesaj(&self) -> String {
        match self {
            Self::BozukZip(_) | Self::BoyutUyusmuyor(_) => "Yama arşivi bozuk görünüyor, kurulmadı.".into(),
            Self::Bos => "Yama arşivinde kurulacak dosya yok.".into(),
            Self::Disk(_) => "Arşiv dosyası okunamadı veya yazılamadı.".into(),
            Self::YasakUzanti(u) => format!("Arşivde izin verilmeyen bir dosya türü var ({u}); güvenlik için kurulmadı."),
            _ => "Yama arşivi güvenli görünmüyor (şüpheli dosya yolu, bağlantı ya da boyut); hiçbir şey kurulmadı.".into(),
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct PlanAyari {
    pub zip_ic_kok: Option<String>,
    pub alt_klasor: Option<String>,
    pub izinli_uzantilar: Vec<String>,
    /// Makine (.makine) paketinden üretilen geçici zip: uzanti/bomba/boş denetimleri gevşetilir
    /// (arşivi biz üretiyoruz; yalnız delete/run adımlı paketlerde zip boş olabilir).
    pub makine_paketi: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanDosya {
    /// Zip içindeki sıra numarası.
    pub indeks: usize,
    /// Hedef kök klasöre göre göreli, `/` ile ayrılmış yol (alt_klasor dahil).
    pub yol: String,
    pub boyut: u64,
    /// Açılmış içeriğin SHA-256'sı (plan sırasında gerçekten açılıp ölçülür).
    pub sha256: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Plan {
    pub dosyalar: Vec<PlanDosya>,
    /// Oluşturulması gereken klasörler (göreli, `/` ile), üstten alta sıralı.
    pub klasorler: Vec<String>,
    pub toplam_boyut: u64,
}

pub type Arsiv = ZipArchive<File>;

pub fn arsiv_ac(yol: &Path) -> Result<Arsiv, PlanHatasi> {
    let f = File::open(yol).map_err(|e| PlanHatasi::Disk(e.to_string()))?;
    ZipArchive::new(f).map_err(|e| PlanHatasi::BozukZip(e.to_string()))
}

fn gecersiz(ham: &str) -> PlanHatasi {
    PlanHatasi::GecersizYol(ham.chars().take(80).collect())
}

/// Tek bir yol parçası Windows'ta güvenli mi?
fn parca_guvenli(p: &str) -> bool {
    if p.is_empty() || p == ".." || p.ends_with('.') || p.ends_with(' ') {
        return false;
    }
    if p.chars().any(|c| c.is_control() || "<>:\"|?*".contains(c)) {
        return false;
    }
    let govde = p.split('.').next().unwrap_or("").trim_end().to_uppercase();
    !ESKI_ADLAR.contains(&govde.as_str())
}

/// Ham zip adını (veya katalogdan gelen göreli yolu) parçalara ayırır. `.` parçaları atılır.
/// Mutlak yol, sürücü harfi, UNC, `..`, ADS (`:`), özel adlar, boş parça → hata.
pub fn yol_parcala(ham: &str) -> Result<Vec<String>, PlanHatasi> {
    if ham.is_empty() || ham.contains('\0') {
        return Err(gecersiz(ham));
    }
    let n = ham.replace('\\', "/");
    if n.starts_with('/') {
        return Err(gecersiz(ham)); // mutlak yol ve UNC
    }
    let ham_parcalar: Vec<&str> = n.split('/').collect();
    let son = ham_parcalar.len() - 1;
    let mut cikti = Vec::new();
    for (i, p) in ham_parcalar.iter().enumerate() {
        if *p == "." {
            continue;
        }
        if p.is_empty() {
            // yalnızca sondaki '/' (klasör girdisi) serbest
            if i == son {
                continue;
            }
            return Err(gecersiz(ham));
        }
        if !parca_guvenli(p) {
            return Err(gecersiz(ham));
        }
        cikti.push((*p).to_string());
    }
    Ok(cikti)
}

fn uzanti_kontrol(son_parca: &str, izinli: &[String]) -> Result<(), PlanHatasi> {
    let kucuk = son_parca.to_lowercase();
    let Some(nokta) = kucuk.rfind('.') else { return Ok(()) };
    let uz = &kucuk[nokta..];
    if HER_ZAMAN_YASAK_UZANTILAR.contains(&uz) {
        return Err(PlanHatasi::YasakUzanti(uz.into()));
    }
    if IZINLENEBILIR_UZANTILAR.contains(&uz) && !izinli.iter().any(|i| i.eq_ignore_ascii_case(uz)) {
        return Err(PlanHatasi::YasakUzanti(uz.into()));
    }
    Ok(())
}

fn symlink_mu(mod_: Option<u32>) -> bool {
    matches!(mod_, Some(m) if m & 0o170000 == 0o120000)
}

fn bas_tutar(parcalar: &[String], kok: &[String]) -> bool {
    parcalar.len() >= kok.len() && parcalar.iter().zip(kok).all(|(a, b)| a.to_lowercase() == b.to_lowercase())
}

/// Planı çıkarır. Yalnızca arşivi okur; hiçbir şey yazmaz. Her dosya gerçekten açılıp ölçülür.
pub fn plan_cikar(arsiv: &mut Arsiv, ayar: &PlanAyari) -> Result<Plan, PlanHatasi> {
    let kok = match &ayar.zip_ic_kok {
        Some(k) => yol_parcala(k)?,
        None => vec![],
    };
    let alt = match &ayar.alt_klasor {
        Some(a) => yol_parcala(a)?,
        None => vec![],
    };
    let n = arsiv.len();
    if n > EN_COK_GIRDI {
        return Err(PlanHatasi::CokGirdi);
    }
    let arsiv_boyutu = {
        // sıkıştırılmış toplam: başlık kayıtlarından
        let mut t = 0u64;
        for i in 0..n {
            let f = arsiv.by_index_raw(i).map_err(|e| PlanHatasi::BozukZip(e.to_string()))?;
            t = t.saturating_add(f.compressed_size());
        }
        t.max(1)
    };
    // 1. geçiş: yalnızca başlıklar (ad, tür, symlink, bildirilen boyutlar). Hiçbir veri açılmaz.
    struct Girdi {
        indeks: usize,
        parcalar: Vec<String>,
        dizin: bool,
        boyut: u64,
    }
    let mut girdiler: Vec<Girdi> = Vec::new();
    let mut toplam: u64 = 0;
    for i in 0..n {
        let f = arsiv.by_index_raw(i).map_err(|e| PlanHatasi::BozukZip(e.to_string()))?;
        let ad = f.name().to_string();
        let parcalar = yol_parcala(&ad)?;
        if symlink_mu(f.unix_mode()) {
            return Err(PlanHatasi::Symlink(ad.chars().take(80).collect()));
        }
        let dizin = f.is_dir() || ad.ends_with('/') || ad.ends_with('\\');
        if parcalar.is_empty() {
            if dizin {
                continue; // "./" gibi kök girdisi
            }
            return Err(gecersiz(&ad));
        }
        if !dizin {
            let son = parcalar.last().unwrap();
            // Programın kendi geçici dosya uzantısı: açılış temizliği ve kopyalama bu adları siler.
            if son.to_lowercase().ends_with(TMP_UZANTISI) {
                return Err(gecersiz(&ad));
            }
            if !ayar.makine_paketi {
                uzanti_kontrol(son, &ayar.izinli_uzantilar)?;
            }
        }
        toplam = toplam.saturating_add(f.size());
        if toplam > EN_COK_ACILMIS_BOYUT {
            return Err(PlanHatasi::CokBuyuk);
        }
        girdiler.push(Girdi { indeks: i, parcalar, dizin, boyut: f.size() });
    }
    if !ayar.makine_paketi && toplam / arsiv_boyutu > EN_COK_ORAN && toplam > 10 * 1024 * 1024 {
        return Err(PlanHatasi::BombaOrani);
    }

    // 2. geçiş: kök ayıklama, hedef yol, çakışma denetimi.
    let mut gorulen: HashSet<String> = HashSet::new();
    let mut dosya_yollari: HashSet<String> = HashSet::new();
    let mut klasor_kumesi: HashSet<String> = HashSet::new();
    let mut klasorler: Vec<String> = Vec::new();
    let mut secilen: Vec<(usize, String, u64)> = Vec::new();
    let ekle_klasor = |parcalar: &[String], klasorler: &mut Vec<String>, kume: &mut HashSet<String>| {
        for k in 1..=parcalar.len() {
            let y = parcalar[..k].join("/");
            if kume.insert(y.to_lowercase()) {
                klasorler.push(y);
            }
        }
    };
    for g in &girdiler {
        if !kok.is_empty() && !bas_tutar(&g.parcalar, &kok) {
            continue; // zip_ic_kok dışı: kopyalanmaz
        }
        let kalan = &g.parcalar[kok.len()..];
        let mut hedef: Vec<String> = alt.clone();
        hedef.extend(kalan.iter().cloned());
        if g.dizin {
            if !hedef.is_empty() {
                ekle_klasor(&hedef, &mut klasorler, &mut klasor_kumesi);
            }
            continue;
        }
        if kalan.is_empty() {
            continue; // kök adında dosya: kopyalanacak içerik değil
        }
        let yol = hedef.join("/");
        if yol.len() > EN_COK_YOL_UZUNLUGU {
            return Err(gecersiz(&yol));
        }
        if !gorulen.insert(yol.to_lowercase()) {
            return Err(PlanHatasi::Cakisma(yol));
        }
        dosya_yollari.insert(yol.to_lowercase());
        if hedef.len() > 1 {
            ekle_klasor(&hedef[..hedef.len() - 1], &mut klasorler, &mut klasor_kumesi);
        }
        secilen.push((g.indeks, yol, g.boyut));
    }
    if !alt.is_empty() {
        ekle_klasor(&alt, &mut klasorler, &mut klasor_kumesi);
    }
    // dosya ile klasör aynı ada sahip olamaz
    for k in &klasorler {
        if dosya_yollari.contains(&k.to_lowercase()) {
            return Err(PlanHatasi::Cakisma(k.clone()));
        }
    }
    if secilen.is_empty() && !ayar.makine_paketi {
        return Err(PlanHatasi::Bos);
    }
    klasorler.sort_by_key(|k| k.matches('/').count());

    // 3. geçiş: her dosya gerçekten açılır; bildirilen boyut tutmalı (yalan başlık / bomba), sha256 ölçülür.
    let mut dosyalar = Vec::with_capacity(secilen.len());
    let mut gercek_toplam = 0u64;
    for (indeks, yol, boyut) in secilen {
        let mut f = arsiv.by_index(indeks).map_err(|e| PlanHatasi::BozukZip(e.to_string()))?;
        let mut h = Sha256::new();
        let mut tampon = vec![0u8; 64 * 1024];
        let mut okunan = 0u64;
        loop {
            let k = f.read(&mut tampon).map_err(|e| PlanHatasi::BozukZip(e.to_string()))?;
            if k == 0 {
                break;
            }
            okunan += k as u64;
            if okunan > boyut {
                return Err(PlanHatasi::BoyutUyusmuyor(yol));
            }
            h.update(&tampon[..k]);
        }
        if okunan != boyut {
            return Err(PlanHatasi::BoyutUyusmuyor(yol));
        }
        gercek_toplam += okunan;
        dosyalar.push(PlanDosya { indeks, yol, boyut, sha256: h.finalize().iter().map(|b| format!("{b:02x}")).collect() });
    }
    Ok(Plan { dosyalar, klasorler, toplam_boyut: gercek_toplam })
}

/// Bir plan dosyasını `hedef` yoluna yazar (üzerine yazmaz: `hedef` var olmamalı ya da çağıran geçici ad vermeli).
/// Bildirilen boyutu aşarsa durur. Yazılan içeriğin sha256'sını döndürür.
pub fn dosya_yaz(arsiv: &mut Arsiv, d: &PlanDosya, hedef: &Path) -> Result<String, PlanHatasi> {
    let mut f = arsiv.by_index(d.indeks).map_err(|e| PlanHatasi::BozukZip(e.to_string()))?;
    let disk = |e: std::io::Error| PlanHatasi::Disk(e.to_string());
    let mut cikti = File::create(hedef).map_err(disk)?;
    let mut h = Sha256::new();
    let mut tampon = vec![0u8; 64 * 1024];
    let mut yazilan = 0u64;
    loop {
        let k = f.read(&mut tampon).map_err(|e| PlanHatasi::BozukZip(e.to_string()))?;
        if k == 0 {
            break;
        }
        yazilan += k as u64;
        if yazilan > d.boyut {
            drop(cikti);
            let _ = fs::remove_file(hedef);
            return Err(PlanHatasi::BoyutUyusmuyor(d.yol.clone()));
        }
        h.update(&tampon[..k]);
        cikti.write_all(&tampon[..k]).map_err(disk)?;
    }
    cikti.sync_all().map_err(disk)?;
    let sha: String = h.finalize().iter().map(|b| format!("{b:02x}")).collect();
    if yazilan != d.boyut || sha != d.sha256 {
        let _ = fs::remove_file(hedef);
        return Err(PlanHatasi::BoyutUyusmuyor(d.yol.clone()));
    }
    Ok(sha)
}

/// Windows'ta junction / symlink (reparse point) mı?
pub fn baglanti_mi(m: &fs::Metadata) -> bool {
    if m.file_type().is_symlink() {
        return true;
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        return m.file_attributes() & 0x400 != 0;
    }
    #[allow(unreachable_code)]
    false
}

/// `kok` altında `goreli` yolunu bileşen bileşen birleştirir. Hedefe giden mevcut klasörlerden biri
/// bağlantı (junction/symlink) ise reddeder; böylece plan dışına yazılamaz. Var olmayan kısımlar serbesttir.
pub fn guvenli_hedef(kok: &Path, goreli: &str) -> Result<PathBuf, PlanHatasi> {
    let parcalar = yol_parcala(goreli)?;
    if parcalar.is_empty() {
        return Err(gecersiz(goreli));
    }
    let mut yol = kok.to_path_buf();
    for p in &parcalar {
        yol.push(p);
        match fs::symlink_metadata(&yol) {
            Ok(m) if baglanti_mi(&m) => return Err(PlanHatasi::Symlink(goreli.chars().take(80).collect())),
            _ => {}
        }
    }
    Ok(yol)
}

/// Zip dosyasının sha256'sı (yardımcı).
pub fn zip_sha256(yol: &Path) -> std::io::Result<String> {
    sha256_dosya(yol)
}

#[cfg(test)]
mod testler {
    use super::*;
    use std::io::Cursor;
    use zip::write::SimpleFileOptions;
    use zip::{CompressionMethod, ZipWriter};

    enum G<'a> {
        Dosya(&'a str, Vec<u8>),
        Dizin(&'a str),
        Symlink(&'a str, &'a str),
    }

    fn uret(girdiler: Vec<G>) -> Vec<u8> {
        let mut w = ZipWriter::new(Cursor::new(Vec::new()));
        let o = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        for g in girdiler {
            match g {
                G::Dosya(ad, v) => {
                    w.start_file(ad, o).unwrap();
                    w.write_all(&v).unwrap();
                }
                G::Dizin(ad) => w.add_directory(ad, o).unwrap(),
                G::Symlink(ad, hedef) => w.add_symlink(ad, hedef, o).unwrap(),
            }
        }
        w.finish().unwrap().into_inner()
    }

    fn ac(v: Vec<u8>) -> (tempfile::TempDir, Arsiv) {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("y.zip");
        fs::write(&p, v).unwrap();
        let a = arsiv_ac(&p).unwrap();
        (d, a)
    }

    fn plan(girdiler: Vec<G>, ayar: &PlanAyari) -> Result<Plan, PlanHatasi> {
        let (_d, mut a) = ac(uret(girdiler));
        plan_cikar(&mut a, ayar)
    }

    fn tek(ad: &str) -> Result<Plan, PlanHatasi> {
        plan(vec![G::Dosya(ad, b"x".to_vec())], &PlanAyari::default())
    }

    fn gecersiz_mi(r: Result<Plan, PlanHatasi>) -> bool {
        matches!(r, Err(PlanHatasi::GecersizYol(_)))
    }

    // ---- geçerli vakalar ----
    #[test]
    fn v01_normal_plan() {
        let p = plan(
            vec![G::Dosya("a.txt", b"merhaba".to_vec()), G::Dosya("Data/b.txt", b"dunya".to_vec())],
            &PlanAyari::default(),
        )
        .unwrap();
        assert_eq!(p.dosyalar.len(), 2);
        assert_eq!(p.dosyalar[0].yol, "a.txt");
        assert_eq!(p.dosyalar[1].yol, "Data/b.txt");
        assert_eq!(p.klasorler, vec!["Data"]);
        assert_eq!(p.toplam_boyut, 12);
        assert_eq!(p.dosyalar[0].sha256.len(), 64);
    }

    #[test]
    fn v02_alt_klasor_ve_ic_kok() {
        let ayar = PlanAyari {
            zip_ic_kok: Some("TR_Yama".into()),
            alt_klasor: Some("Data/Localization".into()),
            izinli_uzantilar: vec![],
            makine_paketi: false,
        };
        let p = plan(
            vec![
                G::Dosya("TR_Yama/tr.json", b"1".to_vec()),
                G::Dosya("TR_Yama/alt/x.txt", b"2".to_vec()),
                G::Dosya("README.txt", b"disarida".to_vec()),
            ],
            &ayar,
        )
        .unwrap();
        let yollar: Vec<_> = p.dosyalar.iter().map(|d| d.yol.as_str()).collect();
        assert_eq!(yollar, vec!["Data/Localization/tr.json", "Data/Localization/alt/x.txt"]);
        assert!(p.klasorler.contains(&"Data".to_string()));
        assert!(p.klasorler.contains(&"Data/Localization/alt".to_string()));
    }

    #[test]
    fn v03_turkce_ad_ve_nokta_parcasi() {
        let p = tek("./Çeviri/İngilizce_ğüşiöç.txt").unwrap();
        assert_eq!(p.dosyalar[0].yol, "Çeviri/İngilizce_ğüşiöç.txt");
    }

    #[test]
    fn v04_ters_egik_cizgi_ayirici_sayilir() {
        let p = tek("Data\\x.txt").unwrap();
        assert_eq!(p.dosyalar[0].yol, "Data/x.txt");
    }

    // ---- zip slip ----
    #[test]
    fn v05_nokta_nokta() {
        assert!(gecersiz_mi(tek("../evil.txt")));
        assert!(gecersiz_mi(tek("a/../../evil.txt")));
        assert!(gecersiz_mi(tek("a/b/../c.txt")));
    }

    #[test]
    fn v06_ters_egik_cizgiyle_kacis() {
        assert!(gecersiz_mi(tek("..\\..\\Windows\\evil.dll")));
        assert!(gecersiz_mi(tek("a\\..\\..\\x.txt")));
        assert!(gecersiz_mi(tek("a/..\\x.txt")));
    }

    #[test]
    fn v07_mutlak_yol_ve_unc() {
        assert!(gecersiz_mi(tek("/etc/passwd")));
        assert!(gecersiz_mi(tek("\\Windows\\x.txt")));
        assert!(gecersiz_mi(tek("\\\\sunucu\\paylasim\\x.txt")));
        assert!(gecersiz_mi(tek("//sunucu/paylasim/x.txt")));
    }

    #[test]
    fn v08_surucu_harfi_ve_ads() {
        assert!(gecersiz_mi(tek("C:/Windows/x.txt")));
        assert!(gecersiz_mi(tek("C:x.txt")));
        assert!(gecersiz_mi(tek("a.txt:gizli")));
        assert!(gecersiz_mi(tek("a.txt::$DATA")));
    }

    #[test]
    fn v09_windows_ozel_adlari() {
        for ad in ["CON", "con.txt", "Data/NUL", "AUX.json", "a/COM1.dat", "LPT9.x", "prn", "Data/Com3.tar.gz", "CONIN$", "COM¹.txt", "lpt³"] {
            assert!(gecersiz_mi(tek(ad)), "{ad}");
        }
        // K8: programın geçici dosya uzantısı (açılış temizliği silerdi)
        assert!(gecersiz_mi(tek("Data/metin.txt.tr-yama-tmp")));
        assert!(gecersiz_mi(tek("a.TR-YAMA-TMP")));
        // benzer ama özel olmayan adlar serbest
        assert!(tek("CONSOLE.txt").is_ok());
        assert!(tek("COM10.txt").is_ok());
    }

    #[test]
    fn v10_sondaki_nokta_ve_bosluk() {
        assert!(gecersiz_mi(tek("a.txt.")));
        assert!(gecersiz_mi(tek("a.txt ")));
        assert!(gecersiz_mi(tek("klasor./x.txt")));
        assert!(gecersiz_mi(tek("klasor /x.txt")));
    }

    #[test]
    fn v11_yasak_karakterler_ve_cift_egik() {
        for ad in ["a<b.txt", "a>b.txt", "a|b.txt", "a?b.txt", "a*b.txt", "a\"b.txt", "a\u{1}b.txt", "a//b.txt"] {
            assert!(gecersiz_mi(tek(ad)), "{ad:?}");
        }
    }

    #[test]
    fn v12_cok_uzun_yol() {
        let uzun = format!("{}/x.txt", "a".repeat(250));
        assert!(gecersiz_mi(tek(&uzun)));
        let ayar = PlanAyari { alt_klasor: Some("b".repeat(100)), ..Default::default() };
        let r = plan(vec![G::Dosya(&format!("{}/x.txt", "c".repeat(150)), vec![1])], &ayar);
        assert!(gecersiz_mi(r), "alt klasörle birleşince 240'ı aşmalı");
    }

    #[test]
    fn v13_katalogdan_gelen_kok_ve_alt_klasor_de_denetlenir() {
        let k = PlanAyari { alt_klasor: Some("../disari".into()), ..Default::default() };
        assert!(gecersiz_mi(plan(vec![G::Dosya("a.txt", vec![1])], &k)));
        let k = PlanAyari { zip_ic_kok: Some("C:/x".into()), ..Default::default() };
        assert!(gecersiz_mi(plan(vec![G::Dosya("a.txt", vec![1])], &k)));
    }

    #[test]
    fn v14_symlink_reddedilir() {
        let r = plan(vec![G::Dosya("ok.txt", vec![1]), G::Symlink("link", "../../Windows")], &PlanAyari::default());
        assert!(matches!(r, Err(PlanHatasi::Symlink(_))), "{r:?}");
        let r = plan(vec![G::Symlink("C/baglanti.txt", "/etc/passwd")], &PlanAyari::default());
        assert!(matches!(r, Err(PlanHatasi::Symlink(_))));
    }

    #[test]
    fn v15_yasak_uzantilar() {
        for ad in ["a.exe", "x/a.DLL", "b.bat", "c.cmd", "d.ps1", "e.vbs", "f.scr", "g.MsI", "h.lnk", "i.hta", "j.reg"] {
            assert!(matches!(tek(ad), Err(PlanHatasi::YasakUzanti(_))), "{ad}");
        }
        // çift uzantı: son uzantı sayılır
        assert!(matches!(tek("resim.png.exe"), Err(PlanHatasi::YasakUzanti(_))));
        assert!(tek("exe.txt").is_ok());
        assert!(tek("dll").is_ok());
    }

    #[test]
    fn v16_izinli_uzanti_acilabilir_ama_msi_acilmaz() {
        let ayar = PlanAyari { izinli_uzantilar: vec![".dll".into()], ..Default::default() };
        assert!(plan(vec![G::Dosya("mod.dll", vec![1])], &ayar).is_ok());
        assert!(plan(vec![G::Dosya("mod.DLL", vec![1])], &ayar).is_ok());
        // izin yalnızca .dll içindi
        assert!(matches!(plan(vec![G::Dosya("x.exe", vec![1])], &ayar), Err(PlanHatasi::YasakUzanti(_))));
        // izin listesinde olsa bile her zaman yasak olanlar
        let ayar = PlanAyari { izinli_uzantilar: vec![".msi".into(), ".lnk".into()], ..Default::default() };
        assert!(matches!(plan(vec![G::Dosya("x.msi", vec![1])], &ayar), Err(PlanHatasi::YasakUzanti(_))));
        assert!(matches!(plan(vec![G::Dosya("x.lnk", vec![1])], &ayar), Err(PlanHatasi::YasakUzanti(_))));
    }

    #[test]
    fn v17_tek_kotu_girdi_butun_plani_reddeder() {
        let r = plan(
            vec![G::Dosya("a.txt", vec![1]), G::Dosya("b.txt", vec![1]), G::Dosya("../c.txt", vec![1])],
            &PlanAyari::default(),
        );
        assert!(gecersiz_mi(r));
    }

    #[test]
    fn v18_kotu_girdi_ic_kok_disinda_olsa_bile_reddedilir() {
        let ayar = PlanAyari { zip_ic_kok: Some("TR".into()), ..Default::default() };
        let r = plan(vec![G::Dosya("TR/a.txt", vec![1]), G::Dosya("../baska.txt", vec![1])], &ayar);
        assert!(gecersiz_mi(r));
        let r = plan(vec![G::Dosya("TR/a.txt", vec![1]), G::Dosya("disarida.exe", vec![1])], &ayar);
        assert!(matches!(r, Err(PlanHatasi::YasakUzanti(_))));
    }

    #[test]
    fn v19_yinelenen_ve_buyuk_kucuk_harf_cakismasi() {
        let r = plan(vec![G::Dosya("a.txt", vec![1]), G::Dosya("A.TXT", vec![2])], &PlanAyari::default());
        assert!(matches!(r, Err(PlanHatasi::Cakisma(_))));
        let r = plan(vec![G::Dosya("a/b.txt", vec![1]), G::Dosya("a\\b.txt", vec![2])], &PlanAyari::default());
        assert!(matches!(r, Err(PlanHatasi::Cakisma(_))));
        let r = plan(vec![G::Dosya("./a.txt", vec![1]), G::Dosya("a.txt", vec![2])], &PlanAyari::default());
        assert!(matches!(r, Err(PlanHatasi::Cakisma(_))));
    }

    #[test]
    fn v20_dosya_ile_klasor_ayni_ad() {
        let r = plan(vec![G::Dosya("a", vec![1]), G::Dosya("a/b.txt", vec![2])], &PlanAyari::default());
        assert!(matches!(r, Err(PlanHatasi::Cakisma(_))), "{r:?}");
    }

    #[test]
    fn v21_bos_zip_ve_yalnizca_klasor() {
        assert_eq!(plan(vec![], &PlanAyari::default()), Err(PlanHatasi::Bos));
        assert_eq!(plan(vec![G::Dizin("a/")], &PlanAyari::default()), Err(PlanHatasi::Bos));
        let ayar = PlanAyari { zip_ic_kok: Some("YOK".into()), ..Default::default() };
        assert_eq!(plan(vec![G::Dosya("a.txt", vec![1])], &ayar), Err(PlanHatasi::Bos));
    }

    #[test]
    fn v22_bos_klasor_girdisi_planda_klasor_olur() {
        let p = plan(vec![G::Dizin("Bos/Alt/"), G::Dosya("a.txt", vec![1])], &PlanAyari::default()).unwrap();
        assert_eq!(p.klasorler, vec!["Bos", "Bos/Alt"]);
    }

    #[test]
    fn v23_klasor_girdisi_slip() {
        assert!(gecersiz_mi(plan(vec![G::Dizin("../x/"), G::Dosya("a.txt", vec![1])], &PlanAyari::default())));
    }

    #[test]
    fn v33_asi_js_jar_acik_izin_ister() {
        for (ad, uz) in [("yama.asi", ".asi"), ("x/Y.ASI", ".asi"), ("js/plugin.js", ".js"), ("mod.jar", ".jar")] {
            assert!(matches!(tek(ad), Err(PlanHatasi::YasakUzanti(_))), "{ad}");
            let ayar = PlanAyari { izinli_uzantilar: vec![uz.into()], ..Default::default() };
            assert!(plan(vec![G::Dosya(ad, vec![1])], &ayar).is_ok(), "{ad}");
        }
        // .dll izni .asi'yi açmaz
        let ayar = PlanAyari { izinli_uzantilar: vec![".dll".into()], ..Default::default() };
        assert!(matches!(plan(vec![G::Dosya("a.asi", vec![1])], &ayar), Err(PlanHatasi::YasakUzanti(_))));
        assert!(tek("veri.json").is_ok());
    }

    #[test]
    fn v34_surucu_ve_activex_izinle_bile_yasak() {
        for uz in [".sys", ".drv", ".ocx", ".msp", ".wsh"] {
            let ayar = PlanAyari { izinli_uzantilar: vec![uz.into()], ..Default::default() };
            let r = plan(vec![G::Dosya(&format!("a{uz}"), vec![1])], &ayar);
            assert!(matches!(r, Err(PlanHatasi::YasakUzanti(_))), "{uz}");
        }
    }

    #[test]
    fn v35_sema_uzanti_listesi_programla_ayni() {
        let sema: serde_json::Value =
            serde_json::from_str(include_str!("../../../../katalog/katalog.schema.json")).unwrap();
        let liste: Vec<&str> = sema["$defs"]["kurulum"]["properties"]["izinli_uzantilar"]["items"]["enum"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|v| v.as_str())
            .collect();
        assert_eq!(liste, IZINLENEBILIR_UZANTILAR);
    }

    // ---- bomba ----
    #[test]
    fn v24_zip_bombasi_orani() {
        // 150 MB sıfır: çok iyi sıkışır (oran >> 100)
        let r = plan(vec![G::Dosya("bomba.bin", vec![0u8; 150 * 1024 * 1024])], &PlanAyari::default());
        assert_eq!(r, Err(PlanHatasi::BombaOrani));
    }

    #[test]
    fn v25_normal_sikisma_orani_kabul() {
        // 1 MB sıfır: oran yüksek ama küçük boyut (<10 MB) → kabul
        assert!(plan(vec![G::Dosya("a.bin", vec![0u8; 1024 * 1024])], &PlanAyari::default()).is_ok());
    }

    #[test]
    fn v26_cok_fazla_girdi() {
        let mut w = ZipWriter::new(Cursor::new(Vec::new()));
        let o = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
        for i in 0..(EN_COK_GIRDI + 1) {
            w.start_file(format!("d/{i}.txt"), o).unwrap();
        }
        let (_d, mut a) = ac(w.finish().unwrap().into_inner());
        assert_eq!(plan_cikar(&mut a, &PlanAyari::default()), Err(PlanHatasi::CokGirdi));
    }

    #[test]
    fn v27_yalan_soyleyen_baslik() {
        // orta dizindeki "açılmış boyut" alanını küçült: gerçek veri bildirilenden büyük
        let mut b = uret(vec![G::Dosya("a.txt", vec![7u8; 5000])]);
        let imza = [0x50u8, 0x4b, 0x01, 0x02];
        let konum = b.windows(4).position(|w| w == imza).unwrap();
        b[konum + 24..konum + 28].copy_from_slice(&10u32.to_le_bytes());
        let (_d, mut a) = ac(b);
        let r = plan_cikar(&mut a, &PlanAyari::default());
        assert!(matches!(r, Err(PlanHatasi::BoyutUyusmuyor(_)) | Err(PlanHatasi::BozukZip(_))), "{r:?}");
    }

    #[test]
    fn v28_bozuk_zip() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("k.zip");
        fs::write(&p, b"PK bu bir zip degil").unwrap();
        assert!(matches!(arsiv_ac(&p), Err(PlanHatasi::BozukZip(_))));
        // ortası bozulmuş
        let gurultu: Vec<u8> = (0..4000u32).map(|i| (i.wrapping_mul(2654435761) >> 13) as u8).collect();
        let mut b = uret(vec![G::Dosya("a.txt", gurultu)]);
        for x in &mut b[60..80] {
            *x ^= 0xff;
        }
        let (_d, mut a) = ac(b);
        assert!(plan_cikar(&mut a, &PlanAyari::default()).is_err());
    }

    // ---- yazma ve hedef güvenliği ----
    #[test]
    fn v29_dosya_yaz_dogru_icerik_ve_sha() {
        let (d, mut a) = ac(uret(vec![G::Dosya("x/a.txt", b"icerik".to_vec())]));
        let p = plan_cikar(&mut a, &PlanAyari::default()).unwrap();
        let hedef = d.path().join("cikti.bin");
        let sha = dosya_yaz(&mut a, &p.dosyalar[0], &hedef).unwrap();
        assert_eq!(sha, p.dosyalar[0].sha256);
        assert_eq!(fs::read(&hedef).unwrap(), b"icerik");
    }

    #[test]
    fn v30_dosya_yaz_uyusmazsa_siler() {
        let (d, mut a) = ac(uret(vec![G::Dosya("a.txt", b"icerik".to_vec())]));
        let mut p = plan_cikar(&mut a, &PlanAyari::default()).unwrap();
        p.dosyalar[0].sha256 = "0".repeat(64);
        let hedef = d.path().join("cikti.bin");
        assert!(dosya_yaz(&mut a, &p.dosyalar[0], &hedef).is_err());
        assert!(!hedef.exists());
        p.dosyalar[0].boyut = 2;
        assert!(dosya_yaz(&mut a, &p.dosyalar[0], &hedef).is_err());
        assert!(!hedef.exists());
    }

    #[test]
    fn v31_guvenli_hedef_normal_ve_kacis() {
        let d = tempfile::tempdir().unwrap();
        assert_eq!(guvenli_hedef(d.path(), "a/b.txt").unwrap(), d.path().join("a").join("b.txt"));
        assert!(guvenli_hedef(d.path(), "../x").is_err());
        assert!(guvenli_hedef(d.path(), "C:/x").is_err());
        assert!(guvenli_hedef(d.path(), "").is_err());
    }

    #[test]
    fn v32_hedefteki_baglanti_reddedilir() {
        let d = tempfile::tempdir().unwrap();
        let disari = tempfile::tempdir().unwrap();
        let kok = d.path().join("oyun");
        fs::create_dir_all(&kok).unwrap();
        // Windows'ta junction yerine symlink için ayrıcalık gerekebilir; olmazsa `mklink /J` ile junction dene.
        let baglanti = kok.join("Data");
        let kuruldu = {
            #[cfg(windows)]
            {
                std::process::Command::new("cmd")
                    .args(["/C", "mklink", "/J"])
                    .arg(&baglanti)
                    .arg(disari.path())
                    .output()
                    .map(|o| o.status.success())
                    .unwrap_or(false)
            }
            #[cfg(not(windows))]
            {
                std::os::unix::fs::symlink(disari.path(), &baglanti).is_ok()
            }
        };
        if !kuruldu {
            eprintln!("bağlantı kurulamadı, test atlandı");
            return;
        }
        assert!(matches!(guvenli_hedef(&kok, "Data/tr.json"), Err(PlanHatasi::Symlink(_))));
        assert!(guvenli_hedef(&kok, "Baska/tr.json").is_ok());
    }
}
