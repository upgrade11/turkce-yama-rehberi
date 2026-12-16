import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import {
  elle_oyun_ekle, elle_oyun_sil, ilerleme_dinle, katalog_ozet, katalogu_yenile, kurulum_iptal, link_ac, oyunlarim,
  steam_son_guncelleme, yama_kaldir, yama_kur, yeni_surum_var, type YeniSurum,
} from "./api/komutlar";
import type { KatalogOzet, OyunEslesmesi, OyunlarimSonucu, UygulamaHatasi } from "./api/tipler";
import AnaSayfa from "./bilesenler/AnaSayfa";
import Detay from "./bilesenler/Detay";
import DurumCubugu from "./bilesenler/DurumCubugu";
import ElleEkle from "./bilesenler/ElleEkle";
import Filtreler from "./bilesenler/Filtreler";
import KomutPaleti, { type Komut } from "./bilesenler/KomutPaleti";
import KuruluYamalar from "./bilesenler/KuruluYamalar";
import OneriFormu, { type OneriAcilis } from "./bilesenler/OneriFormu";
import Spotlight from "./bilesenler/Spotlight";
import YanMenu, { type Sayfa } from "./bilesenler/YanMenu";
import {
  IlerlemeCubugu, KartsizPanel, OnayPenceresi, type AktifIslem, type Istek, type KurulumDenetimi,
} from "./bilesenler/Kurulum";
import { Ikon } from "./bilesenler/ortak";
import { HareketSaglayici, useHareket } from "./hooklar/hareket";
import { kuranEylem } from "./mantik/kurulum";
import { FILTRESIZ, filtreAcik, filtrele, sirala, type FiltreAyari } from "./mantik/filtre";
import { unixTarih } from "./mantik/metin";
import { surumBildirimi } from "./mantik/surum";
import { VARSAYILAN_TEMA, oyunTemasi, temaUygula } from "./mantik/tema";
import "./stil.css";

function hataYazisi(h: unknown): string {
  const e = h as Partial<UygulamaHatasi> | null;
  return e && typeof e.mesaj === "string" ? e.mesaj : "Beklenmeyen bir sorun oluştu.";
}
function ilkSov(): number {
  try { return sessionStorage.getItem("tarandi") ? 0 : 1; } catch { return 1; }
}

