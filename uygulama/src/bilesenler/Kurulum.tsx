// Kurma/kaldırma parçaları: kart düğmeleri, ilerleme çubuğu, onay penceresi, kartsız kurulum paneli.
import { useEffect, useRef } from "react";
import type { KartsizKurulum, KurulumIlerleme, OyunEslesmesi, YamaKarti } from "../api/tipler";
import {
  EYLEM_YAZI, asamaYazi, boyutYaz, eylemler, hedefKlasor, kuranEylem, kurulabilirMi, surumYaz, type Eylem,
} from "../mantik/kurulum";
import { tarihYaz } from "../mantik/metin";
import { Ikon } from "./ortak";

/** Süren tek işlem. `kur` false ise kaldırma. */
export interface AktifIslem {
  oyun_kimlik: string;
  oyun_adi: string;
  yama_id: string;
  kur: boolean;
  ilerleme: KurulumIlerleme | null;
  iptalIstendi: boolean;
}

/** Onay bekleyen istek: pencerede gösterilecek her şey burada. */
export interface Istek {
  eylem: Eylem;
  oyun_kimlik: string;
  oyun_adi: string;
  yama_id: string;
  ekip_adi: string | null;
  /** Yalnızca kuran eylemlerde. */
  kart?: YamaKarti;
  klasor?: string;
}

export interface KurulumDenetimi {
  aktif: AktifIslem | null;
  iste: (i: Istek) => void;
  iptal: () => void;
}

export function IlerlemeCubugu({ islem, iptal }: { islem: AktifIslem; iptal: () => void }) {
  const i = islem.ilerleme;
  const yazi = !islem.kur ? "Orijinal dosyalar geri konuyor…" : islem.iptalIstendi ? "İptal ediliyor…" : asamaYazi(i);
  const olculu = islem.kur && !!i && i.asama !== "dogrulaniyor";
  return (
    <div className="kur-ilerleme">
      <div className="kur-asama num" aria-live="polite">{yazi}</div>
      <div
        className={`progress${olculu ? "" : " belirsiz"}`}
        role="progressbar"
        aria-label={yazi}
        aria-valuemin={0}
        aria-valuemax={100}
        aria-valuenow={olculu ? i.yuzde : undefined}
      >
        <i style={{ ["--p" as string]: olculu ? i.yuzde / 100 : 1 }} />
      </div>
      {islem.kur && i?.asama === "indiriliyor" && !islem.iptalIstendi && (
        <button className="btn btn-ghost" onClick={iptal}>İptal</button>
      )}
    </div>
  );
}

