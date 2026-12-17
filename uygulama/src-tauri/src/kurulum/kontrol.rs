//! Kurulum öncesi kontroller ve kurulu yamanın durumu. Sözleşme: KURMA_PLANI.md bölüm 3.1, 3.4, 4.3.
//! Hiçbir program çalıştırılmaz; oyun dosyalarının içeriği değiştirilmez.
use super::indir::sha256_dosya;
use super::kayit::{oyun_kayitlari, tara, DosyaTuru, KayitDurumu, KurulumKaydi, TMP_UZANTISI};
use super::zip_plan::{baglanti_mi, guvenli_hedef};
use crate::tipler::{KartsizKurulum, Katalog, KurulumDurumu, Magaza, OyunEslesmesi, Yama};
use std::fs::{self, OpenOptions};
use std::path::{Path, PathBuf};

/// Aynı sürücüde gereken boş yer: indirme boyutunun katı.
const KAT_ORTAK: u64 = 3;
/// Ayrı sürücülerde: veri tarafı (zip + yedek) ve oyun tarafı (açılmış dosyalar).
const KAT_VERI: u64 = 3;
const KAT_OYUN: u64 = 2;
/// Çalışan oyun ararken inilen en fazla klasör derinliği ve bakılan en fazla girdi.
const EXE_DERINLIK: u8 = 5;
const EXE_GIRDI: usize = 20_000;

#[derive(Debug, PartialEq, Eq)]
pub enum KontrolHatasi {
    OyunKlasoruYok,
    /// `kontrol_dosyasi` oyun klasöründe yok: yanlış klasör.
    KontrolDosyasiYok(String),
    ZatenKurulu,
    OyunCalisiyor(String),
    Yazilamiyor,
    /// `oyun_surucusu`: eksik olan oyunun sürücüsü mü, program verisininki mi.
    YerYok { oyun_surucusu: bool, gereken: u64, bos: u64 },
}

impl KontrolHatasi {
    pub fn kod(&self) -> &'static str {
        match self {
            Self::OyunKlasoruYok => "oyun_klasoru_yok",
            Self::KontrolDosyasiYok(_) => "yanlis_klasor",
            Self::ZatenKurulu => "zaten_kurulu",
            Self::OyunCalisiyor(_) => "oyun_calisiyor",
            Self::Yazilamiyor => "yazilamiyor",
            Self::YerYok { .. } => "yer_yok",
        }
    }
    pub fn mesaj(&self) -> String {
        match self {
            Self::OyunKlasoruYok => "Oyun klasörü bulunamadı.".into(),
            Self::KontrolDosyasiYok(d) => {
                format!("Oyun klasöründe beklenen dosya yok ({d}). Yanlış klasör olabilir; kurulum yapılmadı.")
            }
            Self::ZatenKurulu => "Bu oyunda kurulu bir yama var. Önce onu kaldırın.".into(),
            Self::OyunCalisiyor(d) => format!("Önce oyunu kapatın ({d} kullanımda)."),
            Self::Yazilamiyor => "Bu oyun korumalı bir klasörde. Programı yönetici olarak açmadan kuramıyoruz. \
                Seçenekler: oyunu Steam kütüphanesini `C:\\Program Files` dışına (ör. `D:\\SteamLibrary`) taşıyın, \
                ya da ekip sayfasından elle kurun."
                .into(),
            Self::YerYok { oyun_surucusu, gereken, bos } => format!(
                "{} sürücüsünde yeterli boş yer yok: {} MB gerekiyor, {} MB var.",
                if *oyun_surucusu { "Oyunun bulunduğu" } else { "Program verisinin bulunduğu" },
                gereken.div_ceil(1024 * 1024),
                bos / (1024 * 1024),
            ),
        }
    }
}

// ---- oyun çalışıyor mu ----

/// Çalışan bir programın dosyası yazma için açılamaz (Windows paylaşım ihlali, 32 / 33).
/// Açma denemesi dosyayı değiştirmez. Salt okunur / izinsiz dosya "çalışıyor" sayılmaz.
fn kilitli_mi(yol: &Path) -> bool {
    cfg!(windows)
        && OpenOptions::new()
            .write(true)
            .open(yol)
            .is_err_and(|e| matches!(e.raw_os_error(), Some(32 | 33)))
}

fn exe_bul(dizin: &Path, derinlik: u8, kalan: &mut usize) -> Option<PathBuf> {
    for e in fs::read_dir(dizin).ok()?.flatten() {
        if *kalan == 0 {
            return None;
        }
        *kalan -= 1;
        let p = e.path();
        let Ok(m) = fs::symlink_metadata(&p) else { continue };
        if baglanti_mi(&m) {
            continue;
        }
        if m.is_dir() {
            if derinlik > 0 {
                if let Some(b) = exe_bul(&p, derinlik - 1, kalan) {
                    return Some(b);
                }
            }
        } else if p.extension().is_some_and(|u| u.eq_ignore_ascii_case("exe")) && kilitli_mi(&p) {
            return Some(p);
        }
    }
    None
}

/// Oyun klasöründeki bir `.exe` (ya da `ek` listesindeki bir dosya) kullanımdaysa adını döner.
/// Kurmadan ve kaldırmadan önce çağrılır.
pub fn oyun_calisiyor(oyun_klasoru: &Path, ek: &[&str]) -> Option<String> {
    let bulunan = ek
        .iter()
        .filter_map(|g| guvenli_hedef(oyun_klasoru, g).ok())
        .find(|p| p.is_file() && kilitli_mi(p))
        .or_else(|| exe_bul(oyun_klasoru, EXE_DERINLIK, &mut { EXE_GIRDI }))?;
    bulunan.file_name().map(|a| a.to_string_lossy().to_string())
}

// ---- yazma denemesi ----

/// Geçici boş dosya oluşturup siler. Klasör yoluna bakarak tahmin yürütülmez.
pub fn yazilabilir_mi(dizin: &Path) -> bool {
    let yol = dizin.join(format!("yazma-denemesi-{}{TMP_UZANTISI}", std::process::id()));
    match OpenOptions::new().write(true).create_new(true).open(&yol) {
        Ok(f) => {
            drop(f);
            fs::remove_file(&yol).is_ok()
        }
        // Önceki denemeden kalan artık: silinebiliyorsa klasör yazılabilir.
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => fs::remove_file(&yol).is_ok(),
        Err(_) => false,
    }
}

// ---- boş yer ----

fn var_olan_ata(yol: &Path) -> &Path {
    yol.ancestors().find(|a| a.exists()).unwrap_or(yol)
}

#[cfg(windows)]
mod win {
    use std::os::windows::ffi::OsStrExt;
    use std::path::Path;

    #[link(name = "kernel32")]
    extern "system" {
        fn GetDiskFreeSpaceExW(dizin: *const u16, kullanilabilir: *mut u64, toplam: *mut u64, bos: *mut u64) -> i32;
        fn GetVolumePathNameW(yol: *const u16, kok: *mut u16, uzunluk: u32) -> i32;
    }

    fn genis(yol: &Path) -> Vec<u16> {
        yol.as_os_str().encode_wide().chain([0]).collect()
    }

    pub fn bos_yer(dizin: &Path) -> Option<u64> {
        let d = genis(dizin);
        let mut kullanilabilir = 0u64;
        // SAFETY: `d` sıfırla biter; çıktı işaretçisi geçerli, kullanılmayanlar null.
        let ok = unsafe { GetDiskFreeSpaceExW(d.as_ptr(), &mut kullanilabilir, std::ptr::null_mut(), std::ptr::null_mut()) };
        (ok != 0).then_some(kullanilabilir)
    }

    pub fn surucu(yol: &Path) -> Option<String> {
        let y = genis(yol);
        let mut kok = [0u16; 261];
        // SAFETY: `y` sıfırla biter; tampon uzunluğu doğru veriliyor.
        let ok = unsafe { GetVolumePathNameW(y.as_ptr(), kok.as_mut_ptr(), kok.len() as u32) };
        let n = kok.iter().position(|&c| c == 0)?;
        (ok != 0).then(|| String::from_utf16_lossy(&kok[..n]).to_lowercase())
    }
}

#[cfg(not(windows))]
mod win {
    use std::path::Path;
    pub fn bos_yer(_: &Path) -> Option<u64> {
        None
    }
    pub fn surucu(_: &Path) -> Option<String> {
        None
    }
}

/// Sürücü bilgisi testlerde değiştirilebilsin diye.
struct Disk<'a> {
    bos_yer: &'a dyn Fn(&Path) -> Option<u64>,
    surucu: &'a dyn Fn(&Path) -> Option<String>,
}

/// Boş yer okunamazsa engellenmez: kopyalama yarıda kalırsa zaten otomatik geri alınır.
fn yer_kontrol(veri: &Path, oyun: &Path, boyut: u64, disk: &Disk) -> Result<(), KontrolHatasi> {
    let veri = var_olan_ata(veri);
    let ayri = match ((disk.surucu)(veri), (disk.surucu)(oyun)) {
        (Some(a), Some(b)) => a != b,
        _ => false,
    };
    let istenen: &[(&Path, u64, bool)] = if ayri {
        &[(veri, KAT_VERI, false), (oyun, KAT_OYUN, true)]
    } else {
        &[(oyun, KAT_ORTAK, true)]
    };
    for &(dizin, kat, oyun_surucusu) in istenen {
        let gereken = boyut.saturating_mul(kat);
        if let Some(bos) = (disk.bos_yer)(dizin) {
            if bos < gereken {
                return Err(KontrolHatasi::YerYok { oyun_surucusu, gereken, bos });
            }
        }
    }
    Ok(())
}

// ---- ön kontrol (KURMA_PLANI 3.1 adım 1) ----

/// Tüm alanlar Rust'taki katalog ve tarayıcıdan gelir. Kurulabilirlik denetimi `eslestirme::baslangic_durumu`'dadır.
pub struct OnKontrol<'a> {
    pub veri: &'a Path,
    pub oyun_kimlik: &'a str,
    pub oyun_klasoru: &'a Path,
    pub kontrol_dosyasi: &'a str,
    pub alt_klasor: Option<&'a str>,
    /// İndirilecek zip'in katalogdaki boyutu.
    pub boyut: u64,
    /// Güncelle / Yeniden kur: bu oyundaki mevcut kayıt kaldırılıp yenisi kurulacak.
    pub yenileme: bool,
}

/// İndirmeye başlamadan önce çağrılır.
pub fn on_kontrol(i: &OnKontrol) -> Result<(), KontrolHatasi> {
    on_kontrol_ic(i, &Disk { bos_yer: &win::bos_yer, surucu: &win::surucu })
}

fn on_kontrol_ic(i: &OnKontrol, disk: &Disk) -> Result<(), KontrolHatasi> {
    let oyun = i.oyun_klasoru;
    if !oyun.is_dir() {
        return Err(KontrolHatasi::OyunKlasoruYok);
    }
    // Boş kontrol dosyası = makine paketi (her şey üstüne yazılır): dosya-varlık denetimi atlanır.
    if !i.kontrol_dosyasi.is_empty() && !guvenli_hedef(oyun, i.kontrol_dosyasi).is_ok_and(|p| p.is_file()) {
        return Err(KontrolHatasi::KontrolDosyasiYok(i.kontrol_dosyasi.to_string()));
    }
    if !i.yenileme && !oyun_kayitlari(i.veri, i.oyun_kimlik).is_empty() {
        return Err(KontrolHatasi::ZatenKurulu);
    }
    if let Some(ad) = oyun_calisiyor(oyun, &[i.kontrol_dosyasi]) {
        return Err(KontrolHatasi::OyunCalisiyor(ad));
    }
    // Oyun kökü ve (varsa) hedef alt klasörün diskte olan en derin parçası.
    let hedef = match i.alt_klasor {
        Some(a) => guvenli_hedef(oyun, a).map_err(|_| KontrolHatasi::Yazilamiyor)?,
        None => oyun.to_path_buf(),
    };
    if !yazilabilir_mi(oyun) || !yazilabilir_mi(var_olan_ata(&hedef)) {
        return Err(KontrolHatasi::Yazilamiyor);
    }
    yer_kontrol(i.veri, oyun, i.boyut, disk)
}

// ---- kurulu dosyalar ----

/// Kayıttaki dosyaların diskteki hali.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Olcum {
    /// Yamanın içeriğini taşıyan ve orijinalden farklı (değişmiş ya da yeni eklenmiş) dosyalar.
    pub degisen: u32,
    /// Yamadaki hali orijinalle zaten aynı olanlar.
    pub ayni: u32,
    /// Eksik, okunamayan ya da kurulandan farklı olanlar.
    pub tutmayan: Vec<String>,
}

impl Olcum {
    /// Kurulum "gerçekten değişiklik yaptı" ve hâlâ yerinde mi.
    pub fn gercekten_degisti(&self) -> bool {
        self.degisen > 0 && self.tutmayan.is_empty()
    }
}

/// Yalnızca kayıttaki dosyalar okunur. v1 yalnız `zip`; `exe` açılırsa klasör karşılaştırmasına genişler.
pub fn olc(k: &KurulumKaydi) -> Olcum {
    let oyun = Path::new(&k.oyun_klasoru);
    let mut o = Olcum::default();
    for d in &k.dosyalar {
        let diskte = guvenli_hedef(oyun, &d.yol).ok().and_then(|p| sha256_dosya(&p).ok());
        if diskte.as_deref() != Some(d.sha256.as_str()) {
            o.tutmayan.push(d.yol.clone());
        } else if d.tur == DosyaTuru::Degisti && d.yedek_sha256.as_deref() == Some(d.sha256.as_str()) {
            o.ayni += 1;
        } else {
            o.degisen += 1;
        }
    }
    o
}

/// Katalogdaki yama kurulu olandan farklı mı. Katalogda kurulum bilgisi yoksa (katalogdan kaldırılmış) hayır.
fn katalog_daha_yeni(k: &KurulumKaydi, yama: &Yama, kurulabilir: bool) -> bool {
    let Some(dosya) = yama.kurulum.as_ref().and_then(|x| x.dosya.as_ref()) else { return false };
    kurulabilir
        && (dosya.sha256 != k.zip_sha256 || (yama.yama_surumu.is_some() && yama.yama_surumu != k.yama_surumu))
}

/// Kataloğa bakmadan kaydın hali: `Yarim`, `KuruluBozulmus` ya da `Kurulu`.
fn temel_durum(k: &KurulumKaydi) -> KurulumDurumu {
    if k.durum == KayitDurumu::Basladi {
        KurulumDurumu::Yarim
    } else if !olc(k).tutmayan.is_empty() {
        KurulumDurumu::KuruluBozulmus
    } else {
        KurulumDurumu::Kurulu
    }
}

/// Bir kurulum kaydının kart durumu. `kurulabilir`: katalog bu yamayı şu an programdan kurdurabiliyor mu.
pub fn kayit_durumu(k: &KurulumKaydi, yama: &Yama, kurulabilir: bool) -> KurulumDurumu {
    match temel_durum(k) {
        KurulumDurumu::Kurulu if katalog_daha_yeni(k, yama, kurulabilir) => KurulumDurumu::KuruluEski,
        d => d,
    }
}

/// Elle eklenen oyunların kimliği silinip yeniden kullanılabilir; orada klasör de tutmalı.
fn ayni_oyun(k: &KurulumKaydi, e: &OyunEslesmesi) -> bool {
    k.oyun_kimlik == e.oyun.kimlik
        && (e.oyun.magaza != Magaza::Elle || k.oyun_klasoru.eq_ignore_ascii_case(&e.oyun.klasor))
}

/// Eşleştirme sonucuna kurulu yamaların durumunu işler; kartı olmayan kayıtları ayrıca döner.
pub fn durumlari_uygula(eslesmeler: &mut [OyunEslesmesi], katalog: &Katalog, veri: &Path) -> Vec<KartsizKurulum> {
    let mut kartsiz = Vec::new();
    for k in tara(veri).kayitlar {
        let eslesme = eslesmeler.iter_mut().find(|e| ayni_oyun(&k, e));
        let mut oyun_adi = None;
        if let Some(e) = eslesme {
            oyun_adi = Some(e.oyun.ad.clone());
            let build = e.oyun.build_id;
            if let Some(kart) = e.kartlar.iter_mut().find(|c| c.yama.id == k.yama_id) {
                let kurulabilir = kart.kurulum_durumu == KurulumDurumu::Kurulabilir;
                kart.kurulum_durumu = kayit_durumu(&k, &kart.yama, kurulabilir);
                kart.kurulu_surum = k.yama_surumu.clone();
                kart.kurulum_tarihi = Some(k.tarih.clone());
                kart.oyun_guncellendi = matches!(kart.kurulum_durumu, KurulumDurumu::Kurulu | KurulumDurumu::KuruluEski)
                    && k.build_id.zip(build).is_some_and(|(a, b)| a != b);
                continue;
            }
        }
        // Taramada yoksa klasör adı.
        let oyun_adi = oyun_adi.unwrap_or_else(|| {
            Path::new(&k.oyun_klasoru)
                .file_name()
                .map_or_else(|| k.oyun_kimlik.clone(), |a| a.to_string_lossy().to_string())
        });
        let ekip_adi = katalog
            .yamalar
            .iter()
            .find(|y| y.id == k.yama_id)
            .and_then(|y| katalog.ekipler.iter().find(|e| e.id == y.ekip_id))
            .map(|e| e.ad.clone());
        kartsiz.push(KartsizKurulum {
            durum: temel_durum(&k),
            oyun_adi,
            ekip_adi,
            oyun_kimlik: k.oyun_kimlik,
            yama_id: k.yama_id,
            yama_surumu: k.yama_surumu,
            tarih: k.tarih,
        });
    }
    kartsiz
}

#[cfg(test)]
mod testler {
    use super::*;
    use crate::kurulum::kayit::{kayit_yaz, yedek_dizini, DosyaDurumu, KayitDosya};
    use crate::tipler::*;

    fn sha(icerik: &str) -> String {
        let d = tempfile::tempdir().unwrap();
        fs::write(d.path().join("x"), icerik).unwrap();
        sha256_dosya(&d.path().join("x")).unwrap()
    }

    struct Ortam {
        veri: tempfile::TempDir,
        oyun: tempfile::TempDir,
    }

    fn ortam() -> Ortam {
        let veri = tempfile::tempdir().unwrap();
        let oyun = tempfile::tempdir().unwrap();
        fs::create_dir_all(oyun.path().join("bin")).unwrap();
        fs::write(oyun.path().join("bin/oyun.exe"), "exe").unwrap();
        Ortam { veri, oyun }
    }

    fn istek(o: &Ortam) -> OnKontrol<'_> {
        OnKontrol {
            veri: o.veri.path(),
            oyun_kimlik: "steam:1",
            oyun_klasoru: o.oyun.path(),
            kontrol_dosyasi: "bin/oyun.exe",
            alt_klasor: Some("Data/tr"),
            boyut: 100,
            yenileme: false,
        }
    }

    fn dosya(yol: &str, tur: DosyaTuru, icerik: &str, yedek: Option<&str>) -> KayitDosya {
        KayitDosya {
            yol: yol.into(),
            tur,
            durum: DosyaDurumu::Yazildi,
            sha256: sha(icerik),
            boyut: icerik.len() as u64,
            yedek_sha256: yedek.map(sha),
        }
    }

    /// Diske yamalı dosyaları ve kaydını koyar.
    fn kurulu(o: &Ortam, durum: KayitDurumu) -> KurulumKaydi {
        fs::write(o.oyun.path().join("a.txt"), "TR-a").unwrap();
        fs::write(o.oyun.path().join("c.txt"), "TR-c").unwrap();
        let k = KurulumKaydi {
            surum: 1,
            oyun_kimlik: "steam:1".into(),
            yama_id: "y1".into(),
            yama_surumu: Some("1.0".into()),
            zip_sha256: "a".repeat(64),
            tarih: "2026-11-28T10:00:00Z".into(),
            build_id: None,
            oyun_klasoru: o.oyun.path().to_string_lossy().to_string(),
            durum,
            yedek_tamam: true, temizleme: false,
            yeni_klasorler: vec![],
            dosyalar: vec![
                dosya("a.txt", DosyaTuru::Degisti, "TR-a", Some("orijinal")),
                dosya("c.txt", DosyaTuru::Yeni, "TR-c", None),
            ],
            makine: None,
        };
        kayit_yaz(&yedek_dizini(o.veri.path(), "steam:1", "y1"), &k).unwrap();
        k
    }

    fn yama(surum: &str, zip_sha: &str) -> Yama {
        Yama {
            id: "y1".into(), oyun_id: "a".into(), ekip_id: "e".into(), ucret: Ucret::Ucretsiz, fiyat_notu: None,
            yontem: Yontem::Elle, oyun_surumu: None, steam_build_id: None, yama_surumu: Some(surum.into()),
            link: "https://example.com".into(), guncelleme_tarihi: None, son_kontrol_tarihi: "2026-11-01".into(),
            uyarilar: None,
            dublaj_var: None,
            kurulum: Some(Kurulum {
                tur: KurulumTuru::Zip,
                izin_tarihi: "2026-11-20".into(),
                dosya: Some(KurulumDosyasi { url: "https://example.com/y.zip".into(), sha256: zip_sha.into(), boyut: 1 }),
                hedef: None,
                izinli_uzantilar: None,
                notlar: None,
                makine: None,
            }),
        }
    }

    fn disk_ile(
        i: &OnKontrol,
        ayri: bool,
        veri_bos: u64,
        oyun_bos: u64,
    ) -> Result<(), KontrolHatasi> {
        let veri = i.veri.to_path_buf();
        let bos = |p: &Path| Some(if p == veri { veri_bos } else { oyun_bos });
        let surucu = |p: &Path| Some(if ayri && p == veri { "d:\\".to_string() } else { "c:\\".to_string() });
        on_kontrol_ic(i, &Disk { bos_yer: &bos, surucu: &surucu })
    }

    #[test]
    fn on_kontrol_gecer_ve_artik_birakmaz() {
        let o = ortam();
        assert_eq!(on_kontrol(&istek(&o)), Ok(()));
        let adlar: Vec<_> = fs::read_dir(o.oyun.path()).unwrap().flatten().map(|e| e.file_name()).collect();
        assert_eq!(adlar, ["bin"]);
    }

    #[test]
    fn klasor_ve_kontrol_dosyasi() {
        let o = ortam();
        let mut i = istek(&o);
        i.kontrol_dosyasi = "bin/baska.exe";
        assert_eq!(on_kontrol(&i), Err(KontrolHatasi::KontrolDosyasiYok("bin/baska.exe".into())));
        i.kontrol_dosyasi = "../oyun.exe";
        assert!(matches!(on_kontrol(&i), Err(KontrolHatasi::KontrolDosyasiYok(_))));
        let yok = o.oyun.path().join("yok");
        i.oyun_klasoru = &yok;
        assert_eq!(on_kontrol(&i), Err(KontrolHatasi::OyunKlasoruYok));
    }

    #[test]
    fn kayit_varken_ikinci_kurulum_yok() {
        let o = ortam();
        kurulu(&o, KayitDurumu::Tamam);
        assert_eq!(on_kontrol(&istek(&o)), Err(KontrolHatasi::ZatenKurulu));
    }

    #[cfg(windows)]
    #[test]
    fn calisan_oyun_algilanir() {
        use std::os::windows::fs::OpenOptionsExt;
        let o = ortam();
        fs::create_dir_all(o.oyun.path().join("A/Binaries/Win64")).unwrap();
        let derin = o.oyun.path().join("A/Binaries/Win64/Gercek.EXE");
        fs::write(&derin, "x").unwrap();
        assert_eq!(oyun_calisiyor(o.oyun.path(), &[]), None);
        // Yalnızca okumaya paylaşılan açık dosya: çalışan exe ile aynı davranış.
        let tutan = OpenOptions::new().read(true).share_mode(1).open(&derin).unwrap();
        assert_eq!(oyun_calisiyor(o.oyun.path(), &[]).as_deref(), Some("Gercek.EXE"));
        assert_eq!(on_kontrol(&istek(&o)), Err(KontrolHatasi::OyunCalisiyor("Gercek.EXE".into())));
        drop(tutan);
        assert_eq!(on_kontrol(&istek(&o)), Ok(()));
    }

    #[cfg(windows)]
    #[test]
    fn salt_okunur_exe_calisiyor_sayilmaz() {
        let o = ortam();
        let exe = o.oyun.path().join("bin/oyun.exe");
        let mut izin = fs::metadata(&exe).unwrap().permissions();
        izin.set_readonly(true);
        fs::set_permissions(&exe, izin.clone()).unwrap();
        assert_eq!(oyun_calisiyor(o.oyun.path(), &["bin/oyun.exe"]), None);
        #[allow(clippy::permissions_set_readonly_false)]
        izin.set_readonly(false);
        fs::set_permissions(&exe, izin).unwrap();
    }

    #[test]
    fn yazma_denemesi() {
        let o = ortam();
        assert!(yazilabilir_mi(o.oyun.path()));
        // Klasör olmayan yol: yazılamaz.
        assert!(!yazilabilir_mi(&o.oyun.path().join("bin/oyun.exe")));
        let mut i = istek(&o);
        i.alt_klasor = Some("bin/oyun.exe");
        assert_eq!(on_kontrol(&i), Err(KontrolHatasi::Yazilamiyor));
    }

    #[test]
    fn bos_yer_ayni_surucu() {
        let o = ortam();
        let i = istek(&o);
        assert_eq!(disk_ile(&i, false, 0, 300), Ok(()));
        assert_eq!(
            disk_ile(&i, false, 0, 299),
            Err(KontrolHatasi::YerYok { oyun_surucusu: true, gereken: 300, bos: 299 })
        );
    }

    #[test]
    fn bos_yer_iki_surucu_ayri() {
        let o = ortam();
        let i = istek(&o);
        assert_eq!(disk_ile(&i, true, 300, 200), Ok(()));
        assert_eq!(
            disk_ile(&i, true, 299, 10_000),
            Err(KontrolHatasi::YerYok { oyun_surucusu: false, gereken: 300, bos: 299 })
        );
        assert_eq!(
            disk_ile(&i, true, 10_000, 199),
            Err(KontrolHatasi::YerYok { oyun_surucusu: true, gereken: 200, bos: 199 })
        );
    }

    #[cfg(windows)]
    #[test]
    fn gercek_disk_bilgisi_okunur() {
        let d = tempfile::tempdir().unwrap();
        assert!(win::bos_yer(d.path()).is_some_and(|b| b > 0));
        assert!(win::surucu(d.path()).is_some_and(|s| s.ends_with('\\')));
        let mut i = ortam();
        let _ = &mut i;
        let mut k = istek(&i);
        k.boyut = u64::MAX;
        assert!(matches!(on_kontrol(&k), Err(KontrolHatasi::YerYok { .. })));
    }

    #[test]
    fn olcum_gercek_degisikligi_gosterir() {
        let o = ortam();
        let mut k = kurulu(&o, KayitDurumu::Tamam);
        assert_eq!(olc(&k), Olcum { degisen: 2, ayni: 0, tutmayan: vec![] });
        assert!(olc(&k).gercekten_degisti());
        // Antivirüs sildi.
        fs::remove_file(o.oyun.path().join("c.txt")).unwrap();
        assert_eq!(olc(&k).tutmayan, ["c.txt"]);
        assert!(!olc(&k).gercekten_degisti());
        // Hiçbir şeyi değiştirmeyen "kurulum".
        k.dosyalar = vec![dosya("a.txt", DosyaTuru::Degisti, "TR-a", Some("TR-a"))];
        assert_eq!(olc(&k), Olcum { degisen: 0, ayni: 1, tutmayan: vec![] });
        assert!(!olc(&k).gercekten_degisti());
    }

    #[test]
    fn durumlar() {
        let o = ortam();
        let k = kurulu(&o, KayitDurumu::Tamam);
        let ayni = yama("1.0", &"a".repeat(64));
        assert_eq!(kayit_durumu(&k, &ayni, true), KurulumDurumu::Kurulu);
        assert_eq!(kayit_durumu(&k, &yama("1.1", &"a".repeat(64)), true), KurulumDurumu::KuruluEski);
        let yeni_zip = yama("1.0", &"b".repeat(64));
        assert_eq!(kayit_durumu(&k, &yeni_zip, true), KurulumDurumu::KuruluEski);
        assert_eq!(kayit_durumu(&k, &yeni_zip, false), KurulumDurumu::Kurulu, "kurulabilir değilse güncelleme yok");
        // Oyun güncellemesi dosyanın üstüne yazdı.
        fs::write(o.oyun.path().join("a.txt"), "oyun güncellendi").unwrap();
        assert_eq!(kayit_durumu(&k, &yeni_zip, true), KurulumDurumu::KuruluBozulmus);
        let mut yarim = k.clone();
        yarim.durum = KayitDurumu::Basladi;
        assert_eq!(kayit_durumu(&yarim, &ayni, true), KurulumDurumu::Yarim);
    }

    #[test]
    fn eslestirme_sonucuna_islenir() {
        let o = ortam();
        kurulu(&o, KayitDurumu::Tamam);
        let kart = |id: &str| YamaKarti {
            kurulum_durumu: KurulumDurumu::Kurulabilir,
            kurulu_surum: None,
            kurulum_tarihi: None,
            oyun_guncellendi: false,
            yama: Yama { id: id.into(), ..yama("1.0", &"a".repeat(64)) },
            ekip: Ekip {
                id: "e".into(), ad: "e".into(), site: None, discord: None, iletisim: None, not: None,
            },
            surum_uyarisi: SurumUyarisi::Bilinmiyor,
            beklenen_build: None,
            mevcut_build: None,
        };
        let eslesme = |kimlik: &str| OyunEslesmesi {
            oyun: YukluOyun {
                kimlik: kimlik.into(), magaza: Magaza::Steam, ad: "X".into(),
                klasor: o.oyun.path().to_string_lossy().to_string(),
                steam_appid: None, build_id: None, epic_id: None, gog_id: None, exe_adlari: vec![],
            },
            katalog_oyun_id: Some("a".into()),
            durum: EslesmeDurumu::YamaVar,
            kartlar: vec![kart("y1"), kart("y2")],
        };
        let mut s = vec![eslesme("steam:1"), eslesme("steam:2")];
        s[0].oyun.build_id = Some(9);
        let bos = Katalog {
            sema_surumu: 2, katalog_tarihi: "2026-11-28".into(), ornek: None,
            oyunlar: vec![], ekipler: vec![], yamalar: vec![], beklenenler: vec![],
        };
        assert!(durumlari_uygula(&mut s, &bos, o.veri.path()).is_empty());
        assert_eq!(s[0].kartlar[0].kurulum_durumu, KurulumDurumu::Kurulu);
        assert_eq!(s[0].kartlar[0].kurulu_surum.as_deref(), Some("1.0"));
        assert!(s[0].kartlar[0].kurulum_tarihi.is_some());
        assert!(!s[0].kartlar[0].oyun_guncellendi, "kayıtta build yoksa söylenmez");
        assert_eq!(s[0].kartlar[1].kurulum_durumu, KurulumDurumu::Kurulabilir);
        assert!(s[1].kartlar.iter().all(|k| k.kurulum_durumu == KurulumDurumu::Kurulabilir && k.kurulu_surum.is_none()));
    }

    /// Kart kaybolsa da kurulum listede kalır: izin geri çekildi / yama silindi / resmî Türkçe / oyun bulunamadı.
    #[test]
    fn karti_olmayan_kurulum_listelenir() {
        let o = ortam();
        kurulu(&o, KayitDurumu::Tamam);
        let mut katalog = Katalog {
            sema_surumu: 2, katalog_tarihi: "2026-11-28".into(), ornek: None, oyunlar: vec![],
            ekipler: vec![Ekip {
                id: "e".into(), ad: "Ekip E".into(), site: None, discord: None, iletisim: None, not: None,
            }],
            yamalar: vec![yama("1.0", &"a".repeat(64))],
            beklenenler: vec![],
        };
        let mut s = vec![OyunEslesmesi {
            oyun: YukluOyun {
                kimlik: "steam:1".into(), magaza: Magaza::Steam, ad: "Oyun Adı".into(),
                klasor: o.oyun.path().to_string_lossy().to_string(),
                steam_appid: None, build_id: None, epic_id: None, gog_id: None, exe_adlari: vec![],
            },
            katalog_oyun_id: Some("a".into()),
            durum: EslesmeDurumu::ResmiTurkce,
            kartlar: vec![],
        }];
        let r = durumlari_uygula(&mut s, &katalog, o.veri.path());
        assert_eq!(r.len(), 1);
        assert_eq!((r[0].oyun_adi.as_str(), r[0].ekip_adi.as_deref()), ("Oyun Adı", Some("Ekip E")));
        assert_eq!(r[0].durum, KurulumDurumu::Kurulu);

        katalog.yamalar.clear();
        let r = durumlari_uygula(&mut [], &katalog, o.veri.path());
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].ekip_adi, None);
        assert_eq!(r[0].oyun_adi, o.oyun.path().file_name().unwrap().to_string_lossy());
    }
}
