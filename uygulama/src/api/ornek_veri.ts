// Rust olmadan arayüzü besleyen sahte veri; testlerde de kullanılır.
import type {
  Ekip, KaldirmaSonucu, Kurulum, KurulumAsamasi, KurulumIlerleme, OyunEslesmesi, OyunlarimSonucu, Yama, YamaKarti, YukluOyun,
} from "./tipler";

export function ornekOyun(ad: string, kimlik: string, build: number | null = 100): YukluOyun {
  return {
    kimlik, magaza: "steam", ad, klasor: "C:\\Oyunlar\\" + ad,
    steam_appid: 1, build_id: build, epic_id: null, gog_id: null, exe_adlari: [],
  };
}

export function ornekEkip(id: string, ad: string): Ekip {
  return {
    id, ad, site: "https://example.com/" + id, discord: null, iletisim: null,
    izin_durumu: "izin_verdi", not: null,
  };
}

export function ornekKart(
  ekip: Ekip, p: Partial<Yama> = {}, uyari: YamaKarti["surum_uyarisi"] = "uyumlu",
  durum: YamaKarti["kurulum_durumu"] = "kurulamaz", kuruluSurum: string | null = null,
): YamaKarti {
  return {
    kurulum_durumu: durum, kurulu_surum: kuruluSurum, kurulum_tarihi: null, oyun_guncellendi: false,
    yama: {
      id: "y-" + ekip.id, oyun_id: "o", ekip_id: ekip.id, ucret: "ucretsiz", fiyat_notu: null,
      yontem: "elle", oyun_surumu: "1.0", steam_build_id: 100, yama_surumu: null,
      link: "https://example.com/yama", guncelleme_tarihi: "2026-10-01" as string | null,
      son_kontrol_tarihi: "2026-11-10", uyarilar: null, ...p,
    },
    ekip, surum_uyarisi: uyari, beklenen_build: 100, mevcut_build: uyari === "farkli" ? 90 : 100,
  };
}

const a = ornekEkip("a", "Ekip A");
const b = ornekEkip("b", "Ekip B");

const zipKurulum: Kurulum = {
  tur: "zip", izin_tarihi: "2026-11-20",
  dosya: { url: "https://dosya.turkceyama.invalid/a/ornek.zip", sha256: "0".repeat(64), boyut: 48_211_234 },
  hedef: { kok: "oyun_klasoru", alt_klasor: "Data/Localization", kontrol_dosyasi: "oyun.exe", zip_ic_kok: null },
  izinli_uzantilar: null, notlar: ["Kurduktan sonra oyunda dili İngilizce seçin."],
};

/** Kurulum durumlarının her biri için bir oyun. */
function durumOyunu(ad: string, no: number, durum: YamaKarti["kurulum_durumu"], p: Partial<Yama> = {}): OyunEslesmesi {
  const kayitli = durum.startsWith("kurulu") || durum === "yarim";
  const kart = ornekKart(a, { id: "y-d" + no, kurulum: zipKurulum, yama_surumu: "1.4", ...p }, "uyumlu", durum, kayitli ? "1.4" : null);
  if (kayitli) kart.kurulum_tarihi = "2026-11-25T10:00:00Z";
  kart.oyun_guncellendi = durum === "kurulu";
  return { oyun: ornekOyun(ad, "steam:" + no), katalog_oyun_id: "o" + no, durum: "yama_var", kartlar: [kart] };
}

export const ornekEslesmeler: OyunEslesmesi[] = [
  { oyun: ornekOyun("Sıfır Yamalı Oyun", "steam:3"), katalog_oyun_id: null, durum: "katalogda_yok", kartlar: [] },
  { oyun: ornekOyun("Bir Yamalı Oyun", "steam:2"), katalog_oyun_id: "o2", durum: "yama_var", kartlar: [ornekKart(a)] },
  {
    oyun: ornekOyun("Çok Yamalı Oyun", "steam:1"), katalog_oyun_id: "o1", durum: "yama_var",
    kartlar: [
      ornekKart(a, { yontem: "makine" }),
      ornekKart(b, { ucret: "ucretli", fiyat_notu: "249,9 TL", yontem: "karisik" }, "farkli"),
    ],
  },
];

/** Kurma durumları: yalnızca ekranda deneme için (`ornekSonuc`). */
const kurmaOrnekleri: OyunEslesmesi[] = [
  durumOyunu("Kurulabilir Oyun", 10, "kurulabilir"),
  durumOyunu("Kurulu Oyun", 11, "kurulu"),
  durumOyunu("Güncellemesi Olan Oyun", 12, "kurulu_eski", { yama_surumu: "1.5" }),
  durumOyunu("Yaması Bozulan Oyun", 13, "kurulu_bozulmus"),
  durumOyunu("Yarım Kalan Oyun", 14, "yarim"),
  durumOyunu("Kurulum Programlı Oyun", 15, "kurulamaz", { kurulum: { ...zipKurulum, tur: "exe", dosya: null, hedef: null } }),
  { oyun: ornekOyun("Resmi Türkçe Gelen Oyun", "steam:16"), katalog_oyun_id: "o16", durum: "resmi_turkce", kartlar: [] },
];

export const ornekSonuc: OyunlarimSonucu = {
  eslesmeler: [...ornekEslesmeler, ...kurmaOrnekleri],
  magazalar: [
    { magaza: "steam", durum: "bulundu", oyun_sayisi: 10, atlanan_dosya: 0 },
    { magaza: "epic", durum: "yuklu_degil", oyun_sayisi: 0, atlanan_dosya: 0 },
    { magaza: "gog", durum: "yuklu_degil", oyun_sayisi: 0, atlanan_dosya: 0 },
  ],
  katalog_kaynagi: "gomulu",
  katalog_tarihi: "2026-11-16",
  uyarilar: [],
  kartsiz_kurulumlar: [{
    oyun_kimlik: "steam:16", oyun_adi: "Resmi Türkçe Gelen Oyun", yama_id: "y-eski", ekip_adi: "Ekip B",
    yama_surumu: "0.9", tarih: "2026-10-02T10:00:00Z", durum: "kurulu",
  }],
};

// ---- Sahte kurma (yalnızca SAHTE_VERI): ilerlemeyi benzetir, `ornekSonuc`u değiştirir. ----
let iptalIstendi = false;
const bekle = (ms: number) => new Promise((r) => setTimeout(r, ms));
function ornekKartBul(yama_id: string, oyun_kimlik: string) {
  return kurmaOrnekleri.find((e) => e.oyun.kimlik === oyun_kimlik)?.kartlar.find((k) => k.yama.id === yama_id);
}
export async function ornekKur(yama_id: string, oyun_kimlik: string, bildir: (i: KurulumIlerleme) => void): Promise<void> {
  iptalIstendi = false;
  const asamalar: KurulumAsamasi[] = ["indiriliyor", "dogrulaniyor", "yedekleniyor", "kopyalaniyor"];
  for (const asama of asamalar) {
    for (let yuzde = 0; yuzde <= 100; yuzde += 10) {
      bildir({ yama_id, asama, yuzde });
      await bekle(asama === "indiriliyor" ? 500 : 60);
      if (iptalIstendi && asama === "indiriliyor") throw { kod: "iptal", mesaj: "İndirme iptal edildi." };
    }
  }
  const k = ornekKartBul(yama_id, oyun_kimlik);
  if (k) Object.assign(k, { kurulum_durumu: "kurulu", kurulu_surum: k.yama.yama_surumu, kurulum_tarihi: new Date().toISOString() });
}
export async function ornekKaldir(yama_id: string, oyun_kimlik: string): Promise<KaldirmaSonucu> {
  await bekle(800);
  const k = ornekKartBul(yama_id, oyun_kimlik);
  if (k) Object.assign(k, { kurulum_durumu: "kurulabilir", kurulu_surum: null, kurulum_tarihi: null, oyun_guncellendi: false });
  const i = ornekSonuc.kartsiz_kurulumlar.findIndex((x) => x.yama_id === yama_id && x.oyun_kimlik === oyun_kimlik);
  if (i >= 0) ornekSonuc.kartsiz_kurulumlar.splice(i, 1);
  return { dokunulmayan: [] };
}
export async function ornekIptal(): Promise<void> {
  iptalIstendi = true;
}
