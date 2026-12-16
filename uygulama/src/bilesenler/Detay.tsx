import { useMemo, useRef, useState, type CSSProperties, type ReactNode } from "react";
import type { KartsizKurulum, OyunEslesmesi, YamaKarti } from "../api/tipler";
import { oyunu_baslat } from "../api/komutlar";
import { useFlip } from "../hooklar/hareket";
import { bas2, bugunNo, gunOnce, kisaEkipAdi, onceYaz, renkTonu, tarihYaz } from "../mantik/metin";
import { steamGorsel } from "../mantik/gorsel";
import { baskaKurulu, kayitli, kurulabilirMi } from "../mantik/kurulum";
import { KartKurulumu, KartsizPanel, type KurulumDenetimi } from "./Kurulum";
import type { OneriAcilis } from "./OneriFormu";
import {
  OLCUTLAR, UYUM_YAZI, VARSAYILAN_SECIM, olcutTutar, pusulaSirala, uyum, zamanCizgisiHesapla,
  type Olcut, type Uyum,
} from "../mantik/pusula";
import AcilisPerdesi from "./AcilisPerdesi";
import { GorselKutu, Ikon, UcretRozeti, Yildiz, YontemRozeti } from "./ortak";

const UYUM_RENK: Record<Uyum, string> = { uyumlu: "var(--free)", belki: "var(--paid)", eski: "var(--old)", bilinmiyor: "var(--ac)" };
const UYUM_ROZET: Record<Uyum, string> = { uyumlu: "b-free", belki: "b-paid", eski: "b-old", bilinmiyor: "b-n" };

function siteAdi(s: string | null): string {
  try { return s ? new URL(s).hostname.replace("www.", "") : ""; } catch { return ""; }
}

function ZamanCizgisi({ kartlar, oyunTarih, vurgula }: { kartlar: YamaKarti[]; oyunTarih: string | null; vurgula: (id: string | null) => void }) {
  const kurulu = kartlar.find((k) => k.kurulum_tarihi && k.kurulum_durumu !== "yarim");
  const v = useMemo(() => zamanCizgisiHesapla(kartlar, oyunTarih), [kartlar, oyunTarih]);
  const oyunVar = v.oyunX != null && oyunTarih != null;
  const renk = (k: YamaKarti): Uyum => (oyunVar ? uyum(k, oyunTarih) : "bilinmiyor");
  return (
    <section className="panel" aria-label="Uyumluluk zaman çizgisi">
      <div className="p-head">
        <div>
          <div className="p-title"><Ikon ad="clock" stil={{ color: "var(--ac)" }} />Uyumluluk zaman çizgisi</div>
          <div className="p-sub">
            {oyunVar
              ? `Oyun ${tarihYaz(oyunTarih)} tarihinde güncellendi. Bu tarihten sonra güncellenen yamalar büyük olasılıkla uyumludur.`
              : "Yamaların güncellenme tarihleri. Oyunun son güncelleme tarihi bu oyun için bilinmiyor, bu yüzden uyum durumu gösterilmiyor."}
          </div>
        </div>
        {oyunVar && (
          <div className="legend">
            {(["uyumlu", "belki", "eski"] as Uyum[]).map((k) => (
              <span key={k} style={{ ["--c" as string]: UYUM_RENK[k] }}><i />{UYUM_YAZI[k]}</span>
            ))}
          </div>
        )}
      </div>
      {v.noktalar.length > 0 ? (
        <div className="tl" style={{ height: 118 + v.seritSayisi * 34 }}>
          <div className="tl-axis" />
          {oyunVar && <div className="tl-zone" style={{ left: `${v.oyunX}%`, right: `${100 - (v.ticks[0]?.x ?? 98)}%` }} />}
          {v.ticks.map((t) => <span key={t.ad} className="tl-tick" style={{ left: `${t.x}%` }}>{t.ad}</span>)}
          {oyunVar && (
            <div className="tl-game" style={{ left: `${v.oyunX}%` }}>
              <span>Oyun güncellemesi · {tarihYaz(oyunTarih)}</span><i />
            </div>
          )}
          {v.noktalar.map((p, i) => (
            <div
              key={p.kart.yama.id}
              className="tl-pt"
              style={{ ["--i" as string]: i, ["--c" as string]: UYUM_RENK[renk(p.kart)], left: `${p.x}%`, top: 57 } as CSSProperties}
              onPointerEnter={() => vurgula(p.kart.yama.id)}
              onPointerLeave={() => vurgula(null)}
              title={`${p.kart.ekip.ad} · ${tarihYaz(p.kart.yama.guncelleme_tarihi)}`}
            >
              <span className="dot" />
              <span className="stem" style={{ height: 26 + p.serit * 34 }} />
              <span className="lbl">{kisaEkipAdi(p.kart.ekip.ad)}<small>{tarihYaz(p.kart.yama.guncelleme_tarihi)}</small></span>
            </div>
          ))}
        </div>
      ) : (
        <p className="hint">Hiçbir yamanın tarihi bilinmiyor.</p>
      )}
      {kurulu?.kurulum_tarihi && (
        <div className="hint">
          <span className="pip" />Bu bilgisayarda kuruldu ({tarihYaz(kurulu.kurulum_tarihi.slice(0, 10))}) · {kurulu.ekip.ad}
        </div>
      )}
      {v.tarihsiz.length > 0 && (
        <div className="hint"><Ikon ad="warn" stil={{ width: 14, height: 14 }} />Tarihi bilinmeyen: {v.tarihsiz.map((k) => k.ekip.ad).join(", ")}</div>
      )}
    </section>
  );
}

function PusulaKarti({ k, sira, ilk, secim, oyunTarih, vurgulu, linkAc, kurulumAlani }: {
  k: YamaKarti; sira: number; ilk: boolean; secim: Olcut[]; oyunTarih: string | null; vurgulu: boolean; linkAc: (u: string) => void; kurulumAlani: ReactNode;
}) {
  const { yama, ekip } = k;
  const b = { oyunTarih, bugun: bugunNo() };
  const tutan = secim.filter((o) => olcutTutar(o, k, b));
  const sonuk = (o: Olcut) => (secim.includes(o) && !olcutTutar(o, k, b) ? "fact-miss" : "");
  const g = gunOnce(yama.guncelleme_tarihi, b.bugun);
  // Sürüm satırı: Steam sürüm numarası karşılaştırması varsa o, yoksa zaman çizgisindeki uyum
  const u = uyum(k, oyunTarih);
  const surum =
    k.surum_uyarisi === "uyumlu" ? { y: "Sürüm uyumlu", c: "b-free" }
    : k.surum_uyarisi === "farkli" ? { y: "Sürüm farklı", c: "b-paid" }
    : { y: UYUM_YAZI[u], c: UYUM_ROZET[u] };
  return (
    <article className={`pcard${ilk ? " first" : ""}${vurgulu ? " vurgu" : ""}`} data-flip={yama.id} style={{ animation: `viewIn .4s var(--ease) both`, animationDelay: `${sira * 70}ms` }}>
      <span className="firstlbl"><Yildiz />Senin önceliklerine göre ilk sırada</span>
      <span className="rank num">{String(sira + 1).padStart(2, "0")}</span>
      <div className="team">
        <span className="avatar" style={{ ["--h" as string]: renkTonu(ekip.id) }}>{bas2(ekip.ad)}</span>
        <div><div className="tname">{ekip.ad}</div><div className="tsite">{siteAdi(ekip.site)}</div></div>
      </div>
      <div className="meter">
        {secim.length > 0 ? (
          <>
            <div className="bar">{secim.map((o) => <i key={o} className={olcutTutar(o, k, b) ? "y" : ""} title={OLCUTLAR.find((x) => x.k === o)?.ad} />)}</div>
            <div className="txt"><b className="num">{tutan.length}/{secim.length}</b> önceliğine uyuyor{tutan.length ? ": " + tutan.map((o) => OLCUTLAR.find((x) => x.k === o)!.ad.toLowerCase()).join(", ") : ""}</div>
          </>
        ) : <div className="txt">Öncelik seçilmedi</div>}
      </div>
      <dl className="facts">
        <dt>Ücret</dt><dd className={sonuk("ucretsiz")}><UcretRozeti ucret={yama.ucret} /></dd>
        <dt>Yöntem</dt><dd className={sonuk("elle")}><YontemRozeti yontem={yama.yontem} />{yama.dublaj_var && <span className="badge b-dublaj" title="Türkçe seslendirme var">🎙 Dublaj</span>}</dd>
        <dt>Tarih</dt><dd className={`num ${sonuk("guncel")}`}>{tarihYaz(yama.guncelleme_tarihi)} <span style={{ color: "var(--text-3)", fontSize: 12 }}>{onceYaz(g)}</span></dd>
        <dt>Sürüm</dt>
        <dd className={sonuk("uyumlu")}>
          <span className={`badge ${surum.c}`}>{surum.y}</span>
          {yama.yama_surumu && <span className="num" style={{ fontSize: 12, color: "var(--text-2)" }}>v{String(yama.yama_surumu).replace(/^v/i, "")}</span>}
        </dd>
      </dl>
      {k.surum_uyarisi === "farkli" && (
        <p className="warn" role="alert"><Ikon ad="warn" stil={{ width: 14, height: 14, marginTop: 1 }} />Bu yama oyunun başka bir sürümüyle test edildi, sizdeki sürüm farklı. Yama çalışmayabilir.</p>
      )}
      <div className="pnote">
        {yama.uyarilar?.length ? <span className="warn"><Ikon ad="warn" stil={{ width: 14, height: 14, marginTop: 1 }} />{yama.uyarilar[0]}</span> : yama.fiyat_notu}
      </div>
      <div className="kur-alan">
        {kurulumAlani}
        {/* exe / mod yükleyici türünde kurulum alanı zaten aynı bağlantıya düğme koyar; yinelenmesin. */}
        {!(yama.kurulum && yama.kurulum.tur !== "zip") && (
          <button className="btn btn-ghost" onClick={() => linkAc(yama.link)}>Ekibin sayfasına git <Ikon ad="ext" /></button>
        )}
      </div>
    </article>
  );
}

