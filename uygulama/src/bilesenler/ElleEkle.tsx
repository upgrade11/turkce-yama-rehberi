import { open } from "@tauri-apps/plugin-dialog";

interface Props {
  ekle: (klasor: string) => Promise<void>;
}

export default function ElleEkle({ ekle }: Props) {
  async function tikla() {
    const secim = await open({ directory: true, multiple: false, title: "Oyunun klasörünü seçin" });
    if (typeof secim === "string") await ekle(secim);
  }
  return (
    <button className="dugme" onClick={tikla}>
      Klasörden elle ekle
    </button>
  );
}
