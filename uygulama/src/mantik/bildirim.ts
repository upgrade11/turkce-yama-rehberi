const DEPO = "https://github.com/upgrade11/turkce-yama-rehberi";

/** GitHub Issues'a önceden doldurulmuş bildirim bağlantısı üretir. Hesap/giriş gerekmez. */
export function bildirimBaglantisi(oyunAdi: string, ekipler: string[]): string {
  const baslik = `[Katalog] ${oyunAdi}`;
  const satirlar: string[] = [
    `**Oyun:** ${oyunAdi}`,
    "",
  ];
  if (ekipler.length > 0) {
    satirlar.push(`**Listedeki ekipler:** ${ekipler.join(", ")}`, "");
  }
  satirlar.push(
    "**Ne bildiriyorsun?**",
    "- [ ] Yama eksik — bu oyunda başka bir yama var ama listede yok",
    "- [ ] Yama yanlış/bozuk — kurulum çalışmıyor, çeviri hatalı vb.",
    "- [ ] Bilgi güncel değil — sürüm, tarih veya fiyat yanlış",
    "",
    "**Açıklama:**",
    "",
    "<!-- Buraya detayları yazın -->",
  );
  const govde = satirlar.join("\n");
  return `${DEPO}/issues/new?title=${encodeURIComponent(baslik)}&body=${encodeURIComponent(govde)}`;
}