//! Yedekle → kopyala → diskte doğrula, kaldır / yarım kurulumu geri al. Sözleşme: KURMA_PLANI.md bölüm 3.
//!
//! Elektrik kesintisine dayanıklılık sırası:
//! 1. `kurulum.json` (`basladi`, `yedek_tamam: false`) yazılır; bu aşamada oyuna dokunulmaz.
//! 2. Tüm yedekler alınır ve doğrulanır → `yedek_tamam: true`.
//! 3. Dosya, yazılmadan ÖNCE `yaziliyor` işaretlenir; `.tr-yama-tmp` olarak yazılıp yerine taşınır.
//! 4. Diskte doğrulanır → `tamam`.
//!
//! Geri alma (`kaldir`) hangi noktada kesilirse kesilsin yeniden çalıştırılabilir.
use super::indir::sha256_dosya;
use super::kayit::*;
use super::zip_plan::{arsiv_ac, dosya_yaz, guvenli_hedef, plan_cikar, Arsiv, Plan, PlanAyari, PlanHatasi};
use std::fs::{self, File, OpenOptions};
use std::path::{Path, PathBuf};

/// Çok dosyalı yamalarda `kurulum.json` en fazla yaklaşık bu kadar kez (×2) yeniden yazılır.
const ISARET_PARCASI: usize = 200;

#[derive(Debug, PartialEq, Eq)]
pub enum YedekHatasi {
    /// Bu oyunda zaten kayıtlı (tamam ya da yarım) bir kurulum var.
    ZatenKurulu(String),
    /// Bu oyunun bir kayıt dosyası okunamıyor; yedeğin üstüne yazmamak için durulur.
    KayitBozuk,
    KayitYok,
    OyunKlasoruYok,
    Plan(PlanHatasi),
    /// Yedek alınamadı; oyuna dokunulmadı.
    Yedeklenemedi(String),
    /// Yamadaki her dosya oyundakiyle zaten aynı.
    DegisiklikYok,
    Iptal,
    /// Kopyalama ya da diskte doğrulama başarısız. `geri_alinamayan` boşsa oyun eski haline döndü.
    Kopyalanamadi { dosya: String, geri_alinamayan: Vec<String> },
    Disk(String),
    /// Yalnızca testlerde: elektrik kesintisi benzetimi.
    Kesildi,
}

impl YedekHatasi {
    pub fn kod(&self) -> &'static str {
        match self {
            Self::ZatenKurulu(_) => "zaten_kurulu",
            Self::KayitBozuk => "kayit_bozuk",
            Self::KayitYok => "kayit_yok",
            Self::OyunKlasoruYok => "oyun_klasoru_yok",
            Self::Plan(p) => p.kod(),
            Self::Yedeklenemedi(_) => "yedek_alinamadi",
            Self::DegisiklikYok => "degisiklik_yok",
            Self::Iptal => "iptal",
            Self::Kopyalanamadi { geri_alinamayan, .. } if !geri_alinamayan.is_empty() => "geri_alinamadi",
            Self::Kopyalanamadi { .. } => "kopyalanamadi",
            Self::Disk(_) | Self::Kesildi => "disk_hatasi",
        }
    }
    pub fn mesaj(&self) -> String {
        match self {
            Self::ZatenKurulu(_) => "Bu oyunda kurulu bir yama var. Önce onu kaldırın.".into(),
            Self::KayitBozuk => "Bu oyunun kurulum kaydı okunamıyor; yedeği korumak için kurulum yapılmadı.".into(),
            Self::KayitYok => "Bu yama için kurulum kaydı yok; hiçbir dosyaya dokunulmadı.".into(),
            Self::OyunKlasoruYok => "Oyun klasörü bulunamadı.".into(),
            Self::Plan(p) => p.mesaj(),
            Self::Yedeklenemedi(d) => format!("Yedek alınamadı ({d}); oyun dosyaları değiştirilmedi."),
            Self::DegisiklikYok => "Yama oyundaki dosyaları değiştirmiyor; kurulum yapılmadı.".into(),
            Self::Iptal => "Kurulum iptal edildi; oyun dosyaları değiştirilmedi.".into(),
            Self::Kopyalanamadi { dosya, geri_alinamayan } if geri_alinamayan.is_empty() => {
                format!("Antivirüs dosyayı engellemiş olabilir ({dosya}). Oyun eski haline döndürüldü.")
            }
            Self::Kopyalanamadi { geri_alinamayan, .. } => format!(
                "Kurulum başarısız oldu ve şu dosyalar geri alınamadı: {}. Yedek korunuyor, \"Geri al\" ile tekrar deneyin.",
                geri_alinamayan.join(", ")
            ),
            Self::Disk(_) | Self::Kesildi => "Disk işlemi başarısız oldu.".into(),
        }
    }
}

/// İşlemin güvenli kesilebileceği noktalar (testler her birinde "elektriği keser").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Adim {
    KayitAcildi,
    Yedeklendi,
    YedekTamam,
    Isaretlendi,
    TmpYazildi,
    Tasindi,
    YazildiIsaretlendi,
    /// Tüm dosyalar kopyalandı, diskte doğrulama henüz yapılmadı.
    Dogrulanacak,
    Kapandi,
    KaldirmaBasladi,
    GeriKondu,
    KayitSilindi,
}

/// `false` dönerse işlem hiçbir temizlik yapmadan o noktada kesilir.
type Kanca<'a> = dyn FnMut(Adim) -> bool + 'a;

fn kanca_cagir(k: &mut Kanca, a: Adim) -> Result<(), YedekHatasi> {
    if k(a) { Ok(()) } else { Err(YedekHatasi::Kesildi) }
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Asama {
    Yedekleniyor,
    Kopyalaniyor,
}

/// Kurulum isteği. Tüm alanlar Rust'taki katalog ve tarayıcıdan gelir, arayüzden değil.
#[derive(Debug, Clone)]
pub struct KurulumIstegi {
    pub oyun_kimlik: String,
    pub yama_id: String,
    pub yama_surumu: Option<String>,
    pub zip_sha256: String,
    pub build_id: Option<u64>,
    pub oyun_klasoru: PathBuf,
    /// İndirilip SHA-256'sı doğrulanmış zip.
    pub zip_yolu: PathBuf,
    pub ayar: PlanAyari,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct KaldirmaRaporu {
    /// Kurulumdan sonra değiştiği için silinmeyen "yeni" dosyalar.
    pub dokunulmayan: Vec<String>,
    /// Geri yüklenemeyen / silinemeyen dosyalar. Boş değilse yedek ve kayıt KORUNUR.
    pub basarisiz: Vec<String>,
}

fn disk(e: std::io::Error) -> YedekHatasi {
    YedekHatasi::Disk(e.to_string())
}

pub(crate) fn tmp_yolu(hedef: &Path) -> PathBuf {
    let mut s = hedef.as_os_str().to_os_string();
    s.push(TMP_UZANTISI);
    PathBuf::from(s)
}

pub(crate) fn sha_ayni(yol: &Path, sha: &str) -> bool {
    sha256_dosya(yol).is_ok_and(|s| s == sha)
}

pub(crate) fn diske_isle(yol: &Path) -> std::io::Result<()> {
    OpenOptions::new().write(true).open(yol)?.sync_all()
}

/// `kaynak`ı `hedef`e yarım dosya bırakmadan kopyalar ve içeriği `sha` ile doğrular.
/// Makine adımları da kullanır (silinenlerin yedeğe alınması / geri konması).
pub(crate) fn guvenli_kopyala(kaynak: &Path, hedef: &Path, sha: &str) -> std::io::Result<()> {
    if let Some(p) = hedef.parent() {
        fs::create_dir_all(p)?;
    }
    let tmp = tmp_yolu(hedef);
    let _ = fs::remove_file(&tmp);
    let sonuc = (|| {
        let mut g = File::open(kaynak)?;
        let mut c = File::create(&tmp)?;
        std::io::copy(&mut g, &mut c)?;
        c.sync_all()?;
        drop(c);
        if !sha_ayni(&tmp, sha) {
            return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "kopya doğrulanamadı"));
        }
        fs::rename(&tmp, hedef)
    })();
    if sonuc.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    sonuc
}

/// Önce `kurulum.json` silinir: klasör silme yarıda kalırsa açılış temizliği artığı kaldırır.
fn kaydi_sil(veri: &Path, yedek: &Path) -> std::io::Result<()> {
    fs::remove_file(kayit_yolu(yedek))?;
    let _ = fs::remove_dir_all(yedek);
    if let Some(p) = yedek.parent() {
        let _ = fs::remove_dir(p); // boşsa
    }
    ozeti_yenile(veri);
    Ok(())
}

fn oyunda_bozuk_kayit(veri: &Path, oyun_kimlik: &str) -> bool {
    let kok = yedekler_koku(veri).join(guvenli_ad(oyun_kimlik));
    tara(veri).bozuklar.iter().any(|b| b.parent() == Some(kok.as_path()))
}

fn gunluk(veri: &Path, i: &KurulumIstegi, olay: &str, asama: Option<&str>, sonuc: Option<&str>) {
    gunluge_yaz(veri, &GunlukOlayi::yeni(olay, &i.oyun_kimlik, &i.yama_id, asama, sonuc));
}

pub fn kur(
    veri: &Path,
    istek: &KurulumIstegi,
    iptal: &dyn Fn() -> bool,
    ilerleme: &mut dyn FnMut(Asama, u8),
) -> Result<KurulumKaydi, YedekHatasi> {
    kur_ic(veri, istek, iptal, ilerleme, &mut |_| true)
}

fn kur_ic(
    veri: &Path,
    istek: &KurulumIstegi,
    iptal: &dyn Fn() -> bool,
    ilerleme: &mut dyn FnMut(Asama, u8),
    kanca: &mut Kanca,
) -> Result<KurulumKaydi, YedekHatasi> {
    let oyun = &istek.oyun_klasoru;
    if !oyun.is_dir() {
        return Err(YedekHatasi::OyunKlasoruYok);
    }
    if let Some(k) = oyun_kayitlari(veri, &istek.oyun_kimlik).first() {
        return Err(YedekHatasi::ZatenKurulu(k.yama_id.clone()));
    }
    if oyunda_bozuk_kayit(veri, &istek.oyun_kimlik) {
        return Err(YedekHatasi::KayitBozuk);
    }

    // Plan: tek bir geçersiz girdi bile varsa hiçbir şey yazılmadan durur.
    let mut arsiv = arsiv_ac(&istek.zip_yolu).map_err(YedekHatasi::Plan)?;
    let plan = plan_cikar(&mut arsiv, &istek.ayar).map_err(YedekHatasi::Plan)?;
    let mut dosyalar = Vec::with_capacity(plan.dosyalar.len());
    for d in &plan.dosyalar {
        let hedef = guvenli_hedef(oyun, &d.yol).map_err(YedekHatasi::Plan)?;
        let (tur, yedek_sha256) = match fs::metadata(&hedef) {
            Ok(m) if m.is_file() => (DosyaTuru::Degisti, Some(sha256_dosya(&hedef).map_err(|_| YedekHatasi::Yedeklenemedi(d.yol.clone()))?)),
            Ok(_) => return Err(YedekHatasi::Plan(PlanHatasi::Cakisma(d.yol.clone()))),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => (DosyaTuru::Yeni, None),
            Err(_) => return Err(YedekHatasi::Yedeklenemedi(d.yol.clone())),
        };
        dosyalar.push(KayitDosya {
            yol: d.yol.clone(),
            tur,
            durum: DosyaDurumu::Bekliyor,
            sha256: d.sha256.clone(),
            boyut: d.boyut,
            yedek_sha256,
        });
    }
    // Makine paketinde geçici zip boş olabilir (yalnız delete/run adımları); "değişiklik yok" tuzağına takılmasın.
    if !istek.ayar.makine_paketi && dosyalar.iter().all(|d| d.yedek_sha256.as_deref() == Some(d.sha256.as_str())) {
        return Err(YedekHatasi::DegisiklikYok);
    }
    let mut yeni_klasorler = Vec::new();
    for k in &plan.klasorler {
        if !guvenli_hedef(oyun, k).map_err(YedekHatasi::Plan)?.exists() {
            yeni_klasorler.push(k.clone());
        }
    }

    let yedek = yedek_dizini(veri, &istek.oyun_kimlik, &istek.yama_id);
    if kayit_yolu(&yedek).exists() {
        // Klasör adı başka bir kimlikle çakışıyor (`guvenli_ad`: "a.b" ve "a_b" aynı ad): o kurulumun
        // yedeği silinmez, kurulum yapılmaz.
        return Err(YedekHatasi::ZatenKurulu(String::new()));
    }
    if yedek.exists() {
        // `kurulum.json`'suz artık: oyuna dokunulmamış ya da geri alınmıştır.
        fs::remove_dir_all(&yedek).map_err(disk)?;
    }
    let mut kayit = KurulumKaydi {
        surum: 1,
        oyun_kimlik: istek.oyun_kimlik.clone(),
        yama_id: istek.yama_id.clone(),
        yama_surumu: istek.yama_surumu.clone(),
        zip_sha256: istek.zip_sha256.clone(),
        tarih: simdi_iso(),
        build_id: istek.build_id,
        oyun_klasoru: oyun.to_string_lossy().to_string(),
        durum: KayitDurumu::Basladi,
        yedek_tamam: false, temizleme: false,
        yeni_klasorler,
        dosyalar,
        makine: None,
    };
    kayit_yaz(&yedek, &kayit).map_err(disk)?;
    kanca_cagir(kanca, Adim::KayitAcildi)?;

    // Yedek: bitmeden oyuna dokunulmaz.
    match yedekle(&yedek, oyun, &kayit, iptal, ilerleme, kanca) {
        Ok(()) => {}
        Err(YedekHatasi::Kesildi) => return Err(YedekHatasi::Kesildi),
        Err(e) => {
            let _ = kaydi_sil(veri, &yedek);
            let olay = if e == YedekHatasi::Iptal { "iptal" } else { "hata" };
            gunluk(veri, istek, olay, Some("yedekleme"), Some("oyuna dokunulmadı"));
            return Err(e);
        }
    }

    match kopyala_ve_dogrula(&yedek, &mut arsiv, &plan, &mut kayit, ilerleme, kanca) {
        Ok(()) => {}
        Err((_, YedekHatasi::Kesildi)) => return Err(YedekHatasi::Kesildi),
        Err((dosya, _)) => {
            let geri_alinamayan = match kaldir_ic(veri, &istek.oyun_kimlik, &istek.yama_id, &mut |_| true) {
                Ok(r) => r.basarisiz,
                Err(_) => vec![dosya.clone()],
            };
            let sonuc = if geri_alinamayan.is_empty() { "geri alındı" } else { "geri alınamadı" };
            gunluk(veri, istek, "hata", Some("kopyalama"), Some(sonuc));
            return Err(YedekHatasi::Kopyalanamadi { dosya, geri_alinamayan });
        }
    }

    ozeti_yenile(veri);
    gunluk(veri, istek, "kuruldu", None, None);
    // İndirilen zip kurulum başarılıysa silinir (yalnızca bizim indirme klasörümüzdeyse).
    drop(arsiv);
    if istek.zip_yolu.starts_with(indirilenler(veri)) {
        let _ = fs::remove_file(&istek.zip_yolu);
    }
    Ok(kayit)
}

fn yuzde(i: usize, n: usize) -> u8 {
    (i * 100 / n.max(1)) as u8
}

fn yedekle(
    yedek: &Path,
    oyun: &Path,
    kayit: &KurulumKaydi,
    iptal: &dyn Fn() -> bool,
    ilerleme: &mut dyn FnMut(Asama, u8),
    kanca: &mut Kanca,
) -> Result<(), YedekHatasi> {
    let n = kayit.dosyalar.len();
    for (i, d) in kayit.dosyalar.iter().enumerate() {
        if iptal() {
            return Err(YedekHatasi::Iptal);
        }
        ilerleme(Asama::Yedekleniyor, yuzde(i, n));
        let Some(sha) = &d.yedek_sha256 else { continue };
        let kaynak = guvenli_hedef(oyun, &d.yol).map_err(YedekHatasi::Plan)?;
        // Yedek klasörü bizim; buradaki geçici dosya da `guvenli_kopyala` ile temizlenir.
        guvenli_kopyala(&kaynak, &yedek_dosyalari(yedek).join(&d.yol), sha)
            .map_err(|_| YedekHatasi::Yedeklenemedi(d.yol.clone()))?;
        kanca_cagir(kanca, Adim::Yedeklendi)?;
    }
    if iptal() {
        return Err(YedekHatasi::Iptal);
    }
    let mut k = kayit.clone();
    k.yedek_tamam = true;
    kayit_yaz(yedek, &k).map_err(|_| YedekHatasi::Yedeklenemedi(KAYIT_ADI.into()))?;
    kanca_cagir(kanca, Adim::YedekTamam)
}

/// Hata durumunda sorunlu dosyanın yoluyla birlikte döner.
fn kopyala_ve_dogrula(
    yedek: &Path,
    arsiv: &mut Arsiv,
    plan: &Plan,
    kayit: &mut KurulumKaydi,
    ilerleme: &mut dyn FnMut(Asama, u8),
    kanca: &mut Kanca,
) -> Result<(), (String, YedekHatasi)> {
    let oyun = PathBuf::from(&kayit.oyun_klasoru);
    kayit.yedek_tamam = true;
    let genel = |e: YedekHatasi| (KAYIT_ADI.to_string(), e);
    for k in &kayit.yeni_klasorler {
        let y = guvenli_hedef(&oyun, k).map_err(|e| (k.clone(), YedekHatasi::Plan(e)))?;
        fs::create_dir_all(y).map_err(|e| (k.clone(), disk(e)))?;
    }
    let n = plan.dosyalar.len();
    let parca = n.div_ceil(ISARET_PARCASI).max(1);
    for bas in (0..n).step_by(parca) {
        let son = (bas + parca).min(n);
        for d in &mut kayit.dosyalar[bas..son] {
            d.durum = DosyaDurumu::Yaziliyor;
        }
        kayit_yaz(yedek, kayit).map_err(|e| genel(disk(e)))?;
        kanca_cagir(kanca, Adim::Isaretlendi).map_err(genel)?;
        for (i, d) in plan.dosyalar.iter().enumerate().take(son).skip(bas) {
            ilerleme(Asama::Kopyalaniyor, yuzde(i, n));
            let hata = |e: YedekHatasi| (d.yol.clone(), e);
            let hedef = guvenli_hedef(&oyun, &d.yol).map_err(|e| hata(YedekHatasi::Plan(e)))?;
            let tmp = tmp_yolu(&hedef);
            let _ = fs::remove_file(&tmp); // bağlantıysa içinden yazılmasın
            dosya_yaz(arsiv, d, &tmp).map_err(|e| {
                let _ = fs::remove_file(&tmp);
                hata(YedekHatasi::Plan(e))
            })?;
            kanca_cagir(kanca, Adim::TmpYazildi).map_err(hata)?;
            fs::rename(&tmp, &hedef).map_err(|e| {
                let _ = fs::remove_file(&tmp);
                hata(disk(e))
            })?;
            kanca_cagir(kanca, Adim::Tasindi).map_err(hata)?;
        }
        for d in &mut kayit.dosyalar[bas..son] {
            d.durum = DosyaDurumu::Yazildi;
        }
        kayit_yaz(yedek, kayit).map_err(|e| genel(disk(e)))?;
        kanca_cagir(kanca, Adim::YazildiIsaretlendi).map_err(genel)?;
    }

    // Diskte doğrulama: antivirüs dosyayı sessizce silmiş ya da değiştirmiş olabilir.
    kanca_cagir(kanca, Adim::Dogrulanacak).map_err(genel)?;
    for d in &kayit.dosyalar {
        let tamam = guvenli_hedef(&oyun, &d.yol).is_ok_and(|h| sha_ayni(&h, &d.sha256));
        if !tamam {
            return Err((d.yol.clone(), YedekHatasi::Disk("doğrulama".into())));
        }
    }
    kayit.durum = KayitDurumu::Tamam;
    kayit_yaz(yedek, kayit).map_err(|e| genel(disk(e)))?;
    kanca_cagir(kanca, Adim::Kapandi).map_err(genel)
}

/// Kaldırır ya da yarım kalan kurulumu geri alır. Kayıt yoksa hiçbir dosyaya dokunmaz.
/// Oyunun kapalı olduğunu çağıran kontrol eder.
pub fn kaldir(veri: &Path, oyun_kimlik: &str, yama_id: &str) -> Result<KaldirmaRaporu, YedekHatasi> {
    let yarim = kayit_oku(&yedek_dizini(veri, oyun_kimlik, yama_id)).is_ok_and(|k| k.durum == KayitDurumu::Basladi);
    let r = kaldir_ic(veri, oyun_kimlik, yama_id, &mut |_| true);
    let olay = if yarim { "geri_alindi" } else { "kaldirildi" };
    let (olay, sonuc) = match &r {
        Ok(r) if r.basarisiz.is_empty() => (olay, "tamam".to_string()),
        Ok(r) => ("hata", format!("geri konamayan: {}", r.basarisiz.join(", "))),
        Err(e) => ("hata", e.kod().to_string()),
    };
    gunluge_yaz(veri, &GunlukOlayi::yeni(olay, oyun_kimlik, yama_id, Some("kaldirma"), Some(&sonuc)));
    r
}

/// Oyun güncellenip yamayı kısmen ezdiyse: yalnızca hâlâ yamalı (ya da silinmiş) dosyalar geri alınır, sonra
/// kayıt silinir. Yarıda kesilirse sonraki "Geri al" da aynı kurala uyar (kayıttaki `temizleme`).
pub fn kaydi_temizle(veri: &Path, oyun_kimlik: &str, yama_id: &str) -> Result<KaldirmaRaporu, YedekHatasi> {
    let yedek = yedek_dizini(veri, oyun_kimlik, yama_id);
    let mut kayit = kayit_ac(&yedek, oyun_kimlik, yama_id)?;
    kayit.temizleme = true;
    kayit_yaz(&yedek, &kayit).map_err(disk)?;
    kaldir(veri, oyun_kimlik, yama_id)
}

/// Klasördeki kaydı okur; kayıt başka bir oyun/yamaya aitse (klasör adı çakışması) "kayıt yok" sayılır.
fn kayit_ac(yedek: &Path, oyun_kimlik: &str, yama_id: &str) -> Result<KurulumKaydi, YedekHatasi> {
    if !kayit_yolu(yedek).exists() {
        return Err(YedekHatasi::KayitYok);
    }
    let kayit = kayit_oku(yedek).map_err(|_| YedekHatasi::KayitBozuk)?;
    if kayit.oyun_kimlik != oyun_kimlik || kayit.yama_id != yama_id {
        return Err(YedekHatasi::KayitYok);
    }
    Ok(kayit)
}

/// Oyun klasörü taşınmışsa (Steam kütüphanesi taşıma) kaydı yeni yere bağlar ve güvenli temizleme kipine
/// alır: geri alırken yalnızca hâlâ birebir yamalı olan dosyalara dokunulur.
pub fn klasoru_tasi(veri: &Path, oyun_kimlik: &str, yama_id: &str, yeni: &Path) -> Result<KurulumKaydi, YedekHatasi> {
    let yedek = yedek_dizini(veri, oyun_kimlik, yama_id);
    let mut kayit = kayit_ac(&yedek, oyun_kimlik, yama_id)?;
    if !yeni.is_dir() {
        return Err(YedekHatasi::OyunKlasoruYok);
    }
    kayit.oyun_klasoru = yeni.to_string_lossy().to_string();
    kayit.temizleme = true;
    kayit_yaz(&yedek, &kayit).map_err(disk)?;
    gunluge_yaz(veri, &GunlukOlayi::yeni("klasor_tasindi", oyun_kimlik, yama_id, None, Some(&kayit.oyun_klasoru)));
    Ok(kayit)
}

fn kaldir_ic(veri: &Path, oyun_kimlik: &str, yama_id: &str, kanca: &mut Kanca) -> Result<KaldirmaRaporu, YedekHatasi> {
    let yedek = yedek_dizini(veri, oyun_kimlik, yama_id);
    let mut kayit = kayit_ac(&yedek, oyun_kimlik, yama_id)?;
    let mut r = KaldirmaRaporu::default();
    // Yedek bitmediyse oyuna hiç dokunulmamıştır.
    if !kayit.yedek_tamam {
        kaydi_sil(veri, &yedek).map_err(disk)?;
        return Ok(r);
    }
    let oyun = PathBuf::from(&kayit.oyun_klasoru);
    if !oyun.is_dir() {
        return Err(YedekHatasi::OyunKlasoruYok);
    }
    // Kaldırma da yarıda kalabilir: açılışta "Geri al" gösterilsin.
    if kayit.durum != KayitDurumu::Basladi {
        kayit.durum = KayitDurumu::Basladi;
        kayit_yaz(&yedek, &kayit).map_err(disk)?;
        ozeti_yenile(veri);
    }
    kanca_cagir(kanca, Adim::KaldirmaBasladi)?;

    // Makine adımlarının yan etkileri (silinenler, fontlar, Steam dili, masüstü kısayolları)
    // dosya döngüsünden ÖNCE geri alınır; hepsi idempotenttir.
    if let Some(m) = kayit.makine.clone() {
        r.basarisiz.extend(super::makine::geri_al(&oyun, &yedek, &m));
    }

    for d in &kayit.dosyalar {
        if d.durum == DosyaDurumu::Bekliyor {
            continue; // hiç yazılmadı
        }
        // Kayıttaki yol da denetlenir (kayıt dosyası elle değiştirilmiş olabilir).
        let Ok(hedef) = guvenli_hedef(&oyun, &d.yol) else {
            r.basarisiz.push(d.yol.clone());
            continue;
        };
        let _ = fs::remove_file(tmp_yolu(&hedef));
        match d.tur {
            DosyaTuru::Yeni => {
                if !hedef.exists() {
                    continue;
                }
                match sha256_dosya(&hedef) {
                    Ok(s) if s == d.sha256 => {
                        if fs::remove_file(&hedef).is_err() {
                            r.basarisiz.push(d.yol.clone());
                        }
                    }
                    Ok(_) => r.dokunulmayan.push(d.yol.clone()),
                    Err(_) => r.basarisiz.push(d.yol.clone()),
                }
            }
            DosyaTuru::Degisti => {
                let Some(sha) = &d.yedek_sha256 else {
                    r.basarisiz.push(d.yol.clone());
                    continue;
                };
                if sha_ayni(&hedef, sha) {
                    continue; // zaten orijinal
                }
                if kayit.temizleme && hedef.exists() {
                    match sha256_dosya(&hedef) {
                        Ok(s) if s == d.sha256 => {}
                        Ok(_) => {
                            r.dokunulmayan.push(d.yol.clone());
                            continue;
                        }
                        Err(_) => {
                            r.basarisiz.push(d.yol.clone());
                            continue;
                        }
                    }
                }
                let kaynak = yedek_dosyalari(&yedek).join(&d.yol);
                if guvenli_kopyala(&kaynak, &hedef, sha).and_then(|()| diske_isle(&hedef)).is_err() {
                    r.basarisiz.push(d.yol.clone());
                }
            }
        }
        kanca_cagir(kanca, Adim::GeriKondu)?;
    }

    // Bizim açtığımız klasörler, derinden yüzeye; yalnızca boşsa.
    for k in kayit.yeni_klasorler.iter().rev() {
        if let Ok(y) = guvenli_hedef(&oyun, k) {
            let _ = fs::remove_dir(y);
        }
    }
    if r.basarisiz.is_empty() {
        kaydi_sil(veri, &yedek).map_err(disk)?;
        kanca_cagir(kanca, Adim::KayitSilindi)?;
    }
    Ok(r)
}

#[cfg(test)]
mod testler {
    use super::*;
    use std::cell::Cell;
    use std::collections::BTreeMap;
    use std::io::Write;
    use zip::write::SimpleFileOptions;

    struct Ortam {
        veri: tempfile::TempDir,
        oyun: tempfile::TempDir,
        istek: KurulumIstegi,
    }

    fn zip_yaz(yol: &Path, dosyalar: &[(&str, &str)]) {
        fs::create_dir_all(yol.parent().unwrap()).unwrap();
        let mut w = zip::ZipWriter::new(File::create(yol).unwrap());
        for (ad, icerik) in dosyalar {
            w.start_file(*ad, SimpleFileOptions::default()).unwrap();
            w.write_all(icerik.as_bytes()).unwrap();
        }
        w.finish().unwrap();
    }

    fn ortam_ile(zip: &[(&str, &str)]) -> Ortam {
        let veri = tempfile::tempdir().unwrap();
        let oyun = tempfile::tempdir().unwrap();
        fs::create_dir_all(oyun.path().join("Data")).unwrap();
        fs::write(oyun.path().join("a.txt"), "orijinal-a").unwrap();
        fs::write(oyun.path().join("Data/b.txt"), "orijinal-b").unwrap();
        fs::write(oyun.path().join("dokunma.txt"), "ilgisiz").unwrap();
        let zip_yolu = indirilenler(veri.path()).join("y.zip");
        zip_yaz(&zip_yolu, zip);
        let istek = KurulumIstegi {
            oyun_kimlik: "steam:1".into(),
            yama_id: "y1".into(),
            yama_surumu: Some("1.0".into()),
            zip_sha256: "0".repeat(64),
            build_id: Some(7),
            oyun_klasoru: oyun.path().to_path_buf(),
            zip_yolu,
            ayar: PlanAyari::default(),
        };
        Ortam { veri, oyun, istek }
    }

    fn ortam() -> Ortam {
        ortam_ile(&[("a.txt", "TR-a"), ("Data/b.txt", "TR-b"), ("Data/yeni/c.txt", "TR-c")])
    }

    /// Klasördeki her şey (klasörler dahil): göreli yol → içerik.
    fn goruntu(kok: &Path) -> BTreeMap<String, Option<Vec<u8>>> {
        fn gez(kok: &Path, d: &Path, m: &mut BTreeMap<String, Option<Vec<u8>>>) {
            for e in fs::read_dir(d).unwrap().flatten() {
                let p = e.path();
                let ad = p.strip_prefix(kok).unwrap().to_string_lossy().replace('\\', "/");
                if p.is_dir() {
                    m.insert(ad, None);
                    gez(kok, &p, m);
                } else {
                    m.insert(ad, Some(fs::read(&p).unwrap()));
                }
            }
        }
        let mut m = BTreeMap::new();
        gez(kok, kok, &mut m);
        m
    }

    fn kur_basit(o: &Ortam) -> Result<KurulumKaydi, YedekHatasi> {
        kur(o.veri.path(), &o.istek, &|| false, &mut |_, _| {})
    }

    fn oku(o: &Ortam, y: &str) -> String {
        fs::read_to_string(o.oyun.path().join(y)).unwrap()
    }

    fn yedek(o: &Ortam) -> PathBuf {
        yedek_dizini(o.veri.path(), "steam:1", "y1")
    }

    #[test]
    fn kur_ve_kaldir_orijinale_doner() {
        let o = ortam();
        let once = goruntu(o.oyun.path());
        let k = kur_basit(&o).unwrap();
        assert_eq!(k.durum, KayitDurumu::Tamam);
        assert_eq!(oku(&o, "a.txt"), "TR-a");
        assert_eq!(oku(&o, "Data/yeni/c.txt"), "TR-c");
        assert_eq!(k.yeni_klasorler, vec!["Data/yeni"]);
        assert!(k.dosyalar.iter().all(|d| d.durum == DosyaDurumu::Yazildi));
        assert_eq!(fs::read_to_string(yedek_dosyalari(&yedek(&o)).join("a.txt")).unwrap(), "orijinal-a");
        assert!(!o.istek.zip_yolu.exists(), "başarılı kurulumdan sonra zip silinir");
        assert_eq!(ozet_oku(o.veri.path()).len(), 1);

        let r = kaldir(o.veri.path(), "steam:1", "y1").unwrap();
        assert_eq!(r, KaldirmaRaporu::default());
        assert_eq!(goruntu(o.oyun.path()), once);
        assert!(!yedek(&o).exists());
        assert!(ozet_oku(o.veri.path()).is_empty());
        let olaylar: Vec<String> = gunluk_oku(o.veri.path()).into_iter().map(|g| g.olay).collect();
        assert_eq!(olaylar, ["kuruldu", "kaldirildi"]);
    }

    /// Kurulumun HER noktasında elektrik kesilir; açılış temizliği + "Geri al" oyunu aynen geri getirir.
    #[test]
    fn kurulumun_her_adiminda_elektrik_kesilirse() {
        let mut kesilen = 0;
        loop {
            let o = ortam();
            let once = goruntu(o.oyun.path());
            let mut sayac = 0;
            let mut nerede = None;
            let r = kur_ic(o.veri.path(), &o.istek, &|| false, &mut |_, _| {}, &mut |a| {
                if sayac == kesilen {
                    nerede = Some(a);
                    return false;
                }
                sayac += 1;
                true
            });
            let Some(adim) = nerede else {
                r.unwrap();
                break;
            };
            assert_eq!(r.unwrap_err(), YedekHatasi::Kesildi);
            let t = acilis_temizligi(o.veri.path());
            if adim != Adim::Kapandi {
                assert_eq!(t.yarim.len(), 1, "{adim:?} yarım görünmeli");
            }
            let r = kaldir(o.veri.path(), "steam:1", "y1").unwrap();
            assert!(r.basarisiz.is_empty() && r.dokunulmayan.is_empty(), "{adim:?}: {r:?}");
            assert_eq!(goruntu(o.oyun.path()), once, "{adim:?} sonrası oyun orijinal değil");
            assert!(!yedek(&o).exists());
            kesilen += 1;
        }
        assert!(kesilen >= 12, "yalnızca {kesilen} adım denendi");
    }

    #[test]
    fn kaldirmanin_her_adiminda_elektrik_kesilirse() {
        let mut kesilen = 0;
        loop {
            let o = ortam();
            let once = goruntu(o.oyun.path());
            kur_basit(&o).unwrap();
            let mut sayac = 0;
            let mut nerede = None;
            let r = kaldir_ic(o.veri.path(), "steam:1", "y1", &mut |a| {
                if sayac == kesilen {
                    nerede = Some(a);
                    return false;
                }
                sayac += 1;
                true
            });
            let Some(adim) = nerede else {
                r.unwrap();
                break;
            };
            assert_eq!(r.unwrap_err(), YedekHatasi::Kesildi);
            let t = acilis_temizligi(o.veri.path());
            if adim != Adim::KayitSilindi {
                assert_eq!(t.yarim.len(), 1, "{adim:?} yarım görünmeli");
                assert!(kaldir(o.veri.path(), "steam:1", "y1").unwrap().basarisiz.is_empty());
            }
            assert_eq!(goruntu(o.oyun.path()), once, "{adim:?} sonrası oyun orijinal değil");
            kesilen += 1;
        }
        assert!(kesilen >= 5);
    }

    fn antivirus(o: &Ortam, boz: impl Fn(&Path)) -> YedekHatasi {
        kur_ic(o.veri.path(), &o.istek, &|| false, &mut |_, _| {}, &mut |a| {
            if a == Adim::Dogrulanacak {
                boz(o.oyun.path());
            }
            true
        })
        .unwrap_err()
    }

    #[test]
    fn antivirus_yeni_dosyayi_silerse_otomatik_geri_alinir() {
        let o = ortam();
        let once = goruntu(o.oyun.path());
        let e = antivirus(&o, |g| fs::remove_file(g.join("Data/yeni/c.txt")).unwrap());
        assert_eq!(e, YedekHatasi::Kopyalanamadi { dosya: "Data/yeni/c.txt".into(), geri_alinamayan: vec![] });
        assert!(e.mesaj().contains("Antivirüs"));
        assert_eq!(goruntu(o.oyun.path()), once);
        assert!(!yedek(&o).exists());
        assert!(o.istek.zip_yolu.exists(), "başarısız kurulumda zip kalır");
        assert_eq!(gunluk_oku(o.veri.path())[0].sonuc.as_deref(), Some("geri alındı"));
    }

    #[test]
    fn antivirus_degisen_dosyayi_silerse_orijinal_geri_gelir() {
        let o = ortam();
        let once = goruntu(o.oyun.path());
        antivirus(&o, |g| fs::remove_file(g.join("a.txt")).unwrap());
        assert_eq!(goruntu(o.oyun.path()), once);
    }

    #[test]
    fn antivirus_yedegi_de_silerse_yedek_ve_kayit_korunur() {
        let o = ortam();
        let y = yedek_dosyalari(&yedek(&o)).join("a.txt");
        let e = antivirus(&o, |g| {
            fs::remove_file(g.join("a.txt")).unwrap();
            fs::remove_file(&y).unwrap();
        });
        assert_eq!(e.kod(), "geri_alinamadi");
        assert!(kayit_yolu(&yedek(&o)).exists());
        assert_eq!(oku(&o, "Data/b.txt"), "orijinal-b", "diğer dosyalar yine de geri konur");
        assert_eq!(oyun_kayitlari(o.veri.path(), "steam:1")[0].durum, KayitDurumu::Basladi);
        // Yedek geri gelirse "Tekrar dene" işler.
        fs::write(&y, "orijinal-a").unwrap();
        assert!(kaldir(o.veri.path(), "steam:1", "y1").unwrap().basarisiz.is_empty());
        assert_eq!(oku(&o, "a.txt"), "orijinal-a");
        assert!(!yedek(&o).exists());
    }

    #[test]
    fn bozuk_yedek_oyuna_yazilmaz() {
        let o = ortam();
        kur_basit(&o).unwrap();
        fs::write(yedek_dosyalari(&yedek(&o)).join("a.txt"), "cop").unwrap();
        let r = kaldir(o.veri.path(), "steam:1", "y1").unwrap();
        assert_eq!(r.basarisiz, ["a.txt"]);
        assert_eq!(oku(&o, "a.txt"), "TR-a");
        assert!(!o.oyun.path().join("a.txt.tr-yama-tmp").exists());
        assert!(kayit_yolu(&yedek(&o)).exists());
    }

    #[test]
    fn kullanicinin_degistirdigi_yeni_dosya_silinmez() {
        let o = ortam();
        kur_basit(&o).unwrap();
        fs::write(o.oyun.path().join("Data/yeni/c.txt"), "benim notum").unwrap();
        let r = kaldir(o.veri.path(), "steam:1", "y1").unwrap();
        assert_eq!(r.dokunulmayan, ["Data/yeni/c.txt"]);
        assert_eq!(oku(&o, "Data/yeni/c.txt"), "benim notum");
        assert_eq!(oku(&o, "a.txt"), "orijinal-a");
        assert!(!yedek(&o).exists());
    }

    #[test]
    fn kopyalama_hatasinda_geri_alinir() {
        let o = ortam();
        let once = goruntu(o.oyun.path());
        // İkinci dosyanın geçici adında bir klasör: yazma başarısız olur.
        let engel = o.oyun.path().join("Data/b.txt.tr-yama-tmp");
        let e = kur_ic(o.veri.path(), &o.istek, &|| false, &mut |_, _| {}, &mut |a| {
            if a == Adim::YedekTamam {
                fs::create_dir_all(&engel).unwrap();
            }
            true
        })
        .unwrap_err();
        assert_eq!(e.kod(), "kopyalanamadi");
        fs::remove_dir(&engel).unwrap();
        assert_eq!(goruntu(o.oyun.path()), once);
        assert!(!yedek(&o).exists());
    }

    #[test]
    fn yedek_alinamazsa_oyuna_dokunulmaz() {
        let o = ortam();
        let once = goruntu(o.oyun.path());
        let dosya = o.oyun.path().join("Data/b.txt");
        let e = kur_ic(o.veri.path(), &o.istek, &|| false, &mut |_, _| {}, &mut |a| {
            if a == Adim::KayitAcildi {
                // Yedek yolunda dosya yerine klasör: kopyalanamaz.
                fs::create_dir_all(yedek_dosyalari(&yedek(&o)).join("Data/b.txt")).unwrap();
            }
            true
        })
        .unwrap_err();
        assert_eq!(e, YedekHatasi::Yedeklenemedi("Data/b.txt".into()));
        assert_eq!(fs::read_to_string(dosya).unwrap(), "orijinal-b");
        assert_eq!(goruntu(o.oyun.path()), once);
        assert!(!yedek(&o).exists());
    }

    #[test]
    fn iptal_gunluge_yazilir_ve_oyun_degismez() {
        let o = ortam();
        let once = goruntu(o.oyun.path());
        let n = Cell::new(0);
        let e = kur(o.veri.path(), &o.istek, &|| { n.set(n.get() + 1); n.get() > 1 }, &mut |_, _| {}).unwrap_err();
        assert_eq!(e, YedekHatasi::Iptal);
        assert_eq!(goruntu(o.oyun.path()), once);
        assert!(!yedek(&o).exists());
        let g = gunluk_oku(o.veri.path());
        assert_eq!((g[0].olay.as_str(), g[0].asama.as_deref()), ("iptal", Some("yedekleme")));
    }

    #[test]
    fn ikinci_kurulum_reddedilir_yedek_ezilmez() {
        let mut o = ortam();
        kur_basit(&o).unwrap();
        zip_yaz(&o.istek.zip_yolu, &[("a.txt", "baska")]);
        assert_eq!(kur_basit(&o).unwrap_err(), YedekHatasi::ZatenKurulu("y1".into()));
        o.istek.yama_id = "y2".into();
        assert_eq!(kur_basit(&o).unwrap_err(), YedekHatasi::ZatenKurulu("y1".into()));
        assert_eq!(fs::read_to_string(yedek_dosyalari(&yedek(&o)).join("a.txt")).unwrap(), "orijinal-a");
    }

    #[test]
    fn bozuk_kayit_varsa_yedek_ezilmez() {
        let o = ortam();
        kur_basit(&o).unwrap();
        fs::write(kayit_yolu(&yedek(&o)), "{ yarim").unwrap();
        zip_yaz(&o.istek.zip_yolu, &[("a.txt", "baska")]);
        assert_eq!(kur_basit(&o).unwrap_err(), YedekHatasi::KayitBozuk);
        assert_eq!(kaldir(o.veri.path(), "steam:1", "y1").unwrap_err(), YedekHatasi::KayitBozuk);
        assert!(yedek_dosyalari(&yedek(&o)).join("a.txt").exists());
    }

    #[test]
    fn kayit_yoksa_kaldirma_dosyalara_dokunmaz() {
        let o = ortam();
        let once = goruntu(o.oyun.path());
        assert_eq!(kaldir(o.veri.path(), "steam:1", "y1").unwrap_err(), YedekHatasi::KayitYok);
        assert_eq!(goruntu(o.oyun.path()), once);
    }

    #[test]
    fn hicbir_sey_degismeyecekse_kurulum_basarili_sayilmaz() {
        let o = ortam_ile(&[("a.txt", "orijinal-a")]);
        assert_eq!(kur_basit(&o).unwrap_err(), YedekHatasi::DegisiklikYok);
        assert!(!yedek(&o).exists());
    }

    #[test]
    fn gecersiz_zip_hicbir_sey_yazmaz() {
        let o = ortam_ile(&[("a.txt", "TR"), ("../kacak.txt", "x")]);
        let once = goruntu(o.oyun.path());
        assert!(matches!(kur_basit(&o).unwrap_err(), YedekHatasi::Plan(_)));
        assert_eq!(goruntu(o.oyun.path()), once);
        assert!(!yedek(&o).exists());
    }

    #[test]
    fn degistirilmis_kayit_klasor_disina_cikamaz() {
        let o = ortam();
        kur_basit(&o).unwrap();
        let disarisi = o.veri.path().join("onemli.txt");
        fs::write(&disarisi, "TR-a").unwrap();
        let mut k = kayit_oku(&yedek(&o)).unwrap();
        k.dosyalar[0].tur = DosyaTuru::Yeni;
        k.dosyalar[0].yol = disarisi.to_string_lossy().to_string();
        kayit_yaz(&yedek(&o), &k).unwrap();
        let r = kaldir(o.veri.path(), "steam:1", "y1").unwrap();
        assert_eq!(r.basarisiz.len(), 1);
        assert!(disarisi.exists());
    }

    #[test]
    fn cok_dosyali_yamada_isaretleme_parca_parca() {
        let adlar: Vec<String> = (0..450).map(|i| format!("d/{i}.txt")).collect();
        let zip: Vec<(&str, &str)> = adlar.iter().map(|a| (a.as_str(), "x")).collect();
        let o = ortam_ile(&zip);
        let once = goruntu(o.oyun.path());
        let mut isaret = 0;
        kur_ic(o.veri.path(), &o.istek, &|| false, &mut |_, _| {}, &mut |a| {
            isaret += usize::from(a == Adim::Isaretlendi);
            true
        })
        .unwrap();
        assert_eq!(isaret, 150);
        kaldir(o.veri.path(), "steam:1", "y1").unwrap();
        assert_eq!(goruntu(o.oyun.path()), once);
    }

    /// K8: "epic:a.b" ve "epic:a_b" aynı yedek klasörüne düşer. İkinci kurulum birincinin yedeğini silmemeli,
    /// ikincinin kimliğiyle birincinin kaydı kaldırılamamalı.
    #[test]
    fn cakisan_klasor_adi_baska_kurulumun_yedegini_silmez() {
        let mut o = ortam();
        o.istek.oyun_kimlik = "epic:a.b".into();
        kur_basit(&o).unwrap();
        let yedek = yedek_dizini(o.veri.path(), "epic:a.b", "y1");
        assert_eq!(yedek, yedek_dizini(o.veri.path(), "epic:a_b", "y1"));

        let o2 = ortam();
        let mut istek2 = o2.istek.clone();
        istek2.oyun_kimlik = "epic:a_b".into();
        istek2.zip_yolu = o.istek.zip_yolu.clone();
        zip_yaz(&istek2.zip_yolu, &[("a.txt", "TR-a")]);
        let e = kur(o.veri.path(), &istek2, &|| false, &mut |_, _| {}).unwrap_err();
        assert_eq!(e.kod(), "zaten_kurulu");
        assert_eq!(oku(&o2, "a.txt"), "orijinal-a");
        assert_eq!(fs::read_to_string(yedek_dosyalari(&yedek).join("a.txt")).unwrap(), "orijinal-a");

        assert_eq!(kaldir(o.veri.path(), "epic:a_b", "y1").unwrap_err(), YedekHatasi::KayitYok);
        assert_eq!(kaydi_temizle(o.veri.path(), "epic:a_b", "y1").unwrap_err(), YedekHatasi::KayitYok);
        assert_eq!(oku(&o, "a.txt"), "TR-a");
        kaldir(o.veri.path(), "epic:a.b", "y1").unwrap();
        assert_eq!(oku(&o, "a.txt"), "orijinal-a");
    }
}
