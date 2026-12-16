// Rust tiplerinin (src-tauri/src/tipler.rs) birebir karşılığı. Kaynak: MIMARI.md bölüm 3.
// Önce MIMARI.md, sonra tipler.rs + tipler.ts birlikte değişir.

// ---- Katalog (katalog/katalog.schema.json'a göre) ----
export type Ucret = "ucretsiz" | "ucretli" | "erken_erisim_ucretli";
export type Yontem = "makine" | "elle" | "karisik" | "bilinmiyor";

export interface Katalog {
  sema_surumu: number;
  katalog_tarihi: string; // YYYY-AA-GG
  ornek: boolean | null;
  oyunlar: Oyun[];
  ekipler: Ekip[];
  yamalar: Yama[];
}
export interface Oyun {
  id: string;
  ad: string;
  steam_appid: number | null;
  epic_id: string | null; // Epic manifestindeki AppName
  gog_id: string | null;
  exe_adlari: string[] | null;
  resmi_turkce: boolean;
}
export interface Ekip {
  id: string;
  ad: string;
  site: string | null;
  discord: string | null;
  iletisim: string | null;
  not: string | null; // iç not, gösterilmez
}
export interface Yama {
  id: string;
  oyun_id: string;
  ekip_id: string;
  ucret: Ucret;
  fiyat_notu: string | null;
  yontem: Yontem;
  oyun_surumu: string | null;
  steam_build_id: number | null;
  yama_surumu: string | null;
  link: string;
  guncelleme_tarihi: string | null; // sitede yazmıyorsa yok
  son_kontrol_tarihi: string;
  uyarilar: string[] | null;
  dublaj_var?: boolean | null; // Türkçe seslendirme var mı; sitede yazmıyorsa alan yok
  kurulum?: Kurulum | null; // şema 2; yoksa yalnızca link
}
export type KurulumTuru = "zip" | "exe" | "mod_yukleyici";
export interface KurulumDosyasi { url: string; sha256: string; boyut: number }
export interface KurulumHedefi {
  kok: string;
  alt_klasor: string | null;
  kontrol_dosyasi: string;
  zip_ic_kok: string | null;
}
export interface Kurulum {
  tur: KurulumTuru;
  izin_tarihi: string;
  dosya: KurulumDosyasi | null;
  hedef: KurulumHedefi | null;
  izinli_uzantilar: string[] | null;
  notlar: string[] | null;
}

// Öneri formu ve vitrin için katalog özeti (Rust: KatalogOzet).
export interface KisaOyun { id: string; ad: string; steam_appid: number | null; resmi_turkce: boolean }
export interface KisaYama {
  id: string;
  oyun_id: string;
  ekip_id: string;
  ucret: Ucret;
  yontem: Yontem;
  link: string;
  fiyat_notu: string | null;
  yama_surumu: string | null;
  dublaj_var?: boolean | null;
}
export interface KisaEkip { id: string; ad: string }
/// Türkçesi beklenen oyun (katalogdaki `beklenenler` dizisi).
export interface Beklenen {
  id: string;
  ad: string;
  steam_appid?: number | null;
  duyuru_tarihi?: string | null;
  kaynak_link?: string | null;
  not?: string | null;
}
export interface KatalogOzet {
  oyunlar: KisaOyun[];
  yamalar: KisaYama[];
  ekipler: KisaEkip[];
  /// Rust boşsa hiç göndermez; test sahte özetleri için opsiyonel.
  beklenenler?: Beklenen[];
}

// ---- Uygulama tipleri ----
export type Magaza = "steam" | "epic" | "gog" | "elle";
export interface YukluOyun {
  kimlik: string; // "steam:570", "epic:<AppName>", "gog:<id>", "elle:<sıra no>"
  magaza: Magaza;
  ad: string;
  klasor: string;
  steam_appid: number | null;
  build_id: number | null;
  epic_id: string | null;
  gog_id: string | null;
  exe_adlari: string[];
}
export type MagazaDurumuKodu = "bulundu" | "yuklu_degil" | "okunamadi";
export interface MagazaDurumu {
  magaza: Magaza;
  durum: MagazaDurumuKodu;
  oyun_sayisi: number;
  atlanan_dosya: number;
}
export interface TaramaSonucu {
  oyunlar: YukluOyun[];
  magazalar: MagazaDurumu[];
}

export type KatalogKaynagi = "internet" | "saklanan" | "gomulu";
export type UyariKodu =
  | "internet_yok"
  | "indirilen_katalog_bozuk"
  | "saklanan_katalog_bozuk"
  | "katalog_surumu_yeni"
  | "katalog_adresi_yok";
export interface KatalogDurumu {
  katalog: Katalog;
  kaynak: KatalogKaynagi;
  indirme_tarihi: string | null;
  uyari: UyariKodu | null;
}

export type SurumUyarisi = "uyumlu" | "farkli" | "bilinmiyor" | "desteklenmiyor";
export type KurulumDurumu = "kurulamaz" | "kurulabilir" | "kurulu" | "kurulu_eski" | "kurulu_bozulmus" | "yarim";
export type KurulumAsamasi = "indiriliyor" | "dogrulaniyor" | "yedekleniyor" | "kopyalaniyor" | "bitti";
export interface KurulumIlerleme { yama_id: string; asama: KurulumAsamasi; yuzde: number }
export interface YamaKarti {
  kurulum_durumu: KurulumDurumu;
  kurulu_surum: string | null;
  kurulum_tarihi: string | null; // ISO, UTC
  oyun_guncellendi: boolean;
  yama: Yama;
  ekip: Ekip;
  surum_uyarisi: SurumUyarisi;
  beklenen_build: number | null;
  mevcut_build: number | null;
}
export type EslesmeDurumu = "yama_var" | "yama_yok" | "resmi_turkce" | "katalogda_yok";
export interface OyunEslesmesi {
  oyun: YukluOyun;
  katalog_oyun_id: string | null;
  durum: EslesmeDurumu;
  kartlar: YamaKarti[];
}
export interface OyunlarimSonucu {
  eslesmeler: OyunEslesmesi[];
  magazalar: MagazaDurumu[];
  katalog_kaynagi: KatalogKaynagi;
  katalog_tarihi: string;
  uyarilar: UyariKodu[];
  kartsiz_kurulumlar: KartsizKurulum[];
}
/** Kurulu ama listede kartı olmayan yama; kaldırma her zaman mümkün. */
export interface KartsizKurulum {
  oyun_kimlik: string;
  oyun_adi: string;
  yama_id: string;
  ekip_adi: string | null;
  yama_surumu: string | null;
  tarih: string;
  durum: KurulumDurumu;
}
export interface KaldirmaSonucu { dokunulmayan: string[] }
export interface ProgramSurumu {
  mevcut: string;
  en_yeni: string | null;
}
export interface UygulamaHatasi {
  kod: string;
  mesaj: string; // Türkçe, kullanıcıya gösterilebilir
}
