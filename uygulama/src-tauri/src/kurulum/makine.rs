//! Makine (.makine) yamaları: MKPK çözme, zstd/tar açma, adım çalıştırma ve geri alma.
//! Format sözleşmesi: `veri/MAKINE_FORMAT.md`; doğrulanmış prototip: `katalog/makine_ac.py`.
//!
//! Akış (kurulum): `hazirla` paketi geçici klasöre açıp Stored zip üretir → `yedek::kur` zip'i
//! normal yamalar gibi kurar → `adimlari_calistir` yan etkili adımları (silinenler, fontlar,
//! Steam dili, masüstü kısayolları) çalıştırır ve her adımdan sonra kaydı günceller.
//! Akış (kaldırma): `yedek::kaldir_ic` önce `geri_al`'ı çağırır; hepsi idempotenttir.

use serde::{Deserialize, Serialize};
use std::fs;
use std::io::Read as _;
use std::path::{Path, PathBuf};
use zip::write::SimpleFileOptions;
use zip::ZipWriter;

use super::indir::sha256_dosya;
use super::kayit::{atomik_yaz, guvenli_ad, indirilenler, kayit_oku, kayit_yaz, yedek_dosyalari};
use super::zip_plan::{guvenli_hedef, yol_parcala};
use crate::tipler::MakineAdimi;

// ---- hatalar ----

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MakineHatasi {
    /// Dosya çok kısa ya da "MKPK" imzası yok.
    ImzaGecersiz,
    SurumDesteklenmiyor(u8),
    AnahtarGecersiz(String),
    /// AES-GCM etiketi tutmadı: anahtar yanlış ya da içerik bozuk.
    Cozulemedi,
    ZstdBozuk(String),
    TarBozuk(String),
    GecersizYol(String),
    Disk(String),
}

impl MakineHatasi {
    pub fn kod(&self) -> &'static str {
        match self {
            Self::ImzaGecersiz | Self::Cozulemedi | Self::ZstdBozuk(_) | Self::TarBozuk(_) => "makine_bozuk",
            Self::SurumDesteklenmiyor(_) => "makine_surum",
            Self::AnahtarGecersiz(_) => "anahtar_gecersiz",
            Self::GecersizYol(_) => "makine_guvensiz",
            Self::Disk(_) => "disk_hatasi",
        }
    }
    pub fn mesaj(&self) -> String {
        match self {
            Self::ImzaGecersiz | Self::Cozulemedi => "Paket dosyası bozuk görünüyor, kurulmadı.".into(),
            Self::SurumDesteklenmiyor(v) => format!("Bu paketin sürümü (v{v}) desteklenmiyor; programı güncelleyin."),
            Self::AnahtarGecersiz(a) => format!("Makine anahtarı kullanılamıyor ({a})."),
            Self::ZstdBozuk(_) | Self::TarBozuk(_) => "Paket arşivi bozuk görünüyor, kurulmadı.".into(),
            Self::GecersizYol(y) => format!("Paket içinde geçersiz bir yol var: {y}."),
            Self::Disk(d) => format!("Disk hatası: {d}"),
        }
    }
}

fn disk<T>(r: std::io::Result<T>) -> Result<T, MakineHatasi> {
    r.map_err(|e| MakineHatasi::Disk(e.to_string()))
}

impl From<std::io::Error> for MakineHatasi {
    fn from(e: std::io::Error) -> Self {
        Self::Disk(e.to_string())
    }
}

// ---- kayıt (journal) ----

/// Silinen bir oyun dosyasının yedeği. `ad`, `yedek_dosyalari/silinenler/` altındaki dosya adıdır.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Silinen {
    /// Oyun klasörüne göre göreli, `/` ile.
    pub yol: String,
    pub ad: String,
    pub sha256: String,
}

/// Steam ACF'de değiştirilen dil. `eski == None`: satır yoktu; geri almada satır silinir.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SteamDili {
    pub appid: u32,
    pub eski: Option<String>,
}

/// Oyun-göreli yeniden adlandırma (eski → yeni).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Rename {
    pub eski: String,
    pub yeni: String,
}

/// Makine adımlarının yan etkileri. Zip yamalarında `kurulum.json`'da yok; makinede her
/// yan etkili adımdan sonra güncellenir (elektrik kesintisine dayanıklılık).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct MakineKayit {
    #[serde(default)]
    pub silinenler: Vec<Silinen>,
    #[serde(default)]
    pub fontlar: Vec<String>,
    #[serde(default)]
    pub steam_dilleri: Vec<SteamDili>,
    #[serde(default)]
    pub yeniden_adlar: Vec<Rename>,
    #[serde(default)]
    pub masustuler: Vec<String>,
    /// installFont adımlarında kullanılan font dizini; None → geri almada sistem varsayılanı.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub font_dizini: Option<String>,
    /// copyToDesktop adımlarında kullanılan masaüstü dizini; None → geri almada registry/USERPROFILE.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub masaustu: Option<String>,
    /// setSteamLanguage adımlarında kullanılan Steam kök dizini; None → geri almada registry.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub steam_dizini: Option<String>,
}

// ---- paket çözme ----

/// `makine-anahtar.txt` içeriğini 32 baytlık anahtara çevirir: 64 hex karakter ya da ham 32 bayt.
pub fn anahtar_yukle(icerik: &[u8]) -> Result<[u8;32], MakineHatasi> {
    let t: Vec<u8> = icerik.iter().copied().filter(|b| !b.is_ascii_whitespace()).collect();
    if t.len() == 64 && t.iter().all(|b| b.is_ascii_hexdigit()) {
        let mut anahtar = [0u8; 32];
        for (i, c) in t.chunks(2).enumerate() {
            let h = |b: u8| if b.is_ascii_digit() { b - b'0' } else { (b | 0x20) - b'a' + 10 };
            anahtar[i] = h(c[0]) * 16 + h(c[1]);
        }
        return Ok(anahtar);
    }
    if t.len() == 32 {
        let mut anahtar = [0u8; 32];
        anahtar.copy_from_slice(&t);
        return Ok(anahtar);
    }
    Err(MakineHatasi::AnahtarGecersiz("64 hex karakter ya da 32 bayt olmalı".into()))
}

/// Depodaki sabit anahtar (MAKINE_FORMAT.md §3). Derlemeye gömülür; runtime dosyası gerekmez.
const ANAHTAR_KAYNAK: &str = include_str!("../../../../veri/makine-anahtar.txt");

pub fn gercek_anahtar() -> Result<[u8;32], MakineHatasi> {
    anahtar_yukle(ANAHTAR_KAYNAK.as_bytes())
}