/** Rozet/uyarı + düğmeler. `engel`: kuran düğmeleri kapatan sebep. */
export function KartKurulumu({ k, e, engel, d, linkAc }: { k: YamaKarti; e: OyunEslesmesi; engel: string | null; d: KurulumDenetimi; linkAc?: (u: string) => void }) {
  const { yama, ekip, kurulum_durumu: durum } = k;
  const benim = d.aktif?.oyun_kimlik === e.oyun.kimlik && d.aktif.yama_id === yama.id;
  if (benim && d.aktif) return <IlerlemeCubugu islem={d.aktif} iptal={d.iptal} />;

  const liste = eylemler(durum, kurulabilirMi(k));
  const boyut = yama.kurulum?.dosya?.boyut;
  const tur = yama.kurulum?.tur;
  const mesgul = d.aktif ? "Başka bir işlem sürüyor." : null;
  const iste = (eylem: Eylem) => d.iste({
    eylem, oyun_kimlik: e.oyun.kimlik, oyun_adi: e.oyun.ad, yama_id: yama.id, ekip_adi: ekip.ad,
    kart: k, klasor: e.oyun.klasor,
  });
  const kurKapali = liste.some(kuranEylem) ? engel : null;

  return (
    <>
      {durum === "kurulamaz" && (tur === "exe" || tur === "mod_yukleyici") && (
        <div className="kur-durum">
          <span className="badge b-old">{tur === "exe" ? "Kurulum programı gerekir" : "Mod yükleyici gerekir"}</span>
          <p className="kur-not">
            {tur === "exe"
              ? "Bu yamayı ekibin kendi kurulum programı kurar; adımlar ekibin sayfasında."
              : "Önce bir mod yükleyici (BepInEx, MelonLoader vb.) gerekir; ayrıntılar ekibin sayfasında."}
          </p>
          {linkAc && (
            <button className="btn btn-ghost" onClick={() => linkAc(yama.link)}>
              Ekibin kurulumunu aç <Ikon ad="ext" />
            </button>
          )}
        </div>
      )}
      {(durum === "kurulu" || durum === "kurulu_eski") && (
        <div className="kur-durum">
          <span className="badge b-free"><Ikon ad="check" />Kurulu{k.kurulu_surum ? ` · ${surumYaz(k.kurulu_surum)}` : ""}</span>
          {k.oyun_guncellendi && <span className="kur-not">Oyun güncellendi, yama hâlâ kurulu.</span>}
          <span className="kur-not">Steam “dosyaları doğrula” yamayı siler.</span>
        </div>
      )}
      {durum === "kurulu_bozulmus" && (
        <p className="warn" role="alert"><Ikon ad="warn" stil={{ width: 14, height: 14 }} />Oyun güncellenmiş, yama bozulmuş olabilir.</p>
      )}
      {durum === "yarim" && (
        <p className="warn" role="alert"><Ikon ad="warn" stil={{ width: 14, height: 14 }} />Kurulum yarım kaldı. Oyunu eski haline getirin.</p>
      )}
      {kurKapali && <p className="kur-not">{kurKapali}</p>}
      <div className="kur-dugmeler">
        {liste.map((eylem, i) => (
          <button
            key={eylem}
            className={`btn ${i === 0 && eylem !== "kaldir" ? "btn-ac" : "btn-ghost"}`}
            disabled={!!mesgul || (kuranEylem(eylem) && !!engel)}
            title={mesgul ?? undefined}
            onClick={() => iste(eylem)}
          >
            {EYLEM_YAZI[eylem]}{eylem === "kur" && boyut ? ` · ${boyutYaz(boyut)}` : ""}
          </button>
        ))}
      </div>
    </>
  );
}

const ACIKLAMA: Partial<Record<Eylem, [string, string]>> = {
  kaldir: ["Yamayı kaldır", "Orijinal dosyalar geri konacak."],
  geri_al: ["Yarım kurulumu geri al", "Yedeği alınan dosyalar geri konacak, eklenen yeni dosyalar silinecek."],
  temizle: [
    "Kaydı temizle",
    "Hâlâ yamalı olan dosyalar orijinaline döndürülür. Oyun güncellemesinin değiştirdiği dosyalara dokunulmaz.",
  ],
};

