// v5 "Spotlight": arama-merkezli keşfet sayfası + v3 imzaları (EN→TR flipi, KURULDU mührü).
import { useMemo, useState } from "react";
import type { KatalogOzet, KartsizKurulum, OyunEslesmesi, Ucret, YamaKarti, Yontem } from "../api/tipler";
import { GorselKutu, Ikon, UcretRozeti } from "./ortak";
import OneCikarlar from "./OneCikarlar";
import { kurulabilirMi, trKurulu } from "../mantik/kurulum";
import { ornekCumleler, type OrnekCumle } from "../mantik/ornekCumleler";
import type { KurulumDenetimi } from "./Kurulum";

interface Props {
  eslesmeler: OyunEslesmesi[];
  kartsiz: KartsizKurulum[];
  ozet: KatalogOzet | null;
  hazir: boolean;
  ac: (kimlik: string) => void;
  d: KurulumDenetimi;
  linkAc: (url: string) => void;
  paletAc?: () => void;
}

/** Arama satırının ortak modeli: kurulu oyunlar ve katalog kayıtları aynı biçimde durur. */
interface Satir {
  anahtar: string;
  ad: string;
  kimlik: string | null; // kurulu oyunsa kimliği, katalogda ise null
  appid: number | null;
  gorselId: string;
  meta: string;
  ucret: Ucret | null;
  yontem: Yontem | null;
  rozetYazi: string | null; // "Resmi Türkçe" gibi özel rozet
  dublaj?: boolean; // Türkçe seslendirme var mı (yama bazında)
  cumle: OrnekCumle | null;
  muhur: boolean;
  eylem: "kur" | "ac" | "link";
  yamaId?: string;
  ekipAd?: string | null;
  kart?: YamaKarti;
  klasor?: string;
  link?: string;
}

const kucult = (s: string) => s.toLocaleLowerCase("tr");

function satirlariKur(eslesmeler: OyunEslesmesi[], kartsiz: KartsizKurulum[]): Satir[] {
  const sonuclar: Satir[] = [];
  for (const e of eslesmeler) {
    if (e.durum !== "yama_var" && e.durum !== "resmi_turkce") continue;
    const kart = e.kartlar[0];
    const tr = trKurulu(e, kartsiz);
    const kurulabilir = e.kartlar.find(k => kurulabilirMi(k));
    let eylem: Satir["eylem"] = "ac";
    if (!tr && kurulabilir) eylem = "kur";
    else if (kart) eylem = tr ? "ac" : "link";
    sonuclar.push({
      anahtar: e.oyun.kimlik,
      ad: e.oyun.ad,
      kimlik: e.oyun.kimlik,
      appid: e.oyun.steam_appid ?? null,
      gorselId: e.oyun.kimlik,
      meta: kart ? `${e.kartlar.length} yama · ${kart.ekip.ad}` : "Resmi Türkçe destekli",
      ucret: kart?.yama.ucret ?? null,
      yontem: kart?.yama.yontem ?? null,
      rozetYazi: e.durum === "resmi_turkce" ? "Resmi Türkçe" : null,
      dublaj: e.kartlar.some((k) => k.yama.dublaj_var === true),
      cumle: (e.katalog_oyun_id && ornekCumleler[e.katalog_oyun_id]) || null,
      muhur: tr,
      eylem,
      yamaId: kurulabilir?.yama.id ?? kart?.yama.id,
      ekipAd: kart?.ekip.ad ?? null,
      kart: kurulabilir ?? kart,
      klasor: e.oyun.klasor,
      link: kart?.yama.link,
    });
  }
  return sonuclar;
}

function satirlariKatalog(ozet: KatalogOzet | null, kuruluAdlar: Set<string>, kuruluKimlikler: Set<string>): Satir[] {
  if (!ozet) return [];
  const ekipAd = new Map(ozet.ekipler.map((e) => [e.id, e.ad]));
  const oyunYamalar = new Map<string, typeof ozet.yamalar>();
  for (const y of ozet.yamalar) {
    const liste = oyunYamalar.get(y.oyun_id) ?? [];
    liste.push(y);
    oyunYamalar.set(y.oyun_id, liste);
  }
  const sonuclar: Satir[] = [];
  for (const o of ozet.oyunlar) {
    if (kuruluKimlikler.has(o.id) || kuruluAdlar.has(kucult(o.ad))) continue; // zaten kurulu oyunlarda göster
    const yamalar = oyunYamalar.get(o.id);
    if (!yamalar?.length) continue;
    const ilk = yamalar[0];
    sonuclar.push({
      anahtar: `kat:${o.id}`,
      ad: o.ad,
      kimlik: null,
      appid: null,
      gorselId: o.id,
      meta: `${yamalar.length} yama · ${ekipAd.get(ilk.ekip_id) ?? "Bilinmeyen ekip"}`,
      ucret: ilk.ucret,
      yontem: ilk.yontem,
      rozetYazi: null,
      dublaj: yamalar.some((y) => y.dublaj_var === true),
      cumle: ornekCumleler[o.id] || null,
      muhur: false,
      eylem: "link",
      link: ilk.link,
    });
  }
  return sonuclar;
}

type Cip = "hepsi" | "kurulu" | "ucretsiz" | "elle";
const CIPLER: [Cip, string][] = [
  ["hepsi", "Hepsi"],
  ["kurulu", "Kurulu oyunlarım"],
  ["ucretsiz", "Ücretsiz"],
  ["elle", "Elle çeviri"],
];

export default function Spotlight({ eslesmeler, kartsiz, ozet, hazir, ac, d, linkAc, paletAc }: Props) {
  const [sorgu, setSorgu] = useState("");
  const [cip, setCip] = useState<Cip>("hepsi");

  const satirlar = useMemo(() => {
    const kurulu = satirlariKur(eslesmeler, kartsiz);
    const kimlikler = new Set(eslesmeler.flatMap((e) => (e.katalog_oyun_id ? [e.katalog_oyun_id] : [])));
    const adlar = new Set(eslesmeler.map((e) => kucult(e.oyun.ad)));
    return [...kurulu, ...satirlariKatalog(ozet, adlar, kimlikler)];
  }, [eslesmeler, kartsiz, ozet]);

  const gorunen = useMemo(() => {
    let l = satirlar;
    if (cip === "kurulu") l = l.filter((s) => s.kimlik !== null);
    else if (cip === "ucretsiz") l = l.filter((s) => s.ucret === "ucretsiz");
    else if (cip === "elle") l = l.filter((s) => s.yontem === "elle");
    const q = kucult(sorgu.trim());
    if (q) l = l.filter((s) => kucult(s.ad).includes(q));
    return l;
  }, [satirlar, sorgu, cip]);

  const gosterilecek = gorunen.slice(0, 10);
  const stats = ozet
    ? `${ozet.yamalar.length} yama · ${ozet.oyunlar.length} oyun — tek arama kutusu yeter.`
    : "Katalog hazırlanıyor…";

  function calistir(s: Satir) {
    if (s.eylem === "kur" && s.kimlik && s.yamaId && s.kart) {
      d.iste({ eylem: "kur", oyun_kimlik: s.kimlik, oyun_adi: s.ad, yama_id: s.yamaId, ekip_adi: s.ekipAd ?? null, kart: s.kart, klasor: s.klasor });
    } else if (s.eylem === "ac" && s.kimlik) {
      ac(s.kimlik);
    } else if (s.link) {
      void linkAc(s.link);
    }
  }

  return (
    <div className="spot-wrap view">
      <h1 className="spot-baslik">Oyununu ara, <span>Türkçesini kur.</span></h1>
      <p className="spot-alt">{stats}</p>

      <div className="spot-arama">
        <Ikon ad="search" />
        <input
          autoFocus
          value={sorgu}
          onChange={(e) => setSorgu(e.target.value)}
          onKeyDown={(e) => { if (e.key === "Enter" && sorgu.trim() && gosterilecek[0]) calistir(gosterilecek[0]); }}
          placeholder="Oyun adı yaz, örneğin Skyrim…"
          aria-label="Katalogda oyun ara"
        />
        {paletAc && (
          <button className="spot-kmbt" onClick={paletAc} title="Komut paleti">Ctrl K</button>
        )}
      </div>

      {!sorgu.trim() && cip === "hepsi" ? (
        <OneCikarlar eslesmeler={eslesmeler} kartsiz={kartsiz} ozet={ozet} ac={ac} d={d} linkAc={linkAc} />
      ) : (
        <>
      <div className="chips spot-cipler" role="group" aria-label="Hızlı filtreler">
        {CIPLER.map(([k, yazi]) => (
          <button key={k} className="chip" aria-pressed={cip === k} onClick={() => setCip(k)}>{yazi}</button>
        ))}
      </div>

      {!hazir ? (
        <div className="spot-bos">Yükleniyor…</div>
      ) : gosterilecek.length === 0 ? (
        <div className="spot-bos">
          {sorgu.trim() ? `“${sorgu.trim()}” için oyun bulunamadı.` : "Gösterilecek kayıt yok."}
        </div>
      ) : (
        <div className="spot-liste">
          {gosterilecek.map((s) => (
            <div
              key={s.anahtar}
              className={`spot-satir${s.kimlik ? " tiklanabilir" : ""}`}
              onClick={() => s.kimlik && calistir(s)}
            >
              <span className="spot-kapak">
                <GorselKutu id={s.gorselId} ad={s.ad} appid={s.appid} dosya="library_600x900.jpg" />
              </span>
              <span className="spot-ad">
                {s.ad}
                <small>{s.meta}</small>
              </span>
              {s.cumle && (
                <span className="spot-flip" title={`${s.cumle.en} → ${s.cumle.tr}`}>
                  <span className="ic"><i>{s.cumle.en}</i><i>{s.cumle.tr}</i></span>
                </span>
              )}
              {s.dublaj && <span className="badge b-dublaj" title="Türkçe seslendirme var">🎙 Dublaj</span>}
              {s.rozetYazi ? (
                <span className="badge b-free">{s.rozetYazi}</span>
              ) : s.ucret ? (
                <UcretRozeti ucret={s.ucret} />
              ) : null}
              {s.muhur ? (
                <span className="spot-muhur" aria-label="Kurulu">Kuruldu</span>
              ) : s.eylem === "kur" ? (
                <button className="btn btn-ac spot-kur" onClick={(e) => { e.stopPropagation(); calistir(s); }}>Kur</button>
              ) : s.link ? (
                <button className="btn btn-ghost spot-kur" onClick={(e) => { const l = s.link; e.stopPropagation(); if (l) void linkAc(l); }}>
                  Yamalar<Ikon ad="ext" />
                </button>
              ) : null}
            </div>
          ))}
        </div>
      )}
      {gorunen.length > gosterilecek.length && (
        <p className="spot-daha">Ve {gorunen.length - gosterilecek.length} kayıt daha — aramaya devam et.</p>
      )}
        </>
      )}
    </div>
  );
}