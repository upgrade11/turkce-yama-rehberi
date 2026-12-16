// Katalog düzeltme önerisi formu: Detay sayfasındaki "Bildirin" düğmesi bunu açar.
// Çıktı: GitHub Issues'a önceden dolu bağlantı (hesap/giriş gerekmez). Saf mantık mantik/oneri.ts'de.
import { useEffect, useMemo, useRef, useState } from "react";
import { katalog_ozet, link_ac } from "../api/komutlar";
import type { KatalogOzet } from "../api/tipler";
import { Ikon } from "./ortak";
import {
  oneriAlanlari, oneriBaglantisi, oneriBaslik, oneriGovde, TUR_ETIKET, UCRET_ETIKET, YONTEM_ETIKET,
  type OneriIcerik, type OneriTuru,
} from "../mantik/oneri";

export interface OneriAcilis {
  tur?: OneriTuru;
  oyun_id?: string | null;
}

interface Props {
  baslangic: OneriAcilis;
  kapat: () => void;
}

const TURLER = Object.keys(TUR_ETIKET) as OneriTuru[];

/** Seçilen alana göre giriş türü: liste (seçmeli) ya da düz metin. */
function alanGiris(anahtar: string): "ucret" | "yontem" | "evet_hayir" | "ekip" | "metin" {
  if (anahtar === "ucret") return "ucret";
  if (anahtar === "yontem") return "yontem";
  if (anahtar === "resmi_turkce") return "evet_hayir";
  if (anahtar === "ekip_id") return "ekip";
  return "metin";
}

export default function OneriFormu({ baslangic, kapat }: Props) {
  const [ozet, setOzet] = useState<KatalogOzet | null>(null);
  const [hata, setHata] = useState<string | null>(null);
  const [tur, setTur] = useState<OneriTuru>(baslangic.tur ?? "yama-eksik");
  const [oyunId, setOyunId] = useState<string | null>(baslangic.oyun_id ?? null);
  const [arama, setArama] = useState("");
  const [yamaId, setYamaId] = useState<string | null>(null);
  const [degerler, setDegerler] = useState<Record<string, string>>({});
  const [aciklama, setAciklama] = useState("");
  const ilk = useRef<HTMLButtonElement>(null);

  useEffect(() => {
    let birak = false;
    katalog_ozet()
      .then((o) => { if (!birak) setOzet(o); })
      .catch(() => { if (!birak) setHata("Katalog özeti alınamadı. Programı yeniden başlatıp deneyin."); });
    return () => { birak = true; };
  }, []);

  useEffect(() => {
    ilk.current?.focus();
    const f = (ev: KeyboardEvent) => { if (ev.key === "Escape") kapat(); };
    window.addEventListener("keydown", f);
    return () => window.removeEventListener("keydown", f);
  }, [kapat]);

  // Tür değişince yama seçimini ve oyun zorunluluğunu koru; alan değerleri türde kalmıyorsa sıfırla.
  useEffect(() => { setYamaId(null); }, [tur]);

  const oyun = ozet?.oyunlar.find((o) => o.id === oyunId) ?? null;
  const oyunAdayi = useMemo(() => {
    if (!ozet || !arama.trim()) return [];
    const q = arama.toLocaleLowerCase("tr");
    return ozet.oyunlar.filter((o) => o.ad.toLocaleLowerCase("tr").includes(q)).slice(0, 8);
  }, [ozet, arama]);

  const yamalar = useMemo(() => {
    if (!ozet || !oyunId) return [];
    return ozet.yamalar.filter((y) => y.oyun_id === oyunId);
  }, [ozet, oyunId]);
  const yama = ozet?.yamalar.find((y) => y.id === yamaId) ?? null;

  const yamaGerekli = tur === "yama-bilgisi" || tur === "yama-eksik";
  const alanlar = oneriAlanlari(tur);
  const icerik: OneriIcerik = { tur, oyun_id: oyunId, yama_id: yamaId, degerler, aciklama };

  function gonder() {
    if (!ozet) return;
    void link_ac(oneriBaglantisi(icerik, ozet));
    kapat();
  }

  return (
    <div className="pal-scrim" onMouseDown={(ev) => { if (ev.target === ev.currentTarget) kapat(); }}>
      <div className="pal oneri" role="dialog" aria-modal="true" aria-labelledby="oneri-baslik">
        <h2 className="p-title" id="oneri-baslik"><Ikon ad="compass" stil={{ color: "var(--ac)" }} />Katalog düzeltme öner</h2>
        {hata ? (
          <div className="onay-alt">
            <button ref={ilk} className="btn btn-ghost" onClick={kapat}>Kapat</button>
          </div>
        ) : !ozet ? (
          <p>Katalog yükleniyor…</p>
        ) : (
          <>
            <fieldset className="oneri-turler">
              <legend className="sr">Öneri türü</legend>
              {TURLER.map((t) => (
                <label key={t} className="chip" aria-pressed={tur === t}>
                  <input type="radio" name="oneri-tur" value={t} checked={tur === t} onChange={() => setTur(t)} />
                  {TUR_ETIKET[t]}
                </label>
              ))}
            </fieldset>

            {/* Oyun seçimi */}
            {oyun ? (
              <div className="oneri-secil">
                <span className="badge b-glass">{oyun.ad}</span>
                <button className="link" onClick={() => setOyunId(null)}>Değiştir</button>
              </div>
            ) : tur === "yeni-oyun" ? (
              <p className="oneri-not">Bu türde oyun seçmenize gerek yok; adı aşağıya yazın.</p>
            ) : (
              <>
                <label className="oneri-lbl" htmlFor="oneri-ara">Oyun</label>
                <input id="oneri-ara" placeholder="Katalogdan oyun arayın…" value={arama} onChange={(e) => setArama(e.target.value)} />
                {oyunAdayi.length > 0 && (
                  <div className="oneri-liste">
                    {oyunAdayi.map((o) => (
                      <button key={o.id} className="pal-it" onClick={() => { setOyunId(o.id); setArama(""); }}>
                        {o.ad}
                      </button>
                    ))}
                  </div>
                )}
              </>
            )}

            {/* Yama seçimi */}
            {yamaGerekli && oyun && (
              <>
                <label className="oneri-lbl" htmlFor="oneri-yama">Yama</label>
                {yamalar.length === 0 ? (
                  <p className="oneri-not">Bu oyunda kayıtlı yama yok; eksik yamayı aşağıdan bildirebilirsiniz.</p>
                ) : (
                  <select id="oneri-yama" value={yamaId ?? ""} onChange={(e) => setYamaId(e.target.value || null)}>
                    <option value="">— seçin —</option>
                    {yamalar.map((y) => {
                      const ekip = ozet.ekipler.find((x) => x.id === y.ekip_id)?.ad ?? y.ekip_id;
                      return <option key={y.id} value={y.id}>{ekip}</option>;
                    })}
                  </select>
                )}
              </>
            )}

            {/* Dinamik alanlar */}
            {alanlar.map((a) => {
              const giris = alanGiris(a.anahtar);
              const deger = degerler[a.anahtar] ?? "";
              const degistir = (v: string) => setDegerler((d) => ({ ...d, [a.anahtar]: v }));
              return (
                <div key={a.anahtar}>
                  <label className="oneri-lbl" htmlFor={`oneri-${a.anahtar}`}>{a.etiket}</label>
                  {giris === "ucret" ? (
                    <select id={`oneri-${a.anahtar}`} value={deger} onChange={(e) => degistir(e.target.value)}>
                      <option value="">— seçin —</option>
                      {Object.entries(UCRET_ETIKET).map(([k, etiket]) => <option key={k} value={k}>{etiket}</option>)}
                    </select>
                  ) : giris === "yontem" ? (
                    <select id={`oneri-${a.anahtar}`} value={deger} onChange={(e) => degistir(e.target.value)}>
                      <option value="">— seçin —</option>
                      {Object.entries(YONTEM_ETIKET).map(([k, etiket]) => <option key={k} value={k}>{etiket}</option>)}
                    </select>
                  ) : giris === "evet_hayir" ? (
                    <select id={`oneri-${a.anahtar}`} value={deger} onChange={(e) => degistir(e.target.value)}>
                      <option value="">— seçin —</option>
                      <option value="var">Var</option>
                      <option value="yok">Yok</option>
                    </select>
                  ) : giris === "ekip" ? (
                    <select id={`oneri-${a.anahtar}`} value={deger} onChange={(e) => degistir(e.target.value)}>
                      <option value="">— seçin —</option>
                      {ozet.ekipler.map((e) => <option key={e.id} value={e.id}>{e.ad}</option>)}
                    </select>
                  ) : (
                    <input id={`oneri-${a.anahtar}`} value={deger} onChange={(e) => degistir(e.target.value)} />
                  )}
                </div>
              );
            })}

            <label className="oneri-lbl" htmlFor="oneri-aciklama">Açıklama</label>
            <textarea id="oneri-aciklama" rows={3} value={aciklama} onChange={(e) => setAciklama(e.target.value)} placeholder="Neyi yanlış buldunuz? Nereden gördünüz?" />

            {ozet && (
              <details className="oneri-onizleme">
                <summary>Önizleme</summary>
                <div className="num">{oneriBaslik(icerik, ozet)}</div>
                <pre>{oneriGovde(icerik, ozet)}</pre>
              </details>
            )}

            <div className="onay-alt">
              <button ref={ilk} className="btn btn-ghost" onClick={kapat}>Vazgeç</button>
              <button className="btn btn-ac" onClick={gonder} disabled={!ozet}>
                GitHub'da aç<Ikon ad="ext" />
              </button>
            </div>
          </>
        )}
      </div>
    </div>
  );
}