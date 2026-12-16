// Poster vitrin: hero ("Haftanın seçimi") + kurulu oyun satırları + keşfet ızgarası.
// Spotlight'ın boş durumda gösterdiği zengin ana ekran; saf kararları mantik/vitrin.ts'de.
import { useMemo, useState } from "react";
import type { KatalogOzet, KartsizKurulum, OyunEslesmesi, YamaKarti } from "../api/tipler";
import { GorselKutu } from "./ortak";
import { kurulabilirMi, trKurulu } from "../mantik/kurulum";
import { kesfetKayitlari, oneCikarSec, type KesfetCip } from "../mantik/vitrin";
import type { KurulumDenetimi } from "./Kurulum";

interface Props {
  eslesmeler: OyunEslesmesi[];
  kartsiz: KartsizKurulum[];
  ozet: KatalogOzet | null;
  ac: (kimlik: string) => void;
  d: KurulumDenetimi;
  linkAc: (url: string) => void;
}

type Rozet = { yazi: string; sinif: "ucretsiz" | "resmi" } | null;

/** Dikey poster kartı: kapak + rozet + alt bilgi bandı. Tıklama eylemi dışarıdan verilir. */
function Poster({
  gorselId, ad, appid, rozet, dublaj, meta, muhur, bosYazi, pill, onTikla,
}: {
  gorselId: string;
  ad: string;
  appid: number | null;
  rozet?: Rozet;
  dublaj?: boolean; // Türkçe seslendirme var mı
  meta: string;
  muhur?: boolean;
  bosYazi?: { baslik: string; alt: string };
  pill?: { yazi: string; yesil?: boolean; tikla: () => void };
  onTikla?: () => void;
}) {
  return (
    <div
      className={`one-poster${onTikla ? " tiklanabilir" : ""}`}
      onClick={onTikla}
      role={onTikla ? "button" : undefined}
      tabIndex={onTikla ? 0 : undefined}
      onKeyDown={onTikla ? (e) => { if (e.key === "Enter" || e.key === " ") { e.preventDefault(); onTikla(); } } : undefined}
    >
      <GorselKutu id={gorselId} ad={ad} appid={appid} dosya="library_600x900.jpg" />
      {(rozet || dublaj) && (
        <span className="one-rozetler">
          {rozet && <span className={`one-rozet ${rozet.sinif}`}>{rozet.yazi}</span>}
          {dublaj && <span className="one-rozet dublaj" title="Türkçe seslendirme var">🎙 Dublaj</span>}
        </span>
      )}
      {muhur && <span className="one-muhur" aria-label="Kurulu">Kuruldu</span>}
      <div className="one-alt">
        <div className="one-ad">{ad}</div>
        <div className="one-ekip">{meta}</div>
      </div>
      {bosYazi && (
        <div className="one-bos">
          <b>{bosYazi.baslik}</b>
          {bosYazi.alt}
        </div>
      )}
      {pill && (
        <button
          className={`one-pill${pill.yesil ? " yesil" : ""}`}
          onClick={(e) => { e.stopPropagation(); pill.tikla(); }}
        >
          {pill.yazi}
        </button>
      )}
    </div>
  );
}

function Bolum({ baslik, alt, cipler, cocuklar }: {
  baslik: string;
  alt?: string;
  cipler?: React.ReactNode;
  cocuklar: React.ReactNode;
}) {
  return (
    <section className="one-bolum">
      <div className="one-baslik">
        <h2>{baslik}</h2>
        {alt && <small>{alt}</small>}
        {cipler}
      </div>
      <div className="one-izgara">{cocuklar}</div>
    </section>
  );
}

const KESFET_CIPLER: [KesfetCip, string][] = [
  ["hepsi", "Hepsi"],
  ["resmi", "Resmi Türkçe"],
  ["ucretsiz", "Ücretsiz"],
  ["elle", "Elle çeviri"],
];

export default function OneCikarlar({ eslesmeler, kartsiz, ozet, ac, d, linkAc }: Props) {
  const [cip, setCip] = useState<KesfetCip>("hepsi");

  const hero = useMemo(() => oneCikarSec(ozet), [ozet]);
  const heroEslesme = hero ? eslesmeler.find((e) => e.katalog_oyun_id === hero.oyun_id) : undefined;

  // Satır A: kurulu ve Türkçesi hazır olanlar (yama var / resmi destek).
  const satirA = useMemo(
    () => eslesmeler.filter((e) => e.durum === "yama_var" || e.durum === "resmi_turkce").slice(0, 6),
    [eslesmeler],
  );
  // Satır B: satır A'da olmayan kurulu oyunlar (mühür veya "yamalı değil").
  const aKimlikler = useMemo(() => new Set(satirA.map((e) => e.oyun.kimlik)), [satirA]);
  const satirB = useMemo(
    () => eslesmeler.filter((e) => !aKimlikler.has(e.oyun.kimlik)).slice(0, 6),
    [eslesmeler, aKimlikler],
  );

  const kuruluKatalogIdler = useMemo(
    () => new Set(eslesmeler.flatMap((e) => (e.katalog_oyun_id ? [e.katalog_oyun_id] : []))),
    [eslesmeler],
  );
  const kesfet = useMemo(() => kesfetKayitlari(ozet, kuruluKatalogIdler, cip), [ozet, kuruluKatalogIdler, cip]);

  // Türkçesi beklenenler: katalogda yoksa bölüm hiç görünmez.
  const beklenenler = ozet?.beklenenler ?? [];

  function kur(e: OyunEslesmesi, kart: YamaKarti) {
    d.iste({
      eylem: "kur",
      oyun_kimlik: e.oyun.kimlik,
      oyun_adi: e.oyun.ad,
      yama_id: kart.yama.id,
      ekip_adi: kart.ekip.ad,
      kart,
      klasor: e.oyun.klasor,
    });
  }

  return (
    <div className="one-wrap">
      {hero && (
        <section className="one-hero">
          <GorselKutu id={hero.oyun_id} ad={hero.ad} appid={hero.appid} dosya="header.jpg" />
          <div className="one-grad" aria-hidden="true" />
          <div className="one-icerik">
            <span className="one-etiket">Haftanın seçimi</span>
            <h1>{hero.ad}</h1>
            <div className="one-meta num">
              {hero.yama_sayisi} yama
              {hero.resmi_turkce ? " · Resmi Türkçe destekli" : ""}
            </div>
            <div className="one-btnsatir">
              {heroEslesme ? (
                <button className="btn btn-ac" onClick={() => ac(heroEslesme.oyun.kimlik)}>Detaya git</button>
              ) : hero.ilk_link ? (
                <button className="btn btn-ac" onClick={() => void linkAc(hero.ilk_link!)}>Yamaları gör</button>
              ) : null}
            </div>
          </div>
        </section>
      )}

      {satirA.length > 0 && (
        <Bolum
          baslik="Sende kurulu, Türkçesi hazır 👀"
          alt="PC'ni taradık — bunlar tek tıkla Türkçe olabilir"
          cocuklar={satirA.map((e) => {
            const kart = e.kartlar[0];
            const kurulabilir = e.kartlar.find((k) => kurulabilirMi(k));
            const tr = trKurulu(e, kartsiz);
            const rozet: Rozet =
              e.durum === "resmi_turkce" ? { yazi: "Resmi Türkçe", sinif: "resmi" }
              : kart?.yama.ucret === "ucretsiz" ? { yazi: "Ücretsiz", sinif: "ucretsiz" }
              : null;
            return (
              <Poster
                key={e.oyun.kimlik}
                gorselId={e.oyun.kimlik}
                ad={e.oyun.ad}
                appid={e.oyun.steam_appid ?? null}
                rozet={rozet}
                dublaj={e.kartlar.some((kk) => kk.yama.dublaj_var === true)}
                meta={kart ? `${e.kartlar.length} yama · ${kart.ekip.ad}` : "Resmi Türkçe destekli"}
                pill={tr
                  ? { yazi: "Aç", yesil: true, tikla: () => ac(e.oyun.kimlik) }
                  : kurulabilir
                    ? { yazi: "Kur", tikla: () => kur(e, kurulabilir) }
                    : undefined}
                onTikla={() => ac(e.oyun.kimlik)}
              />
            );
          })}
        />
      )}

      {satirB.length > 0 && (
        <Bolum baslik="Kurulu oyunların ✓" alt="mühürlü olanlar Türkçe oynanıyor" cocuklar={satirB.map((e) => {
          const tr = trKurulu(e, kartsiz);
          const kurulabilir = e.kartlar.find((k) => kurulabilirMi(k));
          return (
            <Poster
              key={e.oyun.kimlik}
              gorselId={e.oyun.kimlik}
              ad={e.oyun.ad}
              appid={e.oyun.steam_appid ?? null}
              meta={kurulabilir ? `${e.kartlar.length} yama · ${kurulabilir.ekip.ad}` : "katalogda izleniyor"}
              muhur={tr}
              bosYazi={!tr && !kurulabilir ? { baslik: "Yamalı değil", alt: "Detayda incele" } : undefined}
              pill={kurulabilir && !tr ? { yazi: "Kur", tikla: () => kur(e, kurulabilir) } : undefined}
              onTikla={() => ac(e.oyun.kimlik)}
            />
          );
        })} />
      )}

      {beklenenler.length > 0 && (
        <section className="one-bolum">
          <div className="one-baslik">
            <h2>🔜 Türkçesi beklenenler</h2>
            <small>yamaları duyuruldu, çıkışlarını buradan takip et</small>
          </div>
          <div className="beklenen-satir">
            {beklenenler.map((b) => (
              <div key={b.id} className="beklenen-kart" title={b.not ?? undefined}>
                <span className="beklenen-ad">{b.ad}</span>
                {b.kaynak_link && (
                  <button
                    className="beklenen-link"
                    onClick={() => void linkAc(b.kaynak_link!)}
                    aria-label={`${b.ad} duyurusunu aç`}
                    title="Duyuruyu aç"
                  >↗</button>
                )}
              </div>
            ))}
          </div>
        </section>
      )}

      {kesfet.length > 0 && (
        <Bolum
          baslik="Keşfet"
          cipler={
            <div className="one-cipler" role="group" aria-label="Keşfet filtreleri">
              {KESFET_CIPLER.map(([k, yazi]) => (
                <button key={k} className={`one-cip${cip === k ? " aktif" : ""}`} aria-pressed={cip === k} onClick={() => setCip(k)}>
                  {yazi}
                </button>
              ))}
            </div>
          }
          cocuklar={kesfet.slice(0, 12).map((k) => {
            const lk = k.link;
            return (
              <Poster
                key={k.oyun_id}
                gorselId={k.oyun_id}
                ad={k.ad}
                appid={k.appid}
                rozet={k.resmi_turkce ? { yazi: "Resmi Türkçe", sinif: "resmi" } : k.ucret === "ucretsiz" ? { yazi: "Ücretsiz", sinif: "ucretsiz" } : null}
                dublaj={k.dublaj}
                meta={k.resmi_turkce && !k.ekip_ad ? "resmî destek" : `${k.yama_sayisi} yama${k.ekip_ad ? ` · ${k.ekip_ad}` : ""}`}
                onTikla={lk ? () => void linkAc(lk) : undefined}
              />
            );
          })}
        />
      )}
    </div>
  );
}