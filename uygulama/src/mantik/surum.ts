import type { YeniSurum } from "../api/komutlar";

/** Bildirim yazısı; yeni sürüm yoksa null (hiçbir şey gösterilmez). */
export function surumBildirimi(y: YeniSurum | null): string | null {
  return y ? `Yeni sürüm var: ${y.surum}` : null;
}
