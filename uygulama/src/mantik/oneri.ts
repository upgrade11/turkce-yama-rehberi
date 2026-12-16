// Katalog düzeltme önerisi: GitHub Issues'a önceden doldurulmuş bağlantı üretir.
// Saf mantık; DOM ve Tauri yok, vitest ile test edilir. (bildirim.ts'nin yerine geçer.)
import type { KatalogOzet } from "../api/tipler";

export const DEPO = "https://github.com/upgrade11/turkce-yama-rehberi";

export type OneriTuru = "oyun-bilgisi" | "yama-bilgisi" | "yama-eksik" | "yeni-oyun";

export const TUR_ETIKET: Record<OneriTuru, string> = {
  "oyun-bilgisi": "Oyun bilgisi yanlış",
  "yama-bilgisi": "Yama bilgisi yanlış",
  "yama-eksik": "Yama eksik",
  "yeni-oyun": "Yeni oyun",
};

export const UCRET_ETIKET: Record<string, string> = {
  ucretsiz: "Ücretsiz",
  ucretli: "Ücretli",
  erken_erisim_ucretli: "Erken erişim (ücretli)",
};

export const YONTEM_ETIKET: Record<string, string> = {
  makine: "Makine çevirisi",
  elle: "Elle çeviri",
  karisik: "Karma",
  bilinmiyor: "Bilinmiyor",
};

/** Formdan toplanan öneri içeriği. degerler: alan anahtarı -> önerilen değer (boş olanlar atılır). */
export interface OneriIcerik {
  tur: OneriTuru;
  oyun_id?: string | null;
  yama_id?: string | null;
  degerler: Record<string, string>;
  aciklama: string;
}

/** Tür bazlı alan tanımları: etiket + (varsa) katalogdan gelen "mevcut" değer anahtarı. */
const ALANLAR: Record<OneriTuru, { anahtar: string; etiket: string }[]> = {
  "oyun-bilgisi": [
    { anahtar: "ad", etiket: "Ad" },
    { anahtar: "steam_appid", etiket: "Steam appid" },
    { anahtar: "resmi_turkce", etiket: "Resmî Türkçe" },
  ],
  "yama-bilgisi": [
    { anahtar: "ucret", etiket: "Ücret" },
    { anahtar: "yontem", etiket: "Yöntem" },
    { anahtar: "yama_surumu", etiket: "Yama sürümü" },
    { anahtar: "fiyat_notu", etiket: "Fiyat notu" },
    { anahtar: "link", etiket: "İndirme sayfası" },
  ],
  "yama-eksik": [
    { anahtar: "ekip_id", etiket: "Ekip" },
    { anahtar: "link", etiket: "İndirme sayfası" },
    { anahtar: "ucret", etiket: "Ücret" },
    { anahtar: "yontem", etiket: "Yöntem" },
  ],
  "yeni-oyun": [
    { anahtar: "ad", etiket: "Ad" },
    { anahtar: "steam_appid", etiket: "Steam appid" },
    { anahtar: "resmi_turkce", etiket: "Resmî Türkçe" },
  ],
};

/** Formun çizdiği alan listesi (etiket + anahtar). */
export function oneriAlanlari(tur: OneriTuru): { anahtar: string; etiket: string }[] {
  return ALANLAR[tur];
}

function oyunBul(ozet: KatalogOzet, id?: string | null) {
  return id ? ozet.oyunlar.find((o) => o.id === id) : undefined;
}
function yamaBul(ozet: KatalogOzet, id?: string | null) {
  return id ? ozet.yamalar.find((y) => y.id === id) : undefined;
}

/** Seçili yamanın mevcut değerleri (yalnızca yama-bilgisi türünde "mevcut → önerilen" için). */
function mevcutDegerler(v: OneriIcerik, ozet: KatalogOzet): Record<string, string> {
  const y = v.tur === "yama-bilgisi" ? yamaBul(ozet, v.yama_id) : undefined;
  if (!y) return {};
  const m: Record<string, string> = {};
  if (y.ucret) m.ucret = UCRET_ETIKET[y.ucret] ?? y.ucret;
  if (y.yontem) m.yontem = YONTEM_ETIKET[y.yontem] ?? y.yontem;
  if (y.yama_surumu) m.yama_surumu = y.yama_surumu;
  if (y.fiyat_notu) m.fiyat_notu = y.fiyat_notu;
  if (y.link) m.link = y.link;
  return m;
}

export function oneriBaslik(v: OneriIcerik, ozet: KatalogOzet): string {
  const oyun = oyunBul(ozet, v.oyun_id);
  let oyunAdi = oyun?.ad ?? (v.degerler.ad || "—");
  if (v.tur === "yama-bilgisi" || v.tur === "yama-eksik") {
    const y = yamaBul(ozet, v.yama_id);
    const ekip = y ? ozet.ekipler.find((e) => e.id === y.ekip_id)?.ad : undefined;
    if (ekip) oyunAdi += ` — ${ekip}`;
  }
  return `[Öneri · ${TUR_ETIKET[v.tur]}] ${oyunAdi}`;
}

export function oneriGovde(v: OneriIcerik, ozet: KatalogOzet): string {
  const satirlar: string[] = [];
  const oyun = oyunBul(ozet, v.oyun_id);
  if (oyun) {
    satirlar.push(`**Oyun:** ${oyun.ad} (katalog kimliği: \`${oyun.id}\`)`, "");
  } else if (v.tur === "yeni-oyun" && v.degerler.ad) {
    satirlar.push(`**Oyun:** ${v.degerler.ad}`, "");
  }
  const y = v.tur === "yama-bilgisi" ? yamaBul(ozet, v.yama_id) : undefined;
  if (y) {
    const ekip = ozet.ekipler.find((e) => e.id === y.ekip_id)?.ad ?? y.ekip_id;
    satirlar.push(`**Yama:** ${ekip} — [${y.id}](${y.link})`, "");
  }

  const mevcut = mevcutDegerler(v, ozet);
  const degisiklik: string[] = [];
  for (const alan of ALANLAR[v.tur]) {
    let deger = (v.degerler[alan.anahtar] ?? "").trim();
    if (!deger) continue;
    // Kod değerleri okunaklı Türkçe etikete çevir (ücret/yöntem).
    if (alan.anahtar === "ucret") deger = UCRET_ETIKET[deger] ?? deger;
    if (alan.anahtar === "yontem") deger = YONTEM_ETIKET[deger] ?? deger;
    if (alan.anahtar === "ekip_id") deger = ozet.ekipler.find((e) => e.id === deger)?.ad ?? deger;
    const simdi = mevcut[alan.anahtar];
    degisiklik.push(
      simdi ? `- **${alan.etiket}:** Mevcut: \`${simdi}\` → Önerilen: \`${deger}\`` : `- **${alan.etiket}:** \`${deger}\``,
    );
  }
  if (degisiklik.length > 0) {
    satirlar.push("**Ne değişiyor?**", ...degisiklik, "");
  }

  satirlar.push(
    "**Açıklama:**",
    v.aciklama.trim() || "<!-- Buraya detayları yazın -->",
  );
  return satirlar.join("\n");
}

/** GitHub Issues "yeni" sayfası bağlantısı; hesap/giriş gerekmez. */
export function oneriBaglantisi(v: OneriIcerik, ozet: KatalogOzet): string {
  const baslik = oneriBaslik(v, ozet);
  const govde = oneriGovde(v, ozet);
  return `${DEPO}/issues/new?title=${encodeURIComponent(baslik)}&body=${encodeURIComponent(govde)}`;
}