import { useCallback, useEffect, useMemo, useState } from "react";
import { elle_oyun_ekle, elle_oyun_sil, link_ac, oyunlarim, katalogu_yenile, yeni_surum_var, type YeniSurum } from "./api/komutlar";
import { surumBildirimi } from "./mantik/surum";
import type { OyunEslesmesi, OyunlarimSonucu, UygulamaHatasi } from "./api/tipler";
import DurumCubugu from "./bilesenler/DurumCubugu";
import ElleEkle from "./bilesenler/ElleEkle";
import Filtreler from "./bilesenler/Filtreler";
import OyunListesi from "./bilesenler/OyunListesi";
import YamaKarti from "./bilesenler/YamaKarti";
import { FILTRESIZ, filtreAcik, filtrele, sirala, type FiltreAyari } from "./mantik/filtre";
import "./stil.css";

function hataYazisi(h: unknown): string {
  const e = h as Partial<UygulamaHatasi> | null;
  return e && typeof e.mesaj === "string" ? e.mesaj : "Beklenmeyen bir sorun oluştu.";
}

function Detay({ e, linkAc, cikar }: { e: OyunEslesmesi; linkAc: (u: string) => void; cikar: () => void }) {
  const [bildirim, setBildirim] = useState(false);
  return (
    <section className="detay">
      <header>
        <h2>{e.oyun.ad}</h2>
        <p className="soluk">
          {e.kartlar.length > 0
            ? `${e.kartlar.length} ekibin Türkçe yaması var. Program yama kurmaz; ekibin sayfasına yönlendirir.`
            : e.durum === "resmi_turkce"
              ? "Bu oyunun kendi Türkçesi var, yamaya gerek yok."
              : e.durum === "katalogda_yok"
                ? "Bu oyun henüz listemizde yok."
                : "Bu oyun için bilinen bir yama yok."}
        </p>
      </header>

      {e.kartlar.length > 0 && (
        <div className="kartlar">
          {e.kartlar.map((k) => (
            <YamaKarti key={k.yama.id} kart={k} linkAc={linkAc} />
          ))}
        </div>
      )}

      <footer className="detay-alt">
        <button className="baglanti" onClick={() => setBildirim(true)}>
          Yama eksik/yanlış mı? Bildirin
        </button>
        {bildirim && <span className="soluk">Bildirim formu yakında eklenecek.</span>}
        {e.oyun.magaza === "elle" && (
          <button className="baglanti" onClick={cikar}>
            Listeden çıkar
          </button>
        )}
      </footer>
    </section>
  );
}

export default function App() {
  const [sonuc, setSonuc] = useState<OyunlarimSonucu | null>(null);
  const [yukleniyor, setYukleniyor] = useState(true);
  const [hata, setHata] = useState<string | null>(null);
  const [filtre, setFiltre] = useState<FiltreAyari>(FILTRESIZ);
  const [secili, setSecili] = useState<string | null>(null);
  const [yeniSurum, setYeniSurum] = useState<YeniSurum | null>(null);
  useEffect(() => {
    void yeni_surum_var().then(setYeniSurum);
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

  useEffect(() => {
    void yukle(true);
  }, [yukle]);

  const liste = useMemo(() => sirala(filtrele(sonuc?.eslesmeler ?? [], filtre)), [sonuc, filtre]);
  const aktif = liste.find((e) => e.oyun.kimlik === secili) ?? liste[0] ?? null;

  async function linkAc(url: string) {
    try {
      await link_ac(url);
    } catch (h) {
      setHata(hataYazisi(h));
    }
  }
  async function ekle(klasor: string) {
    try {
      const yeni = await elle_oyun_ekle(klasor);
      await yukle(false);
      setSecili(yeni.kimlik);
    } catch (h) {
      setHata(hataYazisi(h));
    }
  }
  async function cikar(kimlik: string) {
    try {
      await elle_oyun_sil(kimlik);
      await yukle(false);
    } catch (h) {
      setHata(hataYazisi(h));
    }
  }

  const yamali = liste.filter((e) => e.kartlar.length > 0).length;

  return (
    <div className="uygulama">
      <header className="ust">
        <h1>Türkçe Yama Rehberi</h1>
        <Filtreler ayar={filtre} degistir={setFiltre} />
        <ElleEkle ekle={ekle} />
      </header>

      {yeniSurum && (
        <div className="hata" role="status">
          {surumBildirimi(yeniSurum)}{" "}
          <button className="baglanti" onClick={() => void linkAc(yeniSurum.indirme_sayfasi)}>İndirme sayfasını aç</button>{" "}
          <button className="baglanti" onClick={() => setYeniSurum(null)}>Kapat</button>
        </div>
      )}

      {hata && (
        <div className="hata" role="alert">
          {hata} <button className="baglanti" onClick={() => setHata(null)}>Kapat</button>
        </div>
      )}

      <main className="ana">
        <nav className="sol" aria-label="Oyunlarım">
          <h2 className="baslik">
            Oyunlarım <span className="soluk">({liste.length}, {yamali} tanesinde yama var)</span>
          </h2>
          {yukleniyor && !sonuc ? (
            <p className="bos">Oyunlar aranıyor…</p>
          ) : (
            <OyunListesi
              eslesmeler={liste}
              seciliKimlik={aktif?.oyun.kimlik ?? null}
              sec={setSecili}
              filtreAcik={filtreAcik(filtre)}
            />
          )}
        </nav>
        <div className="sag">
          {aktif ? (
            <Detay e={aktif} linkAc={linkAc} cikar={() => cikar(aktif.oyun.kimlik)} />
          ) : (
            <p className="bos">Soldan bir oyun seçin.</p>
          )}
        </div>
      </main>

      <DurumCubugu sonuc={sonuc} yukleniyor={yukleniyor} yenile={() => yukle(true, true)} />
    </div>
  );
}