/// MKPK kaplamasını çözer; düz zstd(tar) baytlarını döndürür.
/// v1: [MKPK][0x01][nonce 12B][AES-256-GCM ct+tag], AAD=b"MKPK"; v2: [MKPK][0x02][zstd(tar)].
pub fn mkpk_coz(mkpk: &[u8], anahtar: Option<&[u8;32]>) -> Result<Vec<u8>, MakineHatasi> {
    if mkpk.len() < 33 || &mkpk[..4] != b"MKPK" {
        return Err(MakineHatasi::ImzaGecersiz);
    }
    let ham = match mkpk[4] {
        1 => {
            use aes_gcm::aead::{Aead, KeyInit as _, Payload};
            let anahtar = anahtar.ok_or_else(|| {
                MakineHatasi::AnahtarGecersiz("v1 paket için anahtar gerekli".into())
            })?;
            let sifreleyici = aes_gcm::Aes256Gcm::new(aes_gcm::Key::<aes_gcm::Aes256Gcm>::from_slice(anahtar));
            let nonce = aes_gcm::aead::Nonce::<aes_gcm::Aes256Gcm>::from_slice(&mkpk[5..17]);
            sifreleyici
                .decrypt(nonce, Payload { msg: &mkpk[17..], aad: b"MKPK" })
                .map_err(|_| MakineHatasi::Cozulemedi)?
        }
        2 => mkpk[5..].to_vec(),
        d => return Err(MakineHatasi::SurumDesteklenmiyor(d)),
    };
    if !ham.starts_with(&[0x28, 0xb5, 0x2f, 0xfd]) {
        // Anahtar yanlışsa GCM zaten hata verir; bu kontrol v2'de bozuk dosyayı yakalar.
        return Err(MakineHatasi::Cozulemedi);
    }
    Ok(ham)
}

const ZSTD_SINIR: u64 = 8 * 1024 * 1024 * 1024; // Python prototipindeki max_output_size karşılığı.

/// zstd frame'ini çözer (ruzstd encoder'ı yok; test frame'leri Python ile üretilir).
pub fn zstd_coze(frame: &[u8]) -> Result<Vec<u8>, MakineHatasi> {
    let mut cozucu = ruzstd::StreamingDecoder::new(std::io::BufReader::new(frame))
        .map_err(|e| MakineHatasi::ZstdBozuk(e.to_string()))?;
    let mut cikti = Vec::new();
    std::io::copy(&mut cozucu.by_ref().take(ZSTD_SINIR + 1), &mut cikti)
        .map_err(|e| MakineHatasi::ZstdBozuk(e.to_string()))?;
    if cikti.len() as u64 > ZSTD_SINIR {
        return Err(MakineHatasi::ZstdBozuk("8 GiB sınır aşıldı".into()));
    }
    Ok(cikti)
}

/// zstd(tar) içeriğini `cikti` klasörüne açar; açılan dosya sayısını döndürür.
/// Symlink/hardlink atlanır (Windows uyumu); her girdinin yolu `yol_parcala` ile denetlenir.
pub fn tar_ac(tar_bayt: &[u8], cikti: &Path) -> Result<usize, MakineHatasi> {
    let mut arsiv = tar::Archive::new(std::io::Cursor::new(tar_bayt));
    let mut sayac = 0;
    for girdi in arsiv.entries().map_err(|e| MakineHatasi::TarBozuk(e.to_string()))? {
        let mut girdi = girdi.map_err(|e| MakineHatasi::TarBozuk(e.to_string()))?;
        let tur = girdi.header().entry_type();
        if tur.is_symlink() || tur.is_hard_link() {
            continue;
        }
        let ad = girdi
            .header()
            .path()
            .map_err(|e| MakineHatasi::TarBozuk(e.to_string()))?
            .to_string_lossy()
            .replace('\\', "/");
        let ad = ad.trim_end_matches('/');
        if ad.is_empty() || ad == "." {
            continue;
        }
        let parcalar = yol_parcala(ad).map_err(|_| MakineHatasi::GecersizYol(ad.to_string()))?;
        let birlesik: PathBuf = parcalar.iter().collect();
        let hedef = cikti.join(birlesik);
        if tur.is_dir() {
            disk(fs::create_dir_all(&hedef))?;
        } else {
            if let Some(p) = hedef.parent() {
                disk(fs::create_dir_all(p))?;
            }
            let mut f = disk(fs::File::create(&hedef))?;
            std::io::copy(&mut girdi, &mut f).map_err(|e| MakineHatasi::TarBozuk(e.to_string()))?;
            sayac += 1;
        }
    }
    Ok(sayac)
}

// ---- hazırlık: paket → geçici klasör + Stored zip ----

pub struct Hazirlik {
    /// `yedek::kur`'un okuyacağı, plan denetiminden geçecek zip.
    pub zip_yolu: PathBuf,
    /// Adım adımlarının kaynak dosyalarını bulduğu klasör (akis kurulumdan sonra siler).
    pub kok: PathBuf,
}

/// .makine paketini çözer ve Stored zip üretir. Çıktılar `indirilenler/_gecici/` altındadır;
/// önceki kalıntılar temizlenir.
pub fn hazirla(veri: &Path, paket: &Path, yama_id: &str) -> Result<Hazirlik, MakineHatasi> {
    let gecici = indirilenler(veri).join("_gecici");
    let ad = guvenli_ad(yama_id);
    let kok = gecici.join(format!("makine_{ad}"));
    let zip_yolu = gecici.join(format!("makine_{ad}.zip"));
    let _ = fs::remove_dir_all(&kok);
    let _ = fs::remove_file(&zip_yolu);
    disk(fs::create_dir_all(&gecici))?;
    disk(fs::create_dir_all(&kok))?;

    let mkpk = disk(fs::read(paket))?;
    let anahtar = if mkpk.get(4) == Some(&1) { Some(gercek_anahtar()?) } else { None };
    let ham = mkpk_coz(&mkpk, anahtar.as_ref())?;
    let tar_bayt = zstd_coze(&ham)?;
    tar_ac(&tar_bayt, &kok)?;

    let mut dosyalar = Vec::new();
    topla_dosyalar(&kok, &mut dosyalar)?;
    dosyalar.sort();
    let f = disk(fs::File::create(&zip_yolu))?;
    let mut yazar = ZipWriter::new(f);
    for d in &dosyalar {
        let goreli = d
            .strip_prefix(&kok)
            .unwrap_or(d.as_path())
            .to_string_lossy()
            .replace('\\', "/");
        yazar
            .start_file(goreli, SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored))
            .map_err(|e| MakineHatasi::Disk(e.to_string()))?;
        let mut icerik = disk(fs::File::open(d))?;
        std::io::copy(&mut icerik, &mut yazar).map_err(|e| MakineHatasi::Disk(e.to_string()))?;
    }
    yazar.finish().map_err(|e| MakineHatasi::Disk(e.to_string()))?;
    Ok(Hazirlik { zip_yolu, kok })
}

fn topla_dosyalar(dizin: &Path, cikti: &mut Vec<PathBuf>) -> std::io::Result<()> {
    for girdi in fs::read_dir(dizin)? {
        let g = girdi?;
        let tur = g.file_type()?;
        if tur.is_symlink() {
            continue;
        }
        if tur.is_dir() {
            topla_dosyalar(&g.path(), cikti)?;
        } else {
            cikti.push(g.path());
        }
    }
    Ok(())
}

// ---- adım çalıştırma ----

/// Adımların çalıştığı ortam. Üretimde `Ortam::uret`; testler özel klasörler enjekte eder.
pub struct Ortam<'a> {
    pub oyun_klasoru: &'a Path,
    pub paket_kok: &'a Path,
    /// Yedek klasörü (`silinenler` buraya yazılır; kayıt güncellemesi de buradadır).
    pub yedek: &'a Path,
    pub steam_appid: Option<u32>,
    /// None → sistem varsayılanı (LOCALAPPDATA altındaki Windows Fonts).
    pub font_dizini: Option<&'a Path>,
    /// None → registry / USERPROFILE masaüstü.
    pub masaustu: Option<&'a Path>,
    /// Some(dizin) → appmanifest dosyaları doğrudan burada (test); None → registry'den Steam kökü.
    pub steam_dizin: Option<&'a Path>,
}

impl<'a> Ortam<'a> {
    pub fn uret(oyun_klasoru: &'a Path, paket_kok: &'a Path, yedek: &'a Path, steam_appid: Option<u32>) -> Self {
        Self { oyun_klasoru, paket_kok, yedek, steam_appid, font_dizini: None, masaustu: None, steam_dizin: None }
    }
}

/// Yan etkili adımları sırayla çalıştırır ve kaydı her adımdan sonra günceller.
/// Bilinmeyen action / eksik kaynak → log + atla (soft); disk hatası → `MakineHatasi::Disk` (sert).
pub fn adimlari_calistir(o: &Ortam, adimlar: &[MakineAdimi]) -> Result<MakineKayit, MakineHatasi> {
    let mut m = MakineKayit::default();
    for adim in adimlar {
        match adim.action.as_str() {
            "copy" | "copyFile" => kopyala(o, adim)?,
            "copyDir" => dizin_kopyala_adim(o, adim)?,
            "overlay" => {} // dosyalar zaten zip planıyla yazıldı
            "delete" => sil(o, adim, &mut m)?,
            "run" => calistir(o, adim),
            "installFont" => font_yukle(o, adim, &mut m)?,
            "setSteamLanguage" => steam_dili_ayarla(o, adim, &mut m)?,
            "copyToDesktop" => masaustuna_kopyala(o, adim, &mut m)?,
            "rename" => yeniden_adla(o, adim, &mut m)?,
            baskasi => log::warn!("Bilinmeyen makine adımı atlandı: {baskasi}"),
        }
        // Elektrik kesintisine dayanıklılık: her adımdan sonra kaydı güncelle.
        if let Ok(mut k) = kayit_oku(o.yedek) {
            k.makine = Some(m.clone());
            let _ = kayit_yaz(&o.yedek, &k);
        }
    }
    Ok(m)
}

fn soft(adim: &str, mesaj: String) {
    log::warn!("makine adımı atlandı ({adim}): {mesaj}");
}

/// Paket-göreli `src` dosyasını oyun-göreli `dest`e kopyalar (doğrulamalı).
fn kopyala(o: &Ortam, a: &MakineAdimi) -> Result<(), MakineHatasi> {
    let (Some(src), Some(dest)) = (a.src.as_deref(), a.dest.as_deref()) else {
        soft("copy", "src/dest eksik".into());
        return Ok(());
    };
    let Some(kaynak) = guvenli_hedef(o.paket_kok, src).ok().filter(|p| p.is_file()) else {
        soft("copy", format!("paket içinde yok: {src}"));
        return Ok(());
    };
    let Some(hedef) = guvenli_hedef(o.oyun_klasoru, dest).ok() else {
        soft("copy", format!("geçersiz hedef yolu: {dest}"));
        return Ok(());
    };
    let sha = disk(sha256_dosya(&kaynak))?;
    super::yedek::guvenli_kopyala(&kaynak, &hedef, &sha).map_err(Into::into)
}

fn dizin_kopyala_adim(o: &Ortam, a: &MakineAdimi) -> Result<(), MakineHatasi> {
    let (Some(src), Some(dest)) = (a.src.as_deref(), a.dest.as_deref()) else {
        soft("copyDir", "src/dest eksik".into());
        return Ok(());
    };
    let Some(kaynak) = guvenli_hedef(o.paket_kok, src).ok().filter(|p| p.is_dir()) else {
        soft("copyDir", format!("paket içinde yok: {src}"));
        return Ok(());
    };
    let Some(hedef) = guvenli_hedef(o.oyun_klasoru, dest).ok() else {
        soft("copyDir", format!("geçersiz hedef yolu: {dest}"));
        return Ok(());
    };
    dizin_kopyala(&kaynak, &hedef)
}

fn dizin_kopyala(kaynak: &Path, hedef: &Path) -> Result<(), MakineHatasi> {
    for girdi in disk(fs::read_dir(kaynak))? {
        let g = disk(girdi)?;
        let tur = disk(g.file_type())?;
        if tur.is_symlink() {
            continue; // Windows uyumu: bağlar kopyalanmıyor
        }
        let h = hedef.join(g.file_name());
        if tur.is_dir() {
            disk(fs::create_dir_all(&h))?;
            dizin_kopyala(&g.path(), &h)?;
        } else {
            let sha = disk(sha256_dosya(&g.path()))?;
            super::yedek::guvenli_kopyala(&g.path(), &h, &sha)?;
        }
    }
    Ok(())
}

/// Oyun dosyasını siler; önce `silinenler/` altına yedekler ve kaydedir. Yoksa sessizce geçer.
fn sil(o: &Ortam, a: &MakineAdimi, m: &mut MakineKayit) -> Result<(), MakineHatasi> {
    let Some(dest) = a.dest.as_deref() else {
        soft("delete", "dest eksik".into());
        return Ok(());
    };
    let Some(hedef) = guvenli_hedef(o.oyun_klasoru, dest).ok() else {
        soft("delete", format!("geçersiz hedef yolu: {dest}"));
        return Ok(());
    };
    if !hedef.exists() {
        return Ok(()); // zaten yok: idempotent
    }
    if !hedef.is_file() {
        soft("delete", format!("yalnızca dosyalar silinir, atlandı: {dest}"));
        return Ok(());
    }
    let sha = disk(sha256_dosya(&hedef))?;
    let ad = format!("{}_{}", m.silinenler.len(), guvenli_ad(dest));
    super::yedek::guvenli_kopyala(&hedef, &yedek_dosyalari(o.yedek).join("silinenler").join(&ad), &sha)?;
    disk(fs::remove_file(&hedef))?;
    m.silinenler.push(Silinen { yol: dest.to_string(), ad, sha256: sha });
    Ok(())
}

/// Oyun exe'sini çalıştırır. exe yok / exit != 0 → log + devam (soft).
fn calistir(o: &Ortam, a: &MakineAdimi) {
    let adaylar = [a.exe.as_deref(), a.fallback.as_deref()].into_iter().flatten();
    let mut bulunan: Option<PathBuf> = None;
    for goreli in adaylar {
        if let Some(p) = guvenli_hedef(o.oyun_klasoru, goreli).ok().filter(|p| p.is_file()) {
            bulunan = Some(p);
            break;
        }
    }
    let Some(exe) = bulunan else {
        soft("run", format!("exe bulunamadı: {:?}", a.exe));
        return;
    };
    let wd = match a.work_dir.as_deref() {
        Some("package") => o.paket_kok.to_path_buf(),
        _ => o.oyun_klasoru.to_path_buf(),
    };
    let args = a.args.clone().unwrap_or_default();
    match std::process::Command::new(&exe).args(&args).current_dir(&wd).status() {
        Ok(durum) if !durum.success() => {
            log::warn!("makine adımı run: {exe:?} exit {:?}", durum.code());
        }
        Err(e) => soft("run", format!("{e}")),
        Ok(_) => {}
    }
}

fn fontlar_dizini() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(|l| PathBuf::from(l).join("Microsoft").join("Windows").join("Fonts"))
        .unwrap_or_else(std::env::temp_dir)
}

/// Paket kökündeki font dosyasını Windows Fonts'a kopyalar; adı kaydedilir.
fn font_yukle(o: &Ortam, a: &MakineAdimi, m: &mut MakineKayit) -> Result<(), MakineHatasi> {
    let Some(kaynak_ad) = a.src.as_deref().or(a.language.as_deref()) else {
        soft("installFont", "src/language eksik".into());
        return Ok(());
    };
    let Some(kaynak) = guvenli_hedef(o.paket_kok, kaynak_ad).ok().filter(|p| p.is_file()) else {
        soft("installFont", format!("paket içinde yok: {kaynak_ad}"));
        return Ok(());
    };
    let dizin = o.font_dizini.map(Path::to_path_buf).unwrap_or_else(fontlar_dizini);
    disk(fs::create_dir_all(&dizin))?;
    let Some(ad) = kaynak.file_name().map(|s| s.to_string_lossy().to_string()) else { return Ok(()) };
    let sha = disk(sha256_dosya(&kaynak))?;
    super::yedek::guvenli_kopyala(&kaynak, &dizin.join(&ad), &sha)?;
    m.fontlar.push(ad);
    // Geri alma aynı dizini bulabilsin diye kaydet.
    m.font_dizini = Some(dizin.to_string_lossy().into());
    Ok(())
}

fn steam_kok_ara() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        use winreg::enums::HKEY_LOCAL_MACHINE;
        use winreg::RegKey;
        for alt in [r"SOFTWARE\WOW6432Node\Valve\Steam", r"SOFTWARE\Valve\Steam"] {
            if let Ok(k) = RegKey::predef(HKEY_LOCAL_MACHINE).open_subkey(alt) {
                if let Ok(p) = k.get_value::<String, _>("InstallPath") {
                    let p = PathBuf::from(p);
                    if p.join("steamapps").is_dir() {
                        return Some(p);
                    }
                }
            }
        }
    }
    for d in [
        std::env::var_os("ProgramFiles(x86)").map(|p| PathBuf::from(p).join("Steam")),
        std::env::var_os("ProgramFiles").map(|p| PathBuf::from(p).join("Steam")),
    ]
    .into_iter()
    .flatten()
    {
        if d.join("steamapps").is_dir() {
            return Some(d);
        }
    }
    None
}

fn acf_yolu(o: &Ortam, appid: u32) -> Option<PathBuf> {
    let ad = format!("appmanifest_{appid}.acf");
    match o.steam_dizin {
        Some(d) => Some(d.join(ad)),
        None => steam_kok_ara().map(|k| k.join("steamapps").join(ad)),
    }
}

/// ACF metnindeki `"language"` değerini değiştirir; (yeni_metin, eski_değer) döndürür.
/// Satır yoksa `"appid"` satırından sonraya ekler ve eski = None verir.
fn acf_dili_degistir(icerik: &str, dil: &str) -> (String, Option<String>) {
    let satirlar: Vec<&str> = icerik.lines().collect();
    let mut sonuc = String::new();
    if let Some(pos) = satirlar.iter().position(|s| s.trim_start().starts_with("\"language\"")) {
        let eski = satirlar[pos].split('"').nth(3).map(str::to_string);
        for (i, s) in satirlar.iter().enumerate() {
            if i == pos {
                sonuc.push_str(&format!("        \"language\"        \"{dil}\""));
            } else {
                sonuc.push_str(s);
            }
            sonuc.push('\n');
        }
        return (sonuc, eski);
    }
    let ekleme = format!("        \"language\"        \"{dil}\"\n");
    // "appid" satırının hemen ardına ekle; bulamazsa en sona.
    let mut eklendi = false;
    for s in &satirlar {
        sonuc.push_str(s);
        sonuc.push('\n');
        if !eklendi && s.trim_start().starts_with("\"appid\"") {
            sonuc.push_str(&ekleme);
            eklendi = true;
        }
    }
    if !eklendi {
        sonuc.push_str(&ekleme);
    }
    (sonuc, None)
}

/// ACF'den `"language"` satırını siler (eski değer yoktu demektir).
fn acf_dil_sil(icerik: &str) -> String {
    let mut sonuc = String::new();
    for s in icerik.lines() {
        if !s.trim_start().starts_with("\"language\"") {
            sonuc.push_str(s);
            sonuc.push('\n');
        }
    }
    sonuc
}

/// Steam ACF'deki dili değiştirir; eski değeri kaydedip geri almayı mümkün kılar.
fn steam_dili_ayarla(o: &Ortam, a: &MakineAdimi, m: &mut MakineKayit) -> Result<(), MakineHatasi> {
    let dil = a.language.as_deref().filter(|d| !d.is_empty()).unwrap_or("turkish");
    let Some(appid) = o.steam_appid else {
        soft("setSteamLanguage", "oyunda steam_appid yok".into());
        return Ok(());
    };
    let Some(acf) = acf_yolu(o, appid).filter(|p| p.is_file()) else {
        soft("setSteamLanguage", format!("ACF bulunamadı (appid {appid})"));
        return Ok(());
    };
    let icerik = disk(fs::read_to_string(&acf))?;
    let (yeni, eski) = acf_dili_degistir(&icerik, dil);
    atomik_yaz(&acf, yeni.as_bytes())?;
    m.steam_dilleri.push(SteamDili { appid, eski });
    // Geri alma aynı dizini bulabilsin diye kaydet (registry fallback'i bozulmasın).
    m.steam_dizini = o.steam_dizin.map(|d| d.to_string_lossy().into());
    Ok(())
}

fn masaustu_dizini() -> PathBuf {
    #[cfg(windows)]
    {
        use winreg::enums::HKEY_CURRENT_USER;
        use winreg::RegKey;
        if let Ok(k) = RegKey::predef(HKEY_CURRENT_USER).open_subkey(
            r"Software\Microsoft\Windows\CurrentVersion\Explorer\User Shell Folders",
        ) {
            if let Ok(p) = k.get_value::<String, _>("Desktop") {
                // REG_EXPAND_SZ olabilir: %VAR% yerleşimlerini kendimiz yaparız.
                let mut sonuc = p.clone();
                for (ad, deger) in std::env::vars() {
                    sonuc = sonuc.replace(&format!("%{ad}%"), &deger);
                }
                return PathBuf::from(sonuc);
            }
        }
    }
    std::env::var_os("USERPROFILE")
        .map(|u| PathBuf::from(u).join("Desktop"))
        .unwrap_or_else(std::env::temp_dir)
}

/// Paket içindeki dosyayı masaüstüne kopyalar; adı kaydedilir.
fn masaustuna_kopyala(o: &Ortam, a: &MakineAdimi, m: &mut MakineKayit) -> Result<(), MakineHatasi> {
    let Some(src) = a.src.as_deref() else {
        soft("copyToDesktop", "src eksik".into());
        return Ok(());
    };
    let Some(kaynak) = guvenli_hedef(o.paket_kok, src).ok().filter(|p| p.is_file()) else {
        soft("copyToDesktop", format!("paket içinde yok: {src}"));
        return Ok(());
    };
    let dizin = o.masaustu.map(Path::to_path_buf).unwrap_or_else(masaustu_dizini);
    disk(fs::create_dir_all(&dizin))?;
    let Some(ad) = kaynak.file_name().map(|s| s.to_string_lossy().to_string()) else { return Ok(()) };
    let sha = disk(sha256_dosya(&kaynak))?;
    super::yedek::guvenli_kopyala(&kaynak, &dizin.join(&ad), &sha)?;
    m.masustuler.push(ad);
    // Geri alma aynı dizini bulabilsin diye kaydet.
    m.masaustu = Some(dizin.to_string_lossy().into());
    Ok(())
}

/// Oyun-göreli `src` dosyasını `dest`e yeniden adlandırır.
fn yeniden_adla(o: &Ortam, a: &MakineAdimi, m: &mut MakineKayit) -> Result<(), MakineHatasi> {
    let (Some(eski), Some(yeni)) = (a.src.as_deref(), a.dest.as_deref()) else {
        soft("rename", "src/dest eksik".into());
        return Ok(());
    };
    let (Some(e), Some(y)) = (guvenli_hedef(o.oyun_klasoru, eski).ok(), guvenli_hedef(o.oyun_klasoru, yeni).ok()) else {
        soft("rename", format!("geçersiz yol: {eski} → {yeni}"));
        return Ok(());
    };
    if !e.is_file() {
        // Zaten adlandırılmış ya da hiç yoktu: idempotent geç.
        return Ok(());
    }
    if let Some(p) = y.parent() {
        disk(fs::create_dir_all(p))?;
    }
    disk(fs::rename(&e, &y))?;
    m.yeniden_adlar.push(Rename { eski: eski.to_string(), yeni: yeni.to_string() });
    Ok(())
}

// ---- geri alma (yedek::kaldir_ic çağırır) ----

/// Yan etkileri geri alır. Hepsi idempotenttir; başarısız olanların etiketlerini döndürür.
pub fn geri_al(oyun_klasoru: &Path, yedek: &Path, m: &MakineKayit) -> Vec<String> {
    let mut basarisiz = vec![];

    // 1. Yeniden adlandırmalar (ters sırada): yeni → eski.
    for r in m.yeniden_adlar.iter().rev() {
        match (guvenli_hedef(oyun_klasoru, &r.eski), guvenli_hedef(oyun_klasoru, &r.yeni)) {
            (Ok(e), Ok(y)) => {
                if !y.exists() {
                    continue; // zaten geri alınmış ya da hiç adlandırılmamış: idempotent geç
                }
                if e.exists() {
                    basarisiz.push(format!("rename:{}", r.yeni));
                    continue;
                }
                if let Err(err) = (|| -> std::io::Result<()> {
                    if let Some(p) = e.parent() {
                        fs::create_dir_all(p)?;
                    }
                    fs::rename(&y, &e)
                })() {
                    log::warn!("geri_al rename başarısız ({} → {}): {err}", r.yeni, r.eski);
                    basarisiz.push(format!("rename:{}", r.yeni));
                }
            }
            _ => basarisiz.push(format!("rename:{}", r.yeni)),
        }
    }

    // 2. Masüstü kısayolları.
    let masaustu = m.masaustu.as_deref().map(PathBuf::from).unwrap_or_else(masaustu_dizini);
    for ad in &m.masustuler {
        let yol = masaustu.join(ad);
        if yol.exists() && fs::remove_file(&yol).is_err() {
            basarisiz.push(format!("masustusu:{ad}"));
        }
    }

    // 3. Kurulan fontlar.
    let font_dizini = m.font_dizini.as_deref().map(PathBuf::from).unwrap_or_else(fontlar_dizini);
    for ad in &m.fontlar {
        let yol = font_dizini.join(ad);
        if yol.exists() && fs::remove_file(&yol).is_err() {
            basarisiz.push(format!("font:{ad}"));
        }
    }

    // 4. Steam dili. ACF yoksa sessiz geç (Steam kurulu olmayabilir).
    let ortam = Ortam {
        oyun_klasoru,
        paket_kok: Path::new("."),
        yedek,
        steam_appid: None,
        font_dizini: None,
        masaustu: None,
        steam_dizin: m.steam_dizini.as_deref().map(Path::new),
    };
    for s in &m.steam_dilleri {
        let Some(acf) = acf_yolu(&ortam, s.appid).filter(|p| p.is_file()) else { continue };
        let r = (|| -> std::io::Result<()> {
            let icerik = fs::read_to_string(&acf)?;
            let yeni = match &s.eski {
                Some(eski) => acf_dili_degistir(&icerik, eski).0,
                None => acf_dil_sil(&icerik),
            };
            atomik_yaz(&acf, yeni.as_bytes())
        })();
        if r.is_err() {
            basarisiz.push(format!("steam:{}", s.appid));
        }
    }

    // 5. Silinen dosyaları geri koy.
    for sil in &m.silinenler {
        let hedef = match guvenli_hedef(oyun_klasoru, &sil.yol) {
            Ok(h) => h,
            Err(_) => {
                basarisiz.push(sil.yol.clone());
                continue;
            }
        };
        if hedef.exists() {
            continue; // kullanıcı geri koymuş ya da oyun geri getirmiş
        }
        let kaynak = yedek_dosyalari(yedek).join("silinenler").join(&sil.ad);
        if !kaynak.is_file() {
            basarisiz.push(sil.yol.clone());
            continue;
        }
        if super::yedek::guvenli_kopyala(&kaynak, &hedef, &sil.sha256).is_err() {
            basarisiz.push(sil.yol.clone());
        }
    }

    basarisiz
}

