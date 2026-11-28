// Rust olmadan arayüzü besleyen sahte veri; testlerde de kullanılır.
import type { Ekip, OyunEslesmesi, OyunlarimSonucu, Yama, YamaKarti, YukluOyun } from "./tipler";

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

export const ornekSonuc: OyunlarimSonucu = {
  eslesmeler: ornekEslesmeler,
  magazalar: [
    { magaza: "steam", durum: "bulundu", oyun_sayisi: 3, atlanan_dosya: 0 },
    { magaza: "epic", durum: "yuklu_degil", oyun_sayisi: 0, atlanan_dosya: 0 },
    { magaza: "gog", durum: "yuklu_degil", oyun_sayisi: 0, atlanan_dosya: 0 },
  ],
  katalog_kaynagi: "gomulu",
  katalog_tarihi: "2026-11-16",
  uyarilar: [],
  kartsiz_kurulumlar: [],
};
