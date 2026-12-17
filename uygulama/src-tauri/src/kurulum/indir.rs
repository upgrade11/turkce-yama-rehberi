//! Yama dosyasını güvenle indirir: yalnızca izinli alan adı + https, en çok 3 yönlendirme (her adımda alan adı
//! yine denetlenir), akışlı yazım, boyut sınırı, `.part` + `Range` ile devam, SHA-256 doğrulaması.
//! Ağ `Getirici` ile soyutlanır; testlerde sahtesi kullanılır.
use sha2::{Digest, Sha256};
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

/// Programa gömülü izinli alan adları. Katalog bu listeyi genişletemez (şema deseniyle AYNI tutulmalı).
/// `github.com` + `*.githubusercontent.com`: GitHub Releases üzerinden dağıtım için GEÇİCİ;
/// Cloudflare R2'ye geçilince geri alınacak (bkz. SEMA_NOTLARI.md, veri/DAGITIM_ARASTIRMA.md).
/// Not: release varlıkları artık `release-assets.githubusercontent.com`'a 302 veriyor
/// (eski adrese de yedek olarak korundu).
/// `cdn.makineceviri.org`: Makine Çeviri .makine paketleri için CDN.
pub const IZINLI_ALANLAR: &[&str] = &[
    "dosya.turkceyama.invalid",
    "github.com",
    "objects.githubusercontent.com",
    "release-assets.githubusercontent.com",
    "cdn.makineceviri.org",
];
pub const EN_COK_YONLENDIRME: u32 = 3;
pub const VERI_ZAMAN_ASIMI_SN: u64 = 60;
pub const MUTLAK_BOYUT_SINIRI: u64 = 2 * 1024 * 1024 * 1024;

#[derive(Debug, PartialEq, Eq)]
pub enum IndirHata {
    AdresGecersiz,
    AlanAdiIzinsiz,
    CokYonlendirme,
    BoyutGecersiz,
    BoyutAsildi,
    Eksik,
    Bozuk,
    Iptal,
    Ag(String),
    Disk(String),
}

impl IndirHata {
    pub fn kod(&self) -> &'static str {
        match self {
            Self::AdresGecersiz | Self::AlanAdiIzinsiz | Self::CokYonlendirme => "adres_izinsiz",
            Self::BoyutGecersiz | Self::BoyutAsildi => "boyut_asildi",
            Self::Eksik | Self::Ag(_) => "indirme_basarisiz",
            Self::Bozuk => "dosya_bozuk",
            Self::Iptal => "iptal",
            Self::Disk(_) => "disk_hatasi",
        }
    }
    pub fn mesaj(&self) -> String {
        match self {
            Self::AdresGecersiz | Self::AlanAdiIzinsiz | Self::CokYonlendirme => {
                "Yama dosyasının adresi güvenli kaynaklar listesinde değil, indirilmedi.".into()
            }
            Self::BoyutGecersiz | Self::BoyutAsildi => "Dosya beklenenden büyük çıktı, indirme durduruldu.".into(),
            Self::Eksik | Self::Ag(_) => {
                "İndirme tamamlanamadı. İnternet bağlantınızı kontrol edip tekrar deneyin.".into()
            }
            Self::Bozuk => "Dosya bozuk indi, tekrar deneyin.".into(),
            Self::Iptal => "İndirme iptal edildi.".into(),
            Self::Disk(_) => "İndirilen dosya diske yazılamadı. Boş yer ve yazma iznini kontrol edin.".into(),
        }
    }
}

/// Adres kuralı: `https://<izinli-alan>/<yol>`; kullanıcı adı, port, `?`, `#`, boşluk/kontrol karakteri yok.
pub fn adres_izinli(url: &str) -> Result<(), IndirHata> {
    let Some(govde) = url.strip_prefix("https://") else { return Err(IndirHata::AdresGecersiz) };
    if url.chars().any(|c| c.is_whitespace() || c.is_control() || c == '\\' || c == '?' || c == '#') {
        return Err(IndirHata::AdresGecersiz);
    }
    let (sunucu, yol) = govde.split_once('/').unwrap_or((govde, ""));
    if sunucu.is_empty() || sunucu.contains('@') || sunucu.contains(':') {
        return Err(IndirHata::AdresGecersiz);
    }
    if !IZINLI_ALANLAR.iter().any(|a| a.eq_ignore_ascii_case(sunucu)) {
        return Err(IndirHata::AlanAdiIzinsiz);
    }
    if yol.is_empty() || yol.split('/').any(|p| p.is_empty() || p == "." || p == "..") {
        return Err(IndirHata::AdresGecersiz);
    }
    Ok(())
}

/// Yönlendirme HEDEFİ denetimi (gevşek): `?` ve `#` serbest — GitHub release varlıkları imzalı
/// adrese 302 ile yönlenir (X-Amz-Signature vb. sorgu parametreleri taşır). Diğer kurallar
/// `adres_izinli` ile aynı: https, izinli alan adı, kullanıcı adı/port yok, boşluk/kontrol/`\ yasak.
fn yonlendirme_izinli(url: &str) -> Result<(), IndirHata> {
    let Some(govde) = url.strip_prefix("https://") else { return Err(IndirHata::AdresGecersiz) };
    if url.chars().any(|c| c.is_whitespace() || c.is_control() || c == '\\') {
        return Err(IndirHata::AdresGecersiz);
    }
    // Sorgu/parça denetimi yapılmaz; yalnızca https + alan adı + yol gövdesi denetlenir.
    let govde = govde.split(['?', '#']).next().unwrap_or("");
    let (sunucu, yol) = govde.split_once('/').unwrap_or((govde, ""));
    if sunucu.is_empty() || sunucu.contains('@') || sunucu.contains(':') {
        return Err(IndirHata::AdresGecersiz);
    }
    if !IZINLI_ALANLAR.iter().any(|a| a.eq_ignore_ascii_case(sunucu)) {
        return Err(IndirHata::AlanAdiIzinsiz);
    }
    if yol.is_empty() || yol.split('/').any(|p| p.is_empty() || p == "." || p == "..") {
        return Err(IndirHata::AdresGecersiz);
    }
    Ok(())
}

/// Yönlendirme hedefi göreli (`/x`) gelirse mevcut adrese göre çözülür.
fn yonlendirme_coz(mevcut: &str, konum: &str) -> String {
    if konum.starts_with('/') {
        let govde = mevcut.strip_prefix("https://").unwrap_or(mevcut);
        let sunucu = govde.split('/').next().unwrap_or("");
        format!("https://{sunucu}{konum}")
    } else {
        konum.to_string()
    }
}

pub enum Yanit {
    Yonlendir(String),
    /// `durum`: 200 (baştan) ya da 206 (kaldığı yerden).
    Icerik { durum: u16, uzunluk: Option<u64>, okuyucu: Box<dyn Read> },
}

pub trait Getirici {
    /// Tek istek; yönlendirmeyi KENDİSİ izlemez. `baslangic` > 0 ise `Range: bytes=baslangic-`.
    fn al(&self, url: &str, baslangic: u64) -> Result<Yanit, IndirHata>;
}

pub struct UreqGetirici;

impl Getirici for UreqGetirici {
    fn al(&self, url: &str, baslangic: u64) -> Result<Yanit, IndirHata> {
        let ajan = ureq::AgentBuilder::new()
            .user_agent("turkce-yama-rehberi")
            .redirects(0)
            .https_only(true)
            .timeout_connect(Duration::from_secs(15))
            .timeout_read(Duration::from_secs(VERI_ZAMAN_ASIMI_SN))
            .build();
        let mut istek = ajan.get(url);
        if baslangic > 0 {
            istek = istek.set("Range", &format!("bytes={baslangic}-"));
        }
        let yonlendirme = |y: ureq::Response| -> Result<Yanit, IndirHata> {
            let k = y.header("Location").ok_or(IndirHata::Eksik)?.to_string();
            Ok(Yanit::Yonlendir(k))
        };
        match istek.call() {
            Ok(y) => {
                let durum = y.status();
                if (300..400).contains(&durum) {
                    return yonlendirme(y);
                }
                let uzunluk = y.header("Content-Length").and_then(|v| v.parse().ok());
                Ok(Yanit::Icerik { durum, uzunluk, okuyucu: Box::new(y.into_reader()) })
            }
            Err(ureq::Error::Status(d, y)) if (300..400).contains(&d) => yonlendirme(y),
            Err(e) => Err(IndirHata::Ag(e.to_string())),
        }
    }
}