/** Aynı oyuna çok yama varsa hızlı karşılaştırma tablosu; ⭐ = Pusulası sıralamasının birincisi. */
function Karsilastirma({ sirali, secimVar, oyunTarih }: { sirali: YamaKarti[]; secimVar: boolean; oyunTarih: string | null }) {
  const b = { oyunTarih, bugun: bugunNo() };
  const on = (i: number) => (secimVar && i === 0 ? "onerilen" : undefined);
  return (
    <section className="panel" aria-label="Yamaların hızlı karşılaştırması">
      <div className="p-head">
        <div>
          <div className="p-title"><Ikon ad="scan" stil={{ color: "var(--ac)" }} />Hızlı karşılaştırma</div>
          <div className="p-sub">Bu oyuna çıkan tüm yamalar yan yana. {secimVar ? "⭐ işaretli sütun, Pusulası sıralamasında birinci olan yamadır." : "Öncelik seçtiğinde Pusulası sıralamasının birincisi ⭐ ile işaretlenir."}</div>
        </div>
      </div>
      <div className="kars-kaydir">
        <table className="kars-tablo">
          <thead>
            <tr>
              <th scope="col"><span className="kars-ozet">Ekip</span></th>
              {sirali.map((k, i) => (
                <th key={k.yama.id} scope="col" className={on(i)}>
                  <div className="kars-ekip-hucre">
                    <span className="avatar" style={{ ["--h" as string]: renkTonu(k.ekip.id) }}>{bas2(k.ekip.ad)}</span>
                    <span className="kars-ekip-ad" title={k.ekip.ad}>{kisaEkipAdi(k.ekip.ad)}</span>
                  </div>
                  {secimVar && i === 0 && <span className="kars-yildiz"><Yildiz />Önerilen</span>}
                </th>
              ))}
            </tr>
          </thead>
          <tbody>
            <tr>
              <td>Ücret</td>
              {sirali.map((k, i) => <td key={k.yama.id} className={on(i)}><UcretRozeti ucret={k.yama.ucret} /></td>)}
            </tr>
            <tr>
              <td>Yöntem</td>
              {sirali.map((k, i) => (
                <td key={k.yama.id} className={on(i)}>
                  <YontemRozeti yontem={k.yama.yontem} />
                  {k.yama.dublaj_var && <span className="badge b-dublaj" title="Türkçe seslendirme var">🎙 Dublaj</span>}
                </td>
              ))}
            </tr>
            <tr>
              <td>Sürüm</td>
              {sirali.map((k, i) => {
                const s = k.surum_uyarisi === "uyumlu" ? { y: "Sürüm uyumlu", c: "b-free" }
                  : k.surum_uyarisi === "farkli" ? { y: "Sürüm farklı", c: "b-paid" }
                  : (() => { const u = uyum(k, oyunTarih); return { y: UYUM_YAZI[u], c: UYUM_ROZET[u] }; })();
                return (
                  <td key={k.yama.id} className={on(i)}>
                    <span className={`badge ${s.c}`}>{s.y}</span>
                    {k.yama.yama_surumu && <span className="num" style={{ fontSize: 12, color: "var(--text-2)" }}>v{String(k.yama.yama_surumu).replace(/^v/i, "")}</span>}
                  </td>
                );
              })}
            </tr>
            <tr>
              <td>Son güncelleme</td>
              {sirali.map((k, i) => {
                const g = gunOnce(k.yama.guncelleme_tarihi, b.bugun);
                return (
                  <td key={k.yama.id} className={on(i) ? "num onerilen" : "num"}>
                    {tarihYaz(k.yama.guncelleme_tarihi)}
                    <span style={{ color: "var(--text-3)", fontSize: 12 }}> {onceYaz(g)}</span>
                  </td>
                );
              })}
            </tr>
            <tr>
              <td>Kurulum</td>
              {sirali.map((k, i) => (
                <td key={k.yama.id} className={on(i)}>
                  {k.yama.kurulum?.tur === "zip" ? "Arşivden tek tık"
                    : k.yama.kurulum ? "Kurulum dosyası"
                    : "Ekip sayfasından"}
                </td>
              ))}
            </tr>
          </tbody>
        </table>
      </div>
    </section>
  );
}

interface Props {
  e: OyunEslesmesi;
  oyunTarih: string | null; // Steam appmanifest LastUpdated; yoksa null
  linkAc: (u: string) => void;
  cikar: () => void;
  geri: () => void;
  kurulum: KurulumDenetimi;
  /** Bu oyunun listede kartı olmayan kurulu yamaları. */
  kartsiz: KartsizKurulum[];
  onerAc: (a: OneriAcilis) => void;
}

export default function Detay({ e, oyunTarih, linkAc, cikar, geri, kurulum, kartsiz, onerAc }: Props) {
  const [secim, setSecim] = useState<Olcut[]>(VARSAYILAN_SECIM);
  const [vurgulu, setVurgulu] = useState<string | null>(null);
  const pano = useRef<HTMLDivElement>(null);
  useFlip(pano);
  const { oyun, kartlar } = e;
  const sirali = useMemo(() => pusulaSirala(kartlar, secim, { oyunTarih, bugun: bugunNo() }), [kartlar, secim, oyunTarih]);
  const ucretsiz = kartlar.filter((k) => k.yama.ucret === "ucretsiz").length;
  const son = kartlar.map((k) => k.yama.guncelleme_tarihi).filter((t): t is string => !!t).sort().pop();
  const [logoYok, setLogoYok] = useState(false);
  const [perde, setPerde] = useState(false); // Faz 4a: açılış perdesi
  const yuklu = oyun.magaza !== "elle" ? `${{ steam: "Steam", epic: "Epic", gog: "GOG" }[oyun.magaza]} ile yüklü` : "Elle eklendi";

  const mesaj =
    kartlar.length > 0 ? null
    : e.durum === "resmi_turkce" ? "Bu oyunun kendi Türkçesi var, yamaya gerek yok."
    : e.durum === "katalogda_yok" ? "Bu oyun henüz listemizde yok."
    : "Bu oyun için bilinen bir yama yok.";

  return (
    <div className="view">
      <section className="dhero">
        <div className="bg"><GorselKutu id={oyun.kimlik} ad={oyun.ad} appid={oyun.steam_appid} dosya="library_hero.jpg" /></div>
        <button className="back" onClick={geri}><Ikon ad="back" />Oyunlarım</button>
        <div className="dh-in">
          <div className="dh-cover"><GorselKutu id={oyun.kimlik} ad={oyun.ad} appid={oyun.steam_appid} dosya="library_600x900.jpg" /></div>
          <div>
            <div className="h-eyebrow">{yuklu} · Resmî Türkçe {e.durum === "resmi_turkce" ? "var" : "yok"}</div>
            <div style={{ marginTop: 12, minHeight: 50 }}>
              {oyun.steam_appid != null && !logoYok ? (
                <img className="dh-logo" alt={oyun.ad} src={steamGorsel(oyun.steam_appid, "logo.png")} onError={() => setLogoYok(true)} />
              ) : <h1 className="dh-title">{oyun.ad}</h1>}
            </div>
            {kartlar.length > 0 && (
              <div className="dh-meta num">
                <span className="badge b-glass">{kartlar.length} ekip yaması</span>
                <span className="badge b-glass">{ucretsiz} ücretsiz</span>
                {son && <span className="badge b-glass">Son yama {tarihYaz(son)}</span>}
              </div>
            )}
            <div style={{ marginTop: 16 }}>
              <button
                className="btn btn-ac"
                title={oyun.steam_appid != null ? "Steam üzerinden başlatır" : "Oyun klasörünü açar"}
                onClick={() => { setPerde(true); void oyunu_baslat(oyun.steam_appid, oyun.klasor).catch(() => {}); }}
              >
                <Ikon ad="sag" />Oyunu başlat
              </button>
            </div>
          </div>
        </div>
      </section>

      {perde && <AcilisPerdesi oyunAdi={oyun.ad} onKapat={() => setPerde(false)} />}

      {mesaj && <p className="empty" style={{ marginTop: 22 }}>{mesaj}</p>}
      <KartsizPanel liste={kartsiz} d={kurulum} />

      {kartlar.length > 0 && (
        <>
          <ZamanCizgisi kartlar={kartlar} oyunTarih={oyunTarih} vurgula={setVurgulu} />
          {kartlar.length >= 2 && <Karsilastirma sirali={sirali} secimVar={secim.length > 0} oyunTarih={oyunTarih} />}
          <section className="panel" aria-label="Yama Pusulası">
            <div className="p-head">
              <div>
                <div className="p-title"><Ikon ad="compass" stil={{ color: "var(--ac)" }} />Yama Pusulası</div>
                <div className="p-sub">Senin için neyin önemli olduğunu seç; kartlar buna göre sıralanır.{" "}
                  {kartlar.some((k) => kurulabilirMi(k) || kayitli(k.kurulum_durumu))
                    ? "İzin veren ekiplerin yaması buradan kurulabilir; diğerleri için ekibin sayfasına gidilir."
                    : "Bu oyunun yamaları ekibin sayfasından indirilir."}</div>
              </div>
              <div className="chips">
                <span className="lab">Önceliklerim</span>
                {OLCUTLAR.map((o) => (
                  <button
                    key={o.k}
                    className="chip"
                    aria-pressed={secim.includes(o.k)}
                    onClick={() => setSecim((s) => (s.includes(o.k) ? s.filter((x) => x !== o.k) : [...s, o.k]))}
                  >
                    <span className="ck"><Ikon ad="check" /></span>{o.ad}
                  </button>
                ))}
              </div>
            </div>
            <div className="pboard" ref={pano}>
              {sirali.map((k, i) => (
                <PusulaKarti
                  key={k.yama.id} k={k} sira={i} ilk={i === 0 && secim.length > 0} secim={secim} oyunTarih={oyunTarih}
                  vurgulu={vurgulu === k.yama.id} linkAc={linkAc}
                  kurulumAlani={
                    <KartKurulumu
                      k={k} e={e} d={kurulum} linkAc={linkAc}
                      engel={baskaKurulu(e, k.yama.id, kartsiz) ? "Bu oyunda başka bir yama kurulu; önce onu kaldırın." : null}
                    />
                  }
                />
              ))}
            </div>
            <div className="hint">Program hiçbir ekibi önermez ya da kötülemez; sıra yalnızca senin seçtiğin önceliklere göre oluşur.</div>
          </section>
        </>
      )}

      <footer className="detay-alt">
        <button className="link" onClick={() => onerAc({ oyun_id: e.katalog_oyun_id })}>
          Yama eksik/yanlış mı? Bildirin
        </button>
        {oyun.magaza === "elle" && <button className="link" onClick={cikar} disabled={kurulum.aktif?.oyun_kimlik === oyun.kimlik}>Listeden çıkar</button>}
      </footer>
    </div>
  );
}
