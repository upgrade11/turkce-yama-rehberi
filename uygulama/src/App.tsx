import { useCallback, useEffect, useMemo, useState } from "react";
import {
  elle_oyun_ekle, elle_oyun_sil, katalogu_yenile, link_ac, oyunlarim, steam_son_guncelleme, yeni_surum_var, type YeniSurum,
} from "./api/komutlar";
import type { OyunEslesmesi, OyunlarimSonucu, UygulamaHatasi } from "./api/tipler";
import AnaSayfa from "./bilesenler/AnaSayfa";
import Detay from "./bilesenler/Detay";
import DurumCubugu from "./bilesenler/DurumCubugu";
import ElleEkle from "./bilesenler/ElleEkle";
import Filtreler from "./bilesenler/Filtreler";
import KomutPaleti, { type Komut } from "./bilesenler/KomutPaleti";
import { Ikon } from "./bilesenler/ortak";
import { HareketSaglayici, useHareket } from "./hooklar/hareket";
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
  const [secili, setSecili] = useState<string | null>(null); // null = ana sayfa
  const [yeniSurum, setYeniSurum] = useState<YeniSurum | null>(null);
  const [palet, setPalet] = useState(false);
  const [sov, setSov] = useState(ilkSov);
  const [oyunTarihi, setOyunTarihi] = useState<{ kimlik: string; tarih: string | null } | null>(null);

  useEffect(() => { void yeni_surum_var().then(setYeniSurum); }, []);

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
    { t: "Oyunlarım", s: "Ana sayfa", ikon: "home", calis: () => setSecili(null) },
    { t: "Yeniden tara", s: "Bilgisayardaki oyunları bul", ikon: "scan", calis: () => void tara() },
    { t: "Hareketi azalt", s: azalt ? "Şu an açık — kapatmak için çalıştır" : "Animasyonları kapat", ikon: "calm", calis: hareketDegistir },
  ];

  const oyunTarih = aktif && oyunTarihi?.kimlik === aktif.oyun.kimlik ? oyunTarihi.tarih : null;

  return (
    <>
      <div className="aurora" aria-hidden="true"><i /><i /></div>
      <header className="top">
        <button className="logo" onClick={() => setSecili(null)} aria-label="Türkçe Yama Rehberi, ana sayfa">
          <span className="logo-mark"><Ikon ad="logo" stil={{ strokeWidth: 2.6 }} /></span>Türkçe Yama Rehberi
        </button>
        <nav className="seg" aria-label="Ana menü">
          <button aria-current={secili === null ? "page" : undefined} onClick={() => setSecili(null)}>Oyunlarım</button>
        </nav>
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

      <main>
        {aktif ? (
          <Detay key={aktif.oyun.kimlik} e={aktif} oyunTarih={oyunTarih} linkAc={linkAc} cikar={() => cikar(aktif.oyun.kimlik)} geri={() => setSecili(null)} />
        ) : (
          <AnaSayfa
            eslesmeler={eslesmeler}
            liste={liste}
            filtreAcik={filtreAcik(filtre)}
            filtre={<Filtreler ayar={filtre} degistir={setFiltre} />}
            sov={sov}
            hazir={!!sonuc && !yukleniyor}
            ac={setSecili}
            tema={temaAyarla}
          />
        )}
        <DurumCubugu sonuc={sonuc} yukleniyor={yukleniyor} yenile={() => yukle(true, true)} />
      </main>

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