type Icerik = (u16, Option<u64>, Box<dyn Read>);

/// Yönlendirmeleri izleyerek (her adımda alan adı denetimiyle) içeriğe ulaşır.
fn getir(g: &dyn Getirici, url: &str, baslangic: u64) -> Result<Icerik, IndirHata> {
    let mut adres = url.to_string();
    for adim in 0..=EN_COK_YONLENDIRME {
        // İlk adres katalogdan gelir: katı denetim. Sonrakiler yönlendirme hedefi: gevşek denetim.
        if adim == 0 {
            adres_izinli(&adres)?;
        } else {
            yonlendirme_izinli(&adres)?;
        }
        match g.al(&adres, baslangic)? {
            Yanit::Icerik { durum, uzunluk, okuyucu } => return Ok((durum, uzunluk, okuyucu)),
            Yanit::Yonlendir(k) => adres = yonlendirme_coz(&adres, &k),
        }
    }
    Err(IndirHata::CokYonlendirme)
}

pub fn sha256_dosya(yol: &Path) -> std::io::Result<String> {
    let mut f = File::open(yol)?;
    let mut h = Sha256::new();
    let mut tampon = vec![0u8; 64 * 1024];
    loop {
        let n = f.read(&mut tampon)?;
        if n == 0 {
            break;
        }
        h.update(&tampon[..n]);
    }
    Ok(h.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

pub fn sha_gecerli(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn disk<T>(r: std::io::Result<T>) -> Result<T, IndirHata> {
    r.map_err(|e| IndirHata::Disk(e.to_string()))
}

/// Tek deneme: `.part` dosyasını `boyut` bayta tamamlar.
fn bir_deneme(
    g: &dyn Getirici,
    url: &str,
    boyut: u64,
    part: &Path,
    iptal: &AtomicBool,
    ilerleme: &mut dyn FnMut(u64, u64),
) -> Result<(), IndirHata> {
    let mut mevcut = fs::metadata(part).map(|m| m.len()).unwrap_or(0);
    if mevcut > boyut {
        disk(fs::remove_file(part))?;
        mevcut = 0;
    }
    if mevcut == boyut {
        return Ok(());
    }
    let (durum, uzunluk, mut okuyucu) = getir(g, url, mevcut)?;
    let mut dosya = if durum == 206 && mevcut > 0 {
        disk(OpenOptions::new().append(true).open(part))?
    } else {
        // Sunucu Range'i yok saydı (200) ya da baştan: baştan yaz.
        mevcut = 0;
        disk(File::create(part))?
    };
    if let Some(u) = uzunluk {
        if mevcut + u > boyut {
            drop(dosya);
            let _ = fs::remove_file(part);
            return Err(IndirHata::BoyutAsildi);
        }
    }
    let mut toplam = mevcut;
    let mut tampon = vec![0u8; 64 * 1024];
    loop {
        if iptal.load(Ordering::Relaxed) {
            return Err(IndirHata::Iptal);
        }
        let n = okuyucu.read(&mut tampon).map_err(|e| IndirHata::Ag(e.to_string()))?;
        if n == 0 {
            break;
        }
        toplam += n as u64;
        if toplam > boyut {
            drop(dosya);
            let _ = fs::remove_file(part);
            return Err(IndirHata::BoyutAsildi);
        }
        disk(dosya.write_all(&tampon[..n]))?;
        ilerleme(toplam, boyut);
    }
    disk(dosya.flush())?;
    disk(dosya.sync_all())?;
    if toplam < boyut {
        Err(IndirHata::Eksik)
    } else {
        Ok(())
    }
}

/// `<dizin>/<sha256>.<uzanti>` üretir. Aynı özetli dosya zaten varsa indirmez. `.part` varsa devam eder.
pub fn indir(
    g: &dyn Getirici,
    url: &str,
    sha256: &str,
    boyut: u64,
    dizin: &Path,
    iptal: &AtomicBool,
    ilerleme: &mut dyn FnMut(u64, u64),
) -> Result<PathBuf, IndirHata> {
    indir_uzantili(g, url, sha256, boyut, dizin, "zip", iptal, ilerleme)
}

/// `indir` ile aynı; yalnızca hedef dosya uzantısı farklıdır (makine paketleri `.makine`).
pub fn indir_uzantili(
    g: &dyn Getirici,
    url: &str,
    sha256: &str,
    boyut: u64,
    dizin: &Path,
    uzanti: &str,
    iptal: &AtomicBool,
    ilerleme: &mut dyn FnMut(u64, u64),
) -> Result<PathBuf, IndirHata> {
    adres_izinli(url)?;
    if !sha_gecerli(sha256) {
        return Err(IndirHata::Bozuk);
    }
    if boyut == 0 || boyut > MUTLAK_BOYUT_SINIRI {
        return Err(IndirHata::BoyutGecersiz);
    }
    disk(fs::create_dir_all(dizin))?;
    let son = dizin.join(format!("{sha256}.{uzanti}"));
    let part = dizin.join(format!("{sha256}.{uzanti}.part"));
    if son.exists() {
        if disk(sha256_dosya(&son))? == sha256 {
            return Ok(son);
        }
        disk(fs::remove_file(&son))?;
    }
    // 1 yeniden deneme (ağ kopması / eksik veri); iptal ve boyut aşımı yeniden denenmez.
    let mut sonuc = bir_deneme(g, url, boyut, &part, iptal, ilerleme);
    if matches!(sonuc, Err(IndirHata::Ag(_)) | Err(IndirHata::Eksik)) {
        sonuc = bir_deneme(g, url, boyut, &part, iptal, ilerleme);
    }
    sonuc?;
    if disk(sha256_dosya(&part))? != sha256 {
        let _ = fs::remove_file(&part);
        return Err(IndirHata::Bozuk);
    }
    disk(fs::rename(&part, &son))?;
    Ok(son)
}

#[cfg(test)]
mod testler {
    use super::*;
    use std::cell::RefCell;
    use std::io::Cursor;

    const A: &str = "https://dosya.turkceyama.invalid/ekip/yama-1.zip";

    fn sha(b: &[u8]) -> String {
        Sha256::digest(b).iter().map(|x| format!("{x:02x}")).collect()
    }
    fn veri(n: usize) -> Vec<u8> {
        (0..n).map(|i| (i * 7 % 251) as u8).collect()
    }

    /// Sahte sunucu: `range` açıksa 206 verir; kapalıysa hep 200. `kes`: ilk istekte bu kadar bayttan sonra kopar.
    struct Sahte {
        icerik: Vec<u8>,
        range: bool,
        kes: RefCell<Option<usize>>,
        istekler: RefCell<Vec<(String, u64)>>,
        yonlendir: Vec<(String, String)>,
        uzunluk_yalan: Option<u64>,
    }
    impl Sahte {
        fn yeni(icerik: Vec<u8>) -> Self {
            Self {
                icerik,
                range: true,
                kes: RefCell::new(None),
                istekler: RefCell::new(vec![]),
                yonlendir: vec![],
                uzunluk_yalan: None,
            }
        }
    }
    struct Koparan {
        v: Cursor<Vec<u8>>,
        kalan: usize,
    }
    impl Read for Koparan {
        fn read(&mut self, b: &mut [u8]) -> std::io::Result<usize> {
            if self.kalan == 0 {
                return Err(std::io::Error::new(std::io::ErrorKind::TimedOut, "kesildi"));
            }
            let sinir = b.len().min(self.kalan);
            let n = self.v.read(&mut b[..sinir])?;
            self.kalan -= n;
            Ok(n)
        }
    }
    impl Getirici for Sahte {
        fn al(&self, url: &str, baslangic: u64) -> Result<Yanit, IndirHata> {
            self.istekler.borrow_mut().push((url.to_string(), baslangic));
            if let Some((_, hedef)) = self.yonlendir.iter().find(|(k, _)| k == url) {
                return Ok(Yanit::Yonlendir(hedef.clone()));
            }
            let (durum, bas) = if baslangic > 0 && self.range { (206, baslangic as usize) } else { (200, 0) };
            let parca = self.icerik[bas..].to_vec();
            let uzunluk = self.uzunluk_yalan.or(Some(parca.len() as u64));
            let kes = self.kes.borrow_mut().take();
            let okuyucu: Box<dyn Read> = match kes {
                Some(k) => Box::new(Koparan { v: Cursor::new(parca), kalan: k }),
                None => Box::new(Cursor::new(parca)),
            };
            Ok(Yanit::Icerik { durum, uzunluk, okuyucu })
        }
    }

    fn calistir(g: &Sahte, d: &Path, sha: &str, boyut: u64) -> Result<PathBuf, IndirHata> {
        indir(g, A, sha, boyut, d, &AtomicBool::new(false), &mut |_, _| {})
    }

    #[test]
    fn adres_kurallari() {
        assert!(adres_izinli(A).is_ok());
        for k in [
            "http://dosya.turkceyama.invalid/a.zip",
            "https://baska.example/a.zip",
            "https://dosya.turkceyama.invalid.evil.com/a.zip",
            "https://evil.com/dosya.turkceyama.invalid/a.zip",
            "https://dosya.turkceyama.invalid@evil.com/a.zip",
            "https://dosya.turkceyama.invalid:8443/a.zip",
            "https://dosya.turkceyama.invalid/a.zip?x=1",
            "https://dosya.turkceyama.invalid/a/../b.zip",
            "https://dosya.turkceyama.invalid/",
            "https://dosya.turkceyama.invalid",
            "https://dosya.turkceyama.invalid/a b.zip",
            "ftp://dosya.turkceyama.invalid/a.zip",
        ] {
            assert!(adres_izinli(k).is_err(), "{k}");
        }
    }

    #[test]
    fn tam_indirme_ve_sha() {
        let d = tempfile::tempdir().unwrap();
        let v = veri(300_000);
        let g = Sahte::yeni(v.clone());
        let yol = calistir(&g, d.path(), &sha(&v), v.len() as u64).unwrap();
        assert_eq!(fs::read(&yol).unwrap(), v);
        assert!(!d.path().join(format!("{}.zip.part", sha(&v))).exists());
    }

    #[test]
    fn sha_tutmazsa_silinir() {
        let d = tempfile::tempdir().unwrap();
        let g = Sahte::yeni(veri(1000));
        assert_eq!(calistir(&g, d.path(), &sha(b"baska"), 1000), Err(IndirHata::Bozuk));
        assert_eq!(fs::read_dir(d.path()).unwrap().count(), 0);
    }

    #[test]
    fn boyut_asilirsa_kesilir_uzunluk_yalan_soylese_bile() {
        let d = tempfile::tempdir().unwrap();
        let v = veri(5000);
        let mut g = Sahte::yeni(v.clone());
        g.uzunluk_yalan = Some(100);
        assert_eq!(calistir(&g, d.path(), &sha(&v), 1000), Err(IndirHata::BoyutAsildi));
        assert_eq!(fs::read_dir(d.path()).unwrap().count(), 0);
    }

    #[test]
    fn content_length_buyukse_hic_yazmaz() {
        let d = tempfile::tempdir().unwrap();
        let v = veri(5000);
        let g = Sahte::yeni(v.clone());
        assert_eq!(calistir(&g, d.path(), &sha(&v), 1000), Err(IndirHata::BoyutAsildi));
        assert_eq!(fs::read_dir(d.path()).unwrap().count(), 0);
    }

    #[test]
    fn kopma_sonrasi_range_ile_devam() {
        let d = tempfile::tempdir().unwrap();
        let v = veri(200_000);
        let g = Sahte::yeni(v.clone());
        *g.kes.borrow_mut() = Some(70_000);
        let yol = calistir(&g, d.path(), &sha(&v), v.len() as u64).unwrap();
        assert_eq!(fs::read(&yol).unwrap(), v);
        let istek = g.istekler.borrow();
        assert_eq!(istek.len(), 2);
        assert_eq!(istek[0].1, 0);
        assert_eq!(istek[1].1, 70_000, "ikinci istek kaldığı yerden olmalı");
    }

    #[test]
    fn onceki_part_varsa_devam_eder() {
        let d = tempfile::tempdir().unwrap();
        let v = veri(100_000);
        fs::write(d.path().join(format!("{}.zip.part", sha(&v))), &v[..40_000]).unwrap();
        let g = Sahte::yeni(v.clone());
        let yol = calistir(&g, d.path(), &sha(&v), v.len() as u64).unwrap();
        assert_eq!(fs::read(&yol).unwrap(), v);
        assert_eq!(g.istekler.borrow()[0].1, 40_000);
    }

    #[test]
    fn sunucu_range_yok_sayarsa_bastan_baslar() {
        let d = tempfile::tempdir().unwrap();
        let v = veri(100_000);
        fs::write(d.path().join(format!("{}.zip.part", sha(&v))), &v[..40_000]).unwrap();
        let mut g = Sahte::yeni(v.clone());
        g.range = false;
        let yol = calistir(&g, d.path(), &sha(&v), v.len() as u64).unwrap();
        assert_eq!(fs::read(&yol).unwrap(), v, "iki kez eklenip bozulmamalı");
    }

    #[test]
    fn buyuk_part_silinip_baslanir() {
        let d = tempfile::tempdir().unwrap();
        let v = veri(1000);
        fs::write(d.path().join(format!("{}.zip.part", sha(&v))), veri(5000)).unwrap();
        let g = Sahte::yeni(v.clone());
        assert!(calistir(&g, d.path(), &sha(&v), 1000).is_ok());
    }

    #[test]
    fn ayni_sha_zaten_varsa_atlar() {
        let d = tempfile::tempdir().unwrap();
        let v = veri(1000);
        fs::write(d.path().join(format!("{}.zip", sha(&v))), &v).unwrap();
        let g = Sahte::yeni(v.clone());
        assert!(calistir(&g, d.path(), &sha(&v), 1000).is_ok());
        assert!(g.istekler.borrow().is_empty());
    }

    #[test]
    fn bozuk_hazir_dosya_yeniden_indirilir() {
        let d = tempfile::tempdir().unwrap();
        let v = veri(1000);
        fs::write(d.path().join(format!("{}.zip", sha(&v))), b"cop").unwrap();
        let g = Sahte::yeni(v.clone());
        let yol = calistir(&g, d.path(), &sha(&v), 1000).unwrap();
        assert_eq!(fs::read(yol).unwrap(), v);
    }

    #[test]
    fn yonlendirme_izinli_alanda_calisir() {
        let d = tempfile::tempdir().unwrap();
        let v = veri(1000);
        let mut g = Sahte::yeni(v.clone());
        g.yonlendir.push((A.into(), "/ekip/yeni.zip".into()));
        assert!(calistir(&g, d.path(), &sha(&v), 1000).is_ok());
        assert_eq!(g.istekler.borrow()[1].0, "https://dosya.turkceyama.invalid/ekip/yeni.zip");
    }

    /// GitHub Releases: github.com adresi imzalı objects.githubusercontent.com adresine 302 verir.
    /// Yönlendirme hedefinde `?` serbest olmalı; ilk adres ise katı kurala tabi (`?` reddedilir).
    #[test]
    fn imzali_github_yonlendirmesi_kabul_edilir() {
        let d = tempfile::tempdir().unwrap();
        let v = veri(1000);
        let mut g = Sahte::yeni(v.clone());
        let hedef = "https://release-assets.githubusercontent.com/github-production-release-asset/123/abc?sp=r&sig=aeptywBxSdVIu8JT3JGZYbZW9ZHhcKpioNNpuUjPKAg%3D";
        g.yonlendir.push((A.into(), hedef.into()));
        assert!(calistir(&g, d.path(), &sha(&v), 1000).is_ok());
        let istek = g.istekler.borrow();
        assert_eq!(istek[0].0, A);
        assert_eq!(istek[1].0, hedef, "istek imzalı adrese gitmeli");
    }

    #[test]
    fn yonlendirme_izinsiz_alana_reddedilir() {
        let d = tempfile::tempdir().unwrap();
        let mut g = Sahte::yeni(veri(10));
        g.yonlendir.push((A.into(), "https://evil.example/a.zip".into()));
        assert_eq!(calistir(&g, d.path(), &sha(&veri(10)), 10), Err(IndirHata::AlanAdiIzinsiz));
        assert_eq!(g.istekler.borrow().len(), 1, "izinsiz adrese istek gitmemeli");
    }

    #[test]
    fn yonlendirme_httpye_dusurulemez() {
        let d = tempfile::tempdir().unwrap();
        let mut g = Sahte::yeni(veri(10));
        g.yonlendir.push((A.into(), "http://dosya.turkceyama.invalid/a.zip".into()));
        assert_eq!(calistir(&g, d.path(), &sha(&veri(10)), 10), Err(IndirHata::AdresGecersiz));
    }

    #[test]
    fn dort_yonlendirme_fazla() {
        let d = tempfile::tempdir().unwrap();
        let mut g = Sahte::yeni(veri(10));
        let ad = |i: u32| format!("https://dosya.turkceyama.invalid/e/{i}.zip");
        g.yonlendir.push((A.into(), ad(1)));
        for i in 1..=4 {
            g.yonlendir.push((ad(i), ad(i + 1)));
        }
        assert_eq!(calistir(&g, d.path(), &sha(&veri(10)), 10), Err(IndirHata::CokYonlendirme));
    }

    #[test]
    fn uc_yonlendirme_kabul() {
        let d = tempfile::tempdir().unwrap();
        let v = veri(10);
        let mut g = Sahte::yeni(v.clone());
        let ad = |i: u32| format!("https://dosya.turkceyama.invalid/e/{i}.zip");
        g.yonlendir.push((A.into(), ad(1)));
        g.yonlendir.push((ad(1), ad(2)));
        g.yonlendir.push((ad(2), ad(3)));
        assert!(calistir(&g, d.path(), &sha(&v), 10).is_ok());
    }

    #[test]
    fn izinsiz_adres_hic_istek_yapmaz() {
        let d = tempfile::tempdir().unwrap();
        let g = Sahte::yeni(veri(10));
        let r = indir(&g, "https://evil.example/a.zip", &sha(&veri(10)), 10, d.path(), &AtomicBool::new(false), &mut |_, _| {});
        assert_eq!(r, Err(IndirHata::AlanAdiIzinsiz));
        assert!(g.istekler.borrow().is_empty());
    }

    #[test]
    fn iptal_part_birakir() {
        let d = tempfile::tempdir().unwrap();
        let v = veri(300_000);
        let g = Sahte::yeni(v.clone());
        let iptal = AtomicBool::new(false);
        let mut sayac = 0;
        let r = indir(&g, A, &sha(&v), v.len() as u64, d.path(), &iptal, &mut |_, _| {
            sayac += 1;
            if sayac == 2 {
                iptal.store(true, Ordering::Relaxed);
            }
        });
        assert_eq!(r, Err(IndirHata::Iptal));
        assert!(d.path().join(format!("{}.zip.part", sha(&v))).exists());
    }

    #[test]
    fn eksik_veri_iki_denemeden_sonra_hata() {
        let d = tempfile::tempdir().unwrap();
        let g = Sahte::yeni(veri(1000));
        assert_eq!(calistir(&g, d.path(), &sha(&veri(1000)), 2000), Err(IndirHata::Eksik));
        assert_eq!(g.istekler.borrow().len(), 2);
    }

    #[test]
    fn gecersiz_parametreler() {
        let d = tempfile::tempdir().unwrap();
        let g = Sahte::yeni(veri(10));
        assert_eq!(calistir(&g, d.path(), "xyz", 10), Err(IndirHata::Bozuk));
        assert_eq!(calistir(&g, d.path(), &sha(b"a"), 0), Err(IndirHata::BoyutGecersiz));
        assert_eq!(calistir(&g, d.path(), &sha(b"a"), MUTLAK_BOYUT_SINIRI + 1), Err(IndirHata::BoyutGecersiz));
    }

    #[test]
    fn ilerleme_bildirilir() {
        let d = tempfile::tempdir().unwrap();
        let v = veri(200_000);
        let g = Sahte::yeni(v.clone());
        let mut son = 0;
        indir(&g, A, &sha(&v), 200_000, d.path(), &AtomicBool::new(false), &mut |a, _| son = a).unwrap();
        assert_eq!(son, 200_000);
    }
}