// ---- testler ----

#[cfg(test)]
mod testler {
    use super::super::kayit::{kayit_oku, yedek_dizini, KayitDurumu, KurulumKaydi};
    use super::*;
    use tempfile::TempDir;

    // Python (zstandard) ile üretildi: b"merhaba dunya\n"
    const FRAME_MERHABA: &str = "28b52ffd200e7100006d6572686162612064756e79610a";
    // Python (tarfile+ zstandard) ile üretildi: a.txt="merhaba", b/c.txt="dunya"
    const FRAME_KUCUK_TAR: &str = "28b52ffd600027d50200b2c30c11a0edb84966f2b1a92a3cba7315acdff414d34555741cd3b24312e88c98bdd50ec0e386f15770b2bbaad71f7d29ab6fd981030e20a097efffcf3db80f40256354aabb7c00a9a957399de27fa63d3800070c0ab09d2e1c";

    fn hex_coze(h: &str) -> Vec<u8> {
        (0..h.len()).step_by(2).map(|i| u8::from_str_radix(&h[i..i + 2], 16).unwrap()).collect()
    }

    fn adim(action: &str, src: Option<&str>, dest: Option<&str>) -> MakineAdimi {
        MakineAdimi {
            action: action.into(),
            src: src.map(str::to_string),
            dest: dest.map(str::to_string),
            exe: None, fallback: None, args: None, work_dir: None, language: None,
        }
    }

    #[test]
    fn zstd_frame_cozulur() {
        assert_eq!(zstd_coze(&hex_coze(FRAME_MERHABA)).unwrap(), b"merhaba dunya\n");
        // Bozuk frame → hata
        let mut bozuk = hex_coze(FRAME_MERHABA);
        bozuk[0] ^= 0xff;
        assert!(zstd_coze(&bozuk).is_err());
    }

    #[test]
    fn mkpk_v1_gcm_turu() {
        use aes_gcm::aead::{Aead, KeyInit as _, Payload};
        let anahtar = gercek_anahtar().unwrap();
        let veri = hex_coze(FRAME_MERHABA);

        // v1 üret: [MKPK][01][nonce][GCM(ct+tag)]
        let sifreleyici = aes_gcm::Aes256Gcm::new(aes_gcm::Key::<aes_gcm::Aes256Gcm>::from_slice(&anahtar));
        let nonce = [9u8; 12];
        let ct = sifreleyici
            .encrypt(
                aes_gcm::aead::Nonce::<aes_gcm::Aes256Gcm>::from_slice(&nonce),
                Payload { msg: &veri[..], aad: b"MKPK" },
            )
            .unwrap();
        let mut v1 = b"MKPK".to_vec();
        v1.push(1);
        v1.extend_from_slice(&nonce);
        v1.extend_from_slice(&ct);

        assert_eq!(mkpk_coz(&v1, Some(&anahtar)).unwrap(), veri);
        // Yanlış anahtar → Cozulemedi
        let mut kotu = [0u8; 32];
        kotu[0] = 1;
        assert_eq!(mkpk_coz(&v1, Some(&kotu)), Err(MakineHatasi::Cozulemedi));
        // Anahtarsız v1 → hata
        assert!(matches!(mkpk_coz(&v1, None), Err(MakineHatasi::AnahtarGecersiz(_))));

        // v2 düz geçiş (min uzunluk denetimi v1 ile aynı: imza+sürüm+33 bayt)
        let tar_ornek = hex_coze(FRAME_KUCUK_TAR);
        let mut v2 = b"MKPK".to_vec();
        v2.push(2);
        v2.extend_from_slice(&tar_ornek);
        assert_eq!(mkpk_coz(&v2, None).unwrap(), tar_ornek);

        // Bozuk imza / kısa dosya / bilinmeyen sürüm
        let mut kotu_imza = v1.clone();
        kotu_imza[0] = b'X';
        assert_eq!(mkpk_coz(&kotu_imza, Some(&anahtar)), Err(MakineHatasi::ImzaGecersiz));
        assert_eq!(mkpk_coz(b"MK", Some(&anahtar)), Err(MakineHatasi::ImzaGecersiz));
        let mut v3 = b"MKPK".to_vec();
        v3.push(3);
        v3.extend_from_slice(&[0u8; 40]);
        assert_eq!(mkpk_coz(&v3, None), Err(MakineHatasi::SurumDesteklenmiyor(3)));

        // Anahtar biçimleri: hex ve ham
        let hex = "bea8f73c9e54c2b20707b6f9efa4127b66d1487092e757ef5fe5ee755ccbca33";
        assert_eq!(anahtar_yukle(hex.as_bytes()).unwrap(), anahtar);
        assert_eq!(anahtar_yukle(&[7u8; 32]).unwrap(), [7u8; 32]);
        assert!(anahtar_yukle(b"kisa").is_err());
    }

    #[test]
    fn tar_ac_guvenli() {
        let t = TempDir::new().unwrap();
        let cikti = t.path().join("cikti");
        fs::create_dir_all(&cikti).unwrap();

        // Normal tar: bir dosya + symlink (atlanır)
        let mut buf = std::io::Cursor::new(Vec::new());
        {
            let mut b = tar::Builder::new(&mut buf);
            let mut h = tar::Header::new_gnu();
            h.set_entry_type(tar::EntryType::Regular);
            h.set_size(7);
            let mut icerik = &b"a/b.txt"[..];
            b.append_data(&mut h, std::path::Path::new("a/b.txt"), &mut icerik).unwrap();
            // Symlink girdisi
            let mut h = tar::Header::new_gnu();
            h.set_entry_type(tar::EntryType::Symlink);
            h.set_size(0);
            b.append_data(&mut h, "bag", &mut &[][..]).unwrap();
            b.finish().unwrap();
        }
        let sayac = tar_ac(&buf.into_inner(), &cikti).unwrap();
        assert_eq!(sayac, 1);
        assert_eq!(fs::read(cikti.join("a/b.txt")).unwrap(), b"a/b.txt");

        // Traversal reddi: tar-rs `..` içeren yolu yazamaz, elle kuruyoruz.
        let tar2 = elle_tar("../kacis.txt", b"x");
        assert!(matches!(tar_ac(&tar2, &cikti), Err(MakineHatasi::GecersizYol(_))));
    }

    /// Tek girdili GNU tar'ı elle kurar (tar-rs Builder `..` yolunu reddettiği için).
    fn elle_tar(ad: &str, icerik: &[u8]) -> Vec<u8> {
        let mut bas = [0u8; 512];
        bas[..ad.len()].copy_from_slice(ad.as_bytes());
        // boyut (oktal, ofset 124)
        let boyut = format!("{:011o}\0", icerik.len());
        bas[124..136].copy_from_slice(boyut.as_bytes());
        // tür: normal dosya '0' (ofset 156)
        bas[156] = b'0';
        // sihirli baytlar + sürüm
        bas[257..263].copy_from_slice(b"ustar\0");
        bas[263..265].copy_from_slice(b"00");
        // sağlama (ofset 148): alan önce boşluklarla doldurulur, sonra tüm baytlar toplanır
        for b in &mut bas[148..156] {
            *b = b' ';
        }
        let toplam: u32 = bas.iter().map(|x| *x as u32).sum();
        let saglama = format!("{:06o}\0 ", toplam);
        bas[148..156].copy_from_slice(saglama.as_bytes());
        let mut sonuc = Vec::new();
        sonuc.extend_from_slice(&bas);
        sonuc.extend_from_slice(icerik);
        while sonuc.len() % 512 != 0 {
            sonuc.push(0);
        }
        sonuc.extend_from_slice(&[0u8; 1024]); // arşiv sonu işaretçisi
        sonuc
    }

    #[test]
    fn hazirla_zip_uretir() {
        let t = TempDir::new().unwrap();
        let veri = t.path().join("veri");
        fs::create_dir_all(&veri).unwrap();
        // v2 paket: MKPK + 02 + FRAME_KUCUK_TAR (anahtar gerekmez)
        let mut paket = b"MKPK".to_vec();
        paket.push(2);
        paket.extend_from_slice(&hex_coze(FRAME_KUCUK_TAR));
        let paket_yolu = t.path().join("test.makine");
        fs::write(&paket_yolu, &paket).unwrap();

        let h = hazirla(&veri, &paket_yolu, "test-yamasi").unwrap();
        assert!(h.zip_yolu.is_file());
        assert!(h.kok.join("a.txt").is_file() && h.kok.join("b/c.txt").is_file());

        // Zip içeriği doğrula (Stored)
        let mut arsiv = zip::ZipArchive::new(fs::File::open(&h.zip_yolu).unwrap()).unwrap();
        let adlar: Vec<String> = arsiv.file_names().map(str::to_string).collect();
        assert_eq!(adlar, vec!["a.txt".to_string(), "b/c.txt".to_string()]);
        let mut f = arsiv.by_name("b/c.txt").unwrap();
        let mut icerik = String::new();
        std::io::Read::read_to_string(&mut f, &mut icerik).unwrap();
        assert_eq!(icerik, "dunya");

        // Kalıntı temizliği: ikinci çağrı da çalışır
        hazirla(&veri, &paket_yolu, "test-yamasi").unwrap();
    }

    #[test]
    fn gercek_paket_acilir() {
        let paket = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../veri/makine-paketler/814380.makine");
        if !paket.exists() {
            eprintln!("gerçek .makine paketi yok, test atlandı");
            return;
        }
        let t = TempDir::new().unwrap();
        let veri = t.path().join("veri");
        fs::create_dir_all(&veri).unwrap();
        let h = hazirla(&veri, &paket, "814380").unwrap();
        let arsiv = zip::ZipArchive::new(fs::File::open(&h.zip_yolu).unwrap()).unwrap();
        assert!(arsiv.file_names().any(|n| n == "dinput8.dll"), "dinput8.dll zip'te yok");
    }

    fn sentetik_ortam() -> (TempDir, Ortam<'static>) {
        let t = TempDir::new().unwrap();
        let oyun = t.path().join("oyun");
        let paket = t.path().join("paket");
        let yedek = t.path().join("yedek");
        let fontlar = t.path().join("fontlar");
        let masaustu = t.path().join("masaustu");
        let steam = t.path().join("steam");
        for d in [&oyun, &paket, &yedek, &fontlar, &masaustu, &steam] {
            fs::create_dir_all(d).unwrap();
        }
        fs::write(oyun.join("eski.txt"), "eski icerik").unwrap();
        fs::write(oyun.join("ad.txt"), "adlandirilinacak").unwrap();
        fs::write(paket.join("a.txt"), "yeni a").unwrap();
        fs::create_dir_all(paket.join("mods")).unwrap();
        fs::write(paket.join("mods/x.txt"), "mod x").unwrap();
        fs::write(paket.join("font.ttf"), "sahte-font").unwrap();
        fs::write(paket.join("kisayol.lnk"), "sahte-kisayol").unwrap();
        fs::write(
            steam.join("appmanifest_1.acf"),
            "\"AppState\"\n{\n    \"appid\"         \"1\"\n    \"language\"      \"english\"\n}\n",
        )
        .unwrap();

        // Kalıcı kayıt: adimlari_calistir güncellemeleri buraya yazar.
        let k = KurulumKaydi {
            surum: 1, oyun_kimlik: "steam:1".into(), yama_id: "y1".into(),
            yama_surumu: None, zip_sha256: "0".repeat(64), tarih: String::new(),
            build_id: None, oyun_klasoru: oyun.to_string_lossy().into(),
            durum: KayitDurumu::Tamam, yedek_tamam: true, temizleme: false,
            yeni_klasorler: vec![], dosyalar: vec![], makine: None,
        };
        fs::create_dir_all(&yedek).unwrap();
        kayit_yaz(&yedek, &k).unwrap();

        let o = Ortam {
            oyun_klasoru: Box::leak(oyun.into_boxed_path()),
            paket_kok: Box::leak(paket.into_boxed_path()),
            yedek: Box::leak(yedek.into_boxed_path()),
            steam_appid: Some(1),
            font_dizini: Some(Box::leak(fontlar.into_boxed_path())),
            masaustu: Some(Box::leak(masaustu.into_boxed_path())),
            steam_dizin: Some(Box::leak(steam.into_boxed_path())),
        };
        (t, o)
    }