export function OnayPenceresi({ istek, vazgec, onayla }: { istek: Istek; vazgec: () => void; onayla: () => void }) {
  const ilk = useRef<HTMLButtonElement>(null);
  useEffect(() => {
    ilk.current?.focus();
    const f = (ev: KeyboardEvent) => { if (ev.key === "Escape") vazgec(); };
    window.addEventListener("keydown", f);
    return () => window.removeEventListener("keydown", f);
  }, [vazgec]);

  const kuran = kuranEylem(istek.eylem);
  const k = istek.kart;
  const [baslik, aciklama] = ACIKLAMA[istek.eylem] ?? [
    `${EYLEM_YAZI[istek.eylem]}: ${istek.oyun_adi}`,
    "Değişen dosyaların yedeği alınır, istediğiniz zaman kaldırabilirsiniz.",
  ];
  const notlar = kuran ? k?.yama.kurulum?.notlar ?? [] : [];
  const uyarilar = kuran ? k?.yama.uyarilar ?? [] : [];

  return (
    <div className="pal-scrim" onMouseDown={(ev) => { if (ev.target === ev.currentTarget) vazgec(); }}>
      <div className="pal onay" role="alertdialog" aria-modal="true" aria-labelledby="onay-baslik" aria-describedby="onay-aciklama">
        <h2 className="p-title" id="onay-baslik">{baslik}</h2>
        <dl className="facts">
          <dt>Oyun</dt><dd>{istek.oyun_adi}</dd>
          {istek.ekip_adi && (<><dt>Ekip</dt><dd>{istek.ekip_adi}</dd></>)}
          {kuran && istek.klasor && (
            <><dt>Klasör</dt><dd className="yol">{hedefKlasor(istek.klasor, k?.yama.kurulum?.hedef?.alt_klasor)}</dd></>
          )}
        </dl>
        <p id="onay-aciklama">{aciklama}</p>
        {istek.eylem === "guncelle" && <p>Önce eski yama kaldırılır, sonra yenisi kurulur.</p>}
        {kuran && k?.surum_uyarisi === "farkli" && (
          <p className="warn"><Ikon ad="warn" stil={{ width: 14, height: 14 }} />Yama oyunun başka sürümü için yapılmış. Çalışmayabilir.</p>
        )}
        {uyarilar.map((u) => <p key={u} className="warn"><Ikon ad="warn" stil={{ width: 14, height: 14 }} />{u}</p>)}
        {notlar.length > 0 && <ul className="onay-not">{notlar.map((n) => <li key={n}>{n}</li>)}</ul>}
        <div className="onay-alt">
          <button ref={ilk} className="btn btn-ghost" onClick={vazgec}>Vazgeç</button>
          <button className="btn btn-ac" onClick={onayla}>{EYLEM_YAZI[istek.eylem]}</button>
        </div>
      </div>
    </div>
  );
}

/** Listede kartı kalmayan kurulu yamalar. Kaldırma her zaman mümkün olsun diye ayrı gösterilir. */
export function KartsizPanel({ liste, d }: { liste: KartsizKurulum[]; d: KurulumDenetimi }) {
  if (liste.length === 0) return null;
  return (
    <section className="panel" aria-label="Listede olmayan kurulu yamalar">
      <div className="p-title"><Ikon ad="folder" stil={{ color: "var(--ac)" }} />Bu bilgisayarda kurulu</div>
      <div className="p-sub">Bu yamalar artık listede gösterilmiyor ama kurulu duruyor. İstediğiniz zaman kaldırabilirsiniz.</div>
      {liste.map((k) => {
        const benim = d.aktif?.oyun_kimlik === k.oyun_kimlik && d.aktif.yama_id === k.yama_id;
        const [eylem] = eylemler(k.durum, false);
        return (
          <div className="kartsiz" key={`${k.oyun_kimlik}/${k.yama_id}`}>
            <div>
              <div className="tname">{k.oyun_adi}</div>
              <div className="kur-not num">
                {[k.ekip_adi ?? k.yama_id, surumYaz(k.yama_surumu), `${tarihYaz(k.tarih.slice(0, 10))} tarihinde kuruldu`].filter(Boolean).join(" · ")}
              </div>
              {k.durum === "yarim" && <p className="warn"><Ikon ad="warn" stil={{ width: 14, height: 14 }} />Kurulum yarım kaldı.</p>}
              {k.durum === "kurulu_bozulmus" && <p className="warn"><Ikon ad="warn" stil={{ width: 14, height: 14 }} />Oyun güncellenmiş, yama bozulmuş olabilir.</p>}
            </div>
            {benim && d.aktif ? <IlerlemeCubugu islem={d.aktif} iptal={d.iptal} /> : eylem && (
              <button
                className="btn btn-ghost"
                disabled={!!d.aktif}
                onClick={() => d.iste({ eylem, oyun_kimlik: k.oyun_kimlik, oyun_adi: k.oyun_adi, yama_id: k.yama_id, ekip_adi: k.ekip_adi })}
              >
                {EYLEM_YAZI[eylem]}
              </button>
            )}
          </div>
        );
      })}
    </section>
  );
}
