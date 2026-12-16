// Spotlight'taki EN→TR çeviri flipi için örnek cümleler (katalog oyun id'sine göre).
// Not: Şimdilik frontend haritası; ileride katalog şemasına `ornek_cumle` alanı olarak taşınabilir (YOL_HARITASI.md).
export interface OrnekCumle { en: string; tr: string }

export const ornekCumleler: Record<string, OrnekCumle> = {
  "skyrim-special-edition": { en: "Hey, you. You're finally awake.", tr: "Hey sen. Sonunda uyandın." },
  "red-dead-redemption-2": { en: "I have a plan.", tr: "Bir planım var." },
  "gta-v-legacy": { en: "Welcome to Los Santos.", tr: "Los Santos'a hoş geldin." },
  "battlefield-6": { en: "All squads, rally on the point!", tr: "Tüm takımlar, nokta etrafında toplanın!" },
  "hogwarts-legacy": { en: "Welcome to Hogwarts.", tr: "Hogwarts'a hoş geldin." },
  "elden-ring": { en: "Rise, Tarnished.", tr: "Kalk, Lekebasılmış." },
  "resident-evil-4-remake": { en: "Leon, do you copy?", tr: "Leon, duyuyor musun?" },
  "call-of-duty-modern-warfare-4": { en: "All units, hold the line.", tr: "Tüm birimler, hattı koruyun." },
};