    #[test]
    fn adimlar_calisir_ve_geri_alinir() {
        let (_t, o) = sentetik_ortam();
        let oyun = Path::new(o.oyun_klasoru);

        let adimlar = vec![
            adim("copy", Some("a.txt"), Some("kopya/a.txt")),
            adim("copyDir", Some("mods"), Some("mods")),
            adim("delete", None, Some("eski.txt")),
            adim("rename", Some("ad.txt"), Some("ad2.txt")),
            MakineAdimi { action: "installFont".into(), src: Some("font.ttf".into()), language: None, dest: None, exe: None, fallback: None, args: None, work_dir: None },
            MakineAdimi { action: "setSteamLanguage".into(), src: None, language: Some("turkish".into()), dest: None, exe: None, fallback: None, args: None, work_dir: None },
            adim("copyToDesktop", Some("kisayol.lnk"), None),
        ];

        let m = adimlari_calistir(&o, &adimlar).unwrap();

        // Dosya sonuçları
        assert_eq!(fs::read_to_string(oyun.join("kopya/a.txt")).unwrap(), "yeni a");
        assert_eq!(fs::read_to_string(oyun.join("mods/x.txt")).unwrap(), "mod x");
        assert!(!oyun.join("eski.txt").exists());
        assert_eq!(fs::read_to_string(oyun.join("ad2.txt")).unwrap(), "adlandirilinacak");
        assert_eq!(fs::read(o.font_dizini.unwrap().join("font.ttf")).unwrap(), b"sahte-font");
        assert_eq!(fs::read(o.masaustu.unwrap().join("kisayol.lnk")).unwrap(), b"sahte-kisayol");

        // Kayıt alanları
        assert_eq!(m.silinenler.len(), 1);
        assert_eq!(m.silinenler[0].yol, "eski.txt");
        assert_eq!(m.fontlar, vec!["font.ttf".to_string()]);
        assert_eq!(m.steam_dilleri.len(), 1);
        assert_eq!(m.steam_dilleri[0].eski.as_deref(), Some("english"));
        assert_eq!(m.yeniden_adlar.len(), 1);
        assert_eq!(m.masustuler, vec!["kisayol.lnk".to_string()]);

        // Kalıcılık: kurulum.json'da makine bloğu güncellenmiş olmalı
        let kayit = kayit_oku(o.yedek).unwrap();
        assert_eq!(kayit.makine.as_ref(), Some(&m));

        // Steam dili değişti
        let acf = fs::read_to_string(o.steam_dizin.unwrap().join("appmanifest_1.acf")).unwrap();
        assert!(acf.contains("\"turkish\""));

        // Geri al: tüm yan etkiler eski haline dönmeli
        let basarisiz = geri_al(oyun, o.yedek, &m);
        assert!(basarisiz.is_empty(), "beklenmeyen başarısızlıklar: {basarisiz:?}");
        assert_eq!(fs::read_to_string(oyun.join("eski.txt")).unwrap(), "eski icerik");
        assert!(!oyun.join("ad2.txt").exists());
        assert_eq!(fs::read_to_string(oyun.join("ad.txt")).unwrap(), "adlandirilinacak");
        assert!(!o.font_dizini.unwrap().join("font.ttf").exists());
        assert!(!o.masaustu.unwrap().join("kisayol.lnk").exists());
        let acf = fs::read_to_string(o.steam_dizin.unwrap().join("appmanifest_1.acf")).unwrap();
        assert!(acf.contains("\"english\""));

        // İdempotent: ikinci geri alma da temiz geçmeli
        assert!(geri_al(oyun, o.yedek, &m).is_empty());
    }

    #[test]
    fn steam_dili_sonradan_eklenir_ve_silinir() {
        let (_t, o) = sentetik_ortam();
        // ACF'de language satırı yok
        fs::write(
            o.steam_dizin.unwrap().join("appmanifest_1.acf"),
            "\"AppState\"\n{\n    \"appid\"         \"1\"\n}\n",
        )
        .unwrap();
        let adimlar = vec![MakineAdimi { action: "setSteamLanguage".into(), src: None, language: Some("turkish".into()), dest: None, exe: None, fallback: None, args: None, work_dir: None }];
        let m = adimlari_calistir(&o, &adimlar).unwrap();
        assert_eq!(m.steam_dilleri[0].eski, None);
        let acf = fs::read_to_string(o.steam_dizin.unwrap().join("appmanifest_1.acf")).unwrap();
        assert!(acf.contains("\"turkish\""));
        // Geri al: satır silinmeli
        geri_al(Path::new(o.oyun_klasoru), o.yedek, &m);
        let acf = fs::read_to_string(o.steam_dizin.unwrap().join("appmanifest_1.acf")).unwrap();
        assert!(!acf.contains("\"language\""));
    }

    #[test]
    fn yumusak_adimlar_hata_vermez() {
        let (_t, o) = sentetik_ortam();
        // Bilinmeyen action + olmayan exe + eksik src: hepsi soft, kayıt boş döner.
        let adimlar = vec![
            adim("bilinmeyen", None, None),
            MakineAdimi { action: "run".into(), src: None, dest: None, exe: Some("yok.exe".into()), fallback: None, args: None, work_dir: None, language: None },
            adim("copy", Some("yok.txt"), Some("hedef.txt")),
        ];
        let m = adimlari_calistir(&o, &adimlar).unwrap();
        assert_eq!(m, MakineKayit::default());
    }

    #[test]
    fn silinmeyen_dosya_sessiz_gecer() {
        let (_t, o) = sentetik_ortam();
        let m = adimlari_calistir(&o, &[adim("delete", None, Some("yok.txt"))]).unwrap();
        assert!(m.silinenler.is_empty());
    }
}