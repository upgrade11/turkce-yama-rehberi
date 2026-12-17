//! Ortak veri tipleri. TS karşılığı: src/api/tipler.ts. Kaynak: MIMARI.md bölüm 3.
#![allow(dead_code)]
use serde::{Deserialize, Serialize};

// ---- Katalog (katalog/katalog.schema.json'a göre) ----
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Ucret { Ucretsiz, Ucretli, ErkenErisimUcretli }

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Yontem { Makine, Elle, Karisik, Bilinmiyor }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Katalog {
    pub sema_surumu: u32,
    pub katalog_tarihi: String,
    pub ornek: Option<bool>,
    pub oyunlar: Vec<Oyun>,
    pub ekipler: Vec<Ekip>,
    pub yamalar: Vec<Yama>,
    /// Duyurulmuş ama henüz yaması çıkmamış oyunlar (katalogda isteğe bağlı).
    #[serde(default)]
    pub beklenenler: Vec<Beklenen>,
}

/// Türkçesi beklenen oyun: duyurulmuş, katalogda yaması yok.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Beklenen {
    pub id: String,
    pub ad: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub steam_appid: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duyuru_tarihi: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kaynak_link: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub not: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Oyun {
    pub id: String,
    pub ad: String,
    pub steam_appid: Option<u32>,
    pub epic_id: Option<String>,
    pub gog_id: Option<String>,
    pub exe_adlari: Option<Vec<String>>,
    pub resmi_turkce: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ekip {
    pub id: String,
    pub ad: String,
    pub site: Option<String>,
    pub discord: Option<String>,
    pub iletisim: Option<String>,
    pub not: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Yama {
    pub id: String,
    pub oyun_id: String,
    pub ekip_id: String,
    pub ucret: Ucret,
    pub fiyat_notu: Option<String>,
    pub yontem: Yontem,
    pub oyun_surumu: Option<String>,
    pub steam_build_id: Option<u64>,
    pub yama_surumu: Option<String>,
    pub link: String,
    pub guncelleme_tarihi: Option<String>,
    pub son_kontrol_tarihi: String,
    pub uyarilar: Option<Vec<String>>,
    /// Yamada Türkçe seslendirme (dublaj) var mı. Sitede yazmıyorsa alan hiç yok.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dublaj_var: Option<bool>,
    /// Şema 2: programın içinden kurulum bilgisi (yalnızca ekip izin verdiyse).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kurulum: Option<Kurulum>,
}


#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum KurulumTuru { Zip, Exe, ModYukleyici, Makine }

/// Makine Çeviri paketi kurulumu: .makine arşivi + adım listesi.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KurulumMakine {
    /// API'deki installMethod.type değeri (direct, script, overlay, ...).
    pub tur: String,
    /// Çalıştırılacak adımlar; boşsa paketteki her şey üstüne yazılır (overlay).
    #[serde(default)]
    pub adimlar: Vec<MakineAdimi>,
}

/// Tek bir makine adımı. Alan adları katalog üretim script'i ile aynıdır.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MakineAdimi {
    /// copy | copyDir | overlay | delete | run | installFont | setSteamLanguage | rename | copyToDesktop
    pub action: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub src: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dest: Option<String>,
    /// run adımı için oyun-göreli exe yolu.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exe: Option<String>,
    /// run adımı için alternatif exe yolu (ilk bulunamazsa denenir).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fallback: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub args: Option<Vec<String>>,
    /// run adımı çalışma dizini; "package" özel değeridir.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub work_dir: Option<String>,
    /// setSteamLanguage / installFont için dil veya dosya adı.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KurulumDosyasi {
    pub url: String,
    pub sha256: String,
    pub boyut: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KurulumHedefi {
    pub kok: String,
    pub alt_klasor: Option<String>,
    pub kontrol_dosyasi: String,
    pub zip_ic_kok: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Kurulum {
    pub tur: KurulumTuru,
    pub izin_tarihi: String,
    pub dosya: Option<KurulumDosyasi>,
    pub hedef: Option<KurulumHedefi>,
    pub izinli_uzantilar: Option<Vec<String>>,
    pub notlar: Option<Vec<String>>,
    /// Şema 2 (makine): yalnızca tur == makine iken doludur.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub makine: Option<KurulumMakine>,
}

/// Öneri formu ve vitrin için katalog özeti: yalnızca gerekli hafif alanlar.
#[derive(Debug, Clone, Serialize)]
pub struct KisaOyun {
    pub id: String,
    pub ad: String,
    pub steam_appid: Option<u32>,
    pub resmi_turkce: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct KisaYama {
    pub id: String,
    pub oyun_id: String,
    pub ekip_id: String,
    pub ucret: Ucret,
    pub yontem: Yontem,
    pub link: String,
    pub fiyat_notu: Option<String>,
    pub yama_surumu: Option<String>,
    pub dublaj_var: Option<bool>,
}

#[derive(Debug, Clone, Serialize)]
pub struct KisaEkip {
    pub id: String,
    pub ad: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct KatalogOzet {
    pub oyunlar: Vec<KisaOyun>,
    pub yamalar: Vec<KisaYama>,
    pub ekipler: Vec<KisaEkip>,
    /// Türkçesi beklenenler; boşsa UI'da bölüm hiç görünmez.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub beklenenler: Vec<Beklenen>,
}

// ---- Uygulama tipleri ----
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Magaza { Steam, Epic, Gog, Elle }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct YukluOyun {
    pub kimlik: String,
    pub magaza: Magaza,
    pub ad: String,
    pub klasor: String,
    pub steam_appid: Option<u32>,
    pub build_id: Option<u64>,
    pub epic_id: Option<String>,
    pub gog_id: Option<String>,
    pub exe_adlari: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MagazaDurumuKodu { Bulundu, YukluDegil, Okunamadi }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MagazaDurumu {
    pub magaza: Magaza,
    pub durum: MagazaDurumuKodu,
    pub oyun_sayisi: u32,
    pub atlanan_dosya: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaramaSonucu {
    pub oyunlar: Vec<YukluOyun>,
    pub magazalar: Vec<MagazaDurumu>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum KatalogKaynagi { Internet, Saklanan, Gomulu }

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UyariKodu {
    InternetYok,
    IndirilenKatalogBozuk,
    SaklananKatalogBozuk,
    KatalogSurumuYeni,
    /// Çevrimiçi katalog adresi henüz ayarlanmadı (depo açılmadı); internete gidilmez.
    KatalogAdresiYok,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KatalogDurumu {
    pub katalog: Katalog,
    pub kaynak: KatalogKaynagi,
    pub indirme_tarihi: Option<String>,
    pub uyari: Option<UyariKodu>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SurumUyarisi { Uyumlu, Farkli, Bilinmiyor, Desteklenmiyor }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct YamaKarti {
    pub kurulum_durumu: KurulumDurumu,
    pub kurulu_surum: Option<String>,
    /// Bu bilgisayarda kurulduysa kurulum zamanı (ISO, UTC).
    pub kurulum_tarihi: Option<String>,
    /// Yama sağlam ama Steam sürümü kurulumdan sonra değişti (KURMA_PLANI 3.4).
    pub oyun_guncellendi: bool,
    pub yama: Yama,
    pub ekip: Ekip,
    pub surum_uyarisi: SurumUyarisi,
    pub beklenen_build: Option<u64>,
    pub mevcut_build: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EslesmeDurumu { YamaVar, YamaYok, ResmiTurkce, KatalogdaYok }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OyunEslesmesi {
    pub oyun: YukluOyun,
    pub katalog_oyun_id: Option<String>,
    pub durum: EslesmeDurumu,
    pub kartlar: Vec<YamaKarti>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OyunlarimSonucu {
    pub eslesmeler: Vec<OyunEslesmesi>,
    pub magazalar: Vec<MagazaDurumu>,
    pub katalog_kaynagi: KatalogKaynagi,
    pub katalog_tarihi: String,
    pub uyarilar: Vec<UyariKodu>,
    /// Kartı olmayan kurulu yamalar: kaldırma her zaman mümkün olsun (KURMA_PLANI 2.2).
    pub kartsiz_kurulumlar: Vec<KartsizKurulum>,
}

/// Bu bilgisayarda kurulu ama listede kartı kalmayan yama (ekip izni geri çekildi, yama katalogdan silindi,
/// oyuna resmî Türkçe geldi ya da oyun taramada bulunamadı).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KartsizKurulum {
    pub oyun_kimlik: String,
    pub oyun_adi: String,
    pub yama_id: String,
    /// Yama ya da ekibi katalogdan silindiyse bilinmez.
    pub ekip_adi: Option<String>,
    pub yama_surumu: Option<String>,
    pub tarih: String,
    /// `Kurulu`, `KuruluBozulmus` ya da `Yarim`.
    pub durum: KurulumDurumu,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProgramSurumu {
    pub mevcut: String,
    pub en_yeni: Option<String>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum KurulumDurumu { Kurulamaz, Kurulabilir, Kurulu, KuruluEski, KuruluBozulmus, Yarim }

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum KurulumAsamasi { Indiriliyor, Dogrulaniyor, Yedekleniyor, Kopyalaniyor, Bitti }

/// Tauri olayı `kurulum_ilerleme` yükü.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KurulumIlerleme {
    pub yama_id: String,
    pub asama: KurulumAsamasi,
    pub yuzde: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KaldirmaSonucu {
    /// Kurulumdan sonra değiştiği için olduğu gibi bırakılan dosyalar.
    pub dokunulmayan: Vec<String>,
}
