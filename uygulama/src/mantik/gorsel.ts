// Steam görselleri. Tarayıcının (WebView2) kendi HTTP önbelleği kullanılır: Steam CDN
// görselleri uzun süreli önbellek başlığıyla geldiği için, bir kez görülen kapaklar
// internet yokken de çıkar. Ayrı bir disk önbelleği yazılmadı (bilerek basit tutuldu).
export const STEAM_CDN = "https://cdn.cloudflare.steamstatic.com";
export type GorselDosya = "library_600x900.jpg" | "library_hero.jpg" | "logo.png" | "header.jpg";
export const steamGorsel = (appid: number, dosya: GorselDosya) => `${STEAM_CDN}/steam/apps/${appid}/${dosya}`;