function Uygulama() {
  const { azalt, degistir: hareketDegistir } = useHareket();
  const [sonuc, setSonuc] = useState<OyunlarimSonucu | null>(null);
  const [yukleniyor, setYukleniyor] = useState(true);
  const [hata, setHata] = useState<string | null>(null);
  const [filtre, setFiltre] = useState<FiltreAyari>(FILTRESIZ);
  const [secili, setSecili] = useState<string | null>(null); // null = seçili sayfa açık
  const [sayfa, setSayfa] = useState<Sayfa>("kesfet");
  const [yeniSurum, setYeniSurum] = useState<YeniSurum | null>(null);
  const [palet, setPalet] = useState(false);
  const [oneri, setOneri] = useState<OneriAcilis | null>(null);
  const [sov, setSov] = useState(ilkSov);
  const [oyunTarihi, setOyunTarihi] = useState<{ kimlik: string; tarih: string | null } | null>(null);

  const [ozet, setOzet] = useState<KatalogOzet | null>(null);

  useEffect(() => { void yeni_surum_var().then(setYeniSurum); }, []);
  // Spotlight araması için katalog özeti (açılışta bir kez; hata olursa sessizce boş kalır).
  useEffect(() => { void katalog_ozet().then(setOzet).catch(() => {}); }, []);

  // ---- kurma / kaldırma (aynı anda tek işlem) ----
  const [istek, setIstek] = useState<Istek | null>(null);
  const [aktifIslem, setAktifIslem] = useState<AktifIslem | null>(null);
  const [bilgi, setBilgi] = useState<string | null>(null);
  const islemVar = useRef(false);

  useEffect(() => {
    let birak: (() => void) | null = null;
    let kapandi = false;
    void ilerleme_dinle((i) => {
      setAktifIslem((a) => (a && a.kur && a.yama_id === i.yama_id ? { ...a, ilerleme: i } : a));
    }).then((f) => { if (kapandi) f(); else birak = f; }).catch(() => { /* ilerleme gösterilemez, işlem sürer */ });
    return () => { kapandi = true; birak?.(); };
  }, []);

  const yukle = useCallback(async (guncelle: boolean, yenileKomutu = false) => {
    setYukleniyor(true);
    try {
      if (yenileKomutu) await katalogu_yenile();
      setSonuc(await oyunlarim(guncelle));
      setHata(null);
    } catch (h) {
      setHata(hataYazisi(h));
    } finally {
      setYukleniyor(false);
    }
  }, []);
  useEffect(() => { void yukle(true); }, [yukle]);

  const eslesmeler = sonuc?.eslesmeler ?? [];
  const liste = useMemo(() => sirala(filtrele(eslesmeler, filtre)), [sonuc, filtre]); // eslint-disable-line react-hooks/exhaustive-deps
  const aktif = secili ? eslesmeler.find((e) => e.oyun.kimlik === secili) ?? null : null;

  // Dinamik tema: detayda oyunun renkleri, başka yerde lale kırmızısı
  const temaAyarla = useCallback(async (e: OyunEslesmesi | null) => {
    if (!e || e.kartlar.length === 0) return temaUygula(VARSAYILAN_TEMA);
    temaUygula(await oyunTemasi(e.oyun.kimlik, e.oyun.steam_appid));
  }, []);
  useEffect(() => {
    void temaAyarla(aktif);
  }, [aktif, temaAyarla]);

  // Zaman çizgisi için oyunun son güncellemesi (yalnızca Steam, yerel okuma); yoksa null
  useEffect(() => {
    if (!aktif || aktif.oyun.magaza !== "steam" || aktif.oyun.steam_appid == null) return;
    const { kimlik, klasor, steam_appid } = aktif.oyun;
    let iptal = false;
    void steam_son_guncelleme(klasor, steam_appid).then((sn) => {
      if (!iptal) setOyunTarihi({ kimlik, tarih: sn ? unixTarih(sn) : null });
    });
    return () => { iptal = true; };
  }, [aktif]);

  async function calistir(i: Istek) {
    setIstek(null);
    if (islemVar.current) return;
    islemVar.current = true;
    const kur = kuranEylem(i.eylem);
    setHata(null);
    setBilgi(null);
    setAktifIslem({ oyun_kimlik: i.oyun_kimlik, oyun_adi: i.oyun_adi, yama_id: i.yama_id, kur, ilerleme: null, iptalIstendi: false });
    let sorun: string | null = null;
    let not: string | null = null;
    try {
      if (kur) {
        await yama_kur(i.yama_id, i.oyun_kimlik);
        not = `${i.oyun_adi}: yama kuruldu.`;
      } else {
        const r = await yama_kaldir(i.yama_id, i.oyun_kimlik);
        not = r.dokunulmayan.length
          ? `${i.oyun_adi}: kaldırıldı. Sonradan değiştiği için dokunulmayan dosyalar: ${r.dokunulmayan.join(", ")}`
          : `${i.oyun_adi}: orijinal dosyalar geri kondu.`;
      }
    } catch (h) {
      sorun = hataYazisi(h);
    }
    // Başarısız olsa da durum değişmiş olabilir (yarım kayıt, kaldırılmış eski yama): listeyi tazele.
    await yukle(false);
    setAktifIslem(null);
    islemVar.current = false;
    if (sorun) setHata(sorun);
    else setBilgi(not);
  }
  const kurulum: KurulumDenetimi = {
    aktif: aktifIslem,
    iste: setIstek,
    iptal: () => {
      setAktifIslem((a) => a && { ...a, iptalIstendi: true });
      void kurulum_iptal();
    },
  };
  const vazgec = useCallback(() => setIstek(null), []);
  const kartsiz = sonuc?.kartsiz_kurulumlar ?? [];

  async function linkAc(url: string) {
    try { await link_ac(url); } catch (h) { setHata(hataYazisi(h)); }
  }
  async function ekle(klasor: string) {
    try {
      const yeni = await elle_oyun_ekle(klasor);
      await yukle(false);
      setSecili(yeni.kimlik);
    } catch (h) { setHata(hataYazisi(h)); }
  }
  async function cikar(kimlik: string) {
    try {
      await elle_oyun_sil(kimlik);
      setSecili(null);
      await yukle(false);
    } catch (h) { setHata(hataYazisi(h)); }
  }
  const tara = useCallback(async () => {
    setSecili(null);
    await yukle(true);
    setSov((s) => s + 1);
  }, [yukle]);
  const git = useCallback((s: Sayfa) => { setSecili(null); setSayfa(s); }, []);

  // Ctrl+K paleti açar, Esc kapatır
  useEffect(() => {
    const f = (ev: KeyboardEvent) => {
      if (ev.ctrlKey && ev.key.toLowerCase() === "k") { ev.preventDefault(); setPalet((p) => !p); }
      else if (ev.key === "Escape") setPalet(false);
    };
    window.addEventListener("keydown", f);
    return () => window.removeEventListener("keydown", f);
  }, []);

  const komutlar: Komut[] = [
    { t: "Keşfet", s: "Arama merkezli keşif sayfası", ikon: "search", calis: () => git("kesfet") },
    { t: "Oyunlarım", s: "Ana sayfa", ikon: "home", calis: () => git("ana") },
    { t: "Kurulu yamalar", s: "Bu bilgisayarda kurulu Türkçe yamalar", ikon: "check", calis: () => git("kurulu") },
    { t: "Yeniden tara", s: "Bilgisayardaki oyunları bul", ikon: "scan", calis: () => void tara() },
    { t: "Hareketi azalt", s: azalt ? "Şu an açık — kapatmak için çalıştır" : "Animasyonları kapat", ikon: "calm", calis: hareketDegistir },
    { t: "Katalog düzeltme öner", s: "Eksik/yanlış katalog bilgisini GitHub üzerinden bildir", ikon: "compass", calis: () => setOneri({}) },
  ];

  const oyunTarih = aktif && oyunTarihi?.kimlik === aktif.oyun.kimlik ? oyunTarihi.tarih : null;

  return (
    <>
      <div className="aurora" aria-hidden="true"><i /><i /></div>
      <header className="top">
        <button className="logo" onClick={() => git("ana")} aria-label="Türkçe Yama Rehberi, ana sayfa">
          <span className="logo-mark"><Ikon ad="logo" stil={{ strokeWidth: 2.6 }} /></span>Türkçe Yama Rehberi
        </button>
        <div className="spacer" />
        <button className="cmdk" onClick={() => setPalet(true)} aria-label="Komut paleti">
          <Ikon ad="search" /><span>Oyun ara ya da komut yaz…</span><span className="kbd">Ctrl K</span>
        </button>
        <ElleEkle ekle={ekle} />
        <button className="btn btn-ghost calm-btn" aria-pressed={azalt} onClick={hareketDegistir} title="Hareketi azalt">
          <Ikon ad="calm" /><span className="sr">Hareketi azalt</span>
        </button>
        <button className="btn btn-ghost" onClick={() => void tara()} disabled={yukleniyor}>
          <Ikon ad="scan" />Tara
        </button>
      </header>

      {yeniSurum && (
        <div className="banner" role="status">
          <span>{surumBildirimi(yeniSurum)}</span>
          <button className="link" onClick={() => void linkAc(yeniSurum.indirme_sayfasi)}>İndirme sayfasını aç</button>
          <button className="link" onClick={() => setYeniSurum(null)}>Kapat</button>
        </div>
      )}
      {hata && (
        <div className="banner" role="alert">
          <span className="warn"><Ikon ad="warn" stil={{ width: 16, height: 16 }} />{hata}</span>
          <button className="link" onClick={() => setHata(null)}>Kapat</button>
        </div>
      )}

      {bilgi && (
        <div className="banner" role="status">
          <span>{bilgi}</span>
          <button className="link" onClick={() => setBilgi(null)}>Kapat</button>
        </div>
      )}
      {aktifIslem && aktif?.oyun.kimlik !== aktifIslem.oyun_kimlik && (
        <div className="banner">
          <button className="link" onClick={() => setSecili(aktifIslem.oyun_kimlik)}>{aktifIslem.oyun_adi}</button>
          <IlerlemeCubugu islem={aktifIslem} iptal={kurulum.iptal} />
        </div>
      )}

      <YanMenu sayfa={sayfa} git={git} />

      <main>
        {aktif ? (
          <Detay key={aktif.oyun.kimlik} e={aktif} oyunTarih={oyunTarih} linkAc={linkAc} cikar={() => cikar(aktif.oyun.kimlik)} geri={() => setSecili(null)}
            kurulum={kurulum} kartsiz={kartsiz.filter((k) => k.oyun_kimlik === aktif.oyun.kimlik)} onerAc={(a) => setOneri(a)} />
        ) : sayfa === "kurulu" ? (
          <KuruluYamalar eslesmeler={eslesmeler} kartsiz={kartsiz} ac={setSecili} d={kurulum} linkAc={linkAc} />
        ) : sayfa === "kesfet" ? (
          <Spotlight
            eslesmeler={eslesmeler}
            kartsiz={kartsiz}
            ozet={ozet}
            hazir={!!sonuc && !yukleniyor}
            ac={setSecili}
            d={kurulum}
            linkAc={linkAc}
            paletAc={() => setPalet(true)}
          />
        ) : (
          <>
          <AnaSayfa
            kartsiz={kartsiz}
            eslesmeler={eslesmeler}
            liste={liste}
            filtreAcik={filtreAcik(filtre)}
            filtre={<Filtreler ayar={filtre} degistir={setFiltre} />}
            sov={sov}
            hazir={!!sonuc && !yukleniyor}
            ac={setSecili}
            tema={temaAyarla}
          />
          <KartsizPanel liste={kartsiz} d={kurulum} />
          </>
        )}
        <DurumCubugu sonuc={sonuc} yukleniyor={yukleniyor} yenile={() => yukle(true, true)} />
      </main>

      {istek && <OnayPenceresi istek={istek} vazgec={vazgec} onayla={() => void calistir(istek)} />}
      {oneri && <OneriFormu baslangic={oneri} kapat={() => setOneri(null)} />}
      {palet && <KomutPaleti kapat={() => setPalet(false)} eslesmeler={eslesmeler} komutlar={komutlar} ac={setSecili} />}
    </>
  );
}

export default function App() {
  return (
    <HareketSaglayici>
      <Uygulama />
    </HareketSaglayici>
  );
}
