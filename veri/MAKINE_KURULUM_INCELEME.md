# Makine Launcher kurulum incelemesi

Tarih: 2026-11-17 · Kaynak: github.com/MakineCeviri/Makine-Launcher (AGPL-3.0, yalnızca web üzerinden okundu; kod kopyalanmadı, hepsi kendi cümlelerimizle özet)

## Özet
- Rakip: tek tıkla kur, yedek al, kaldır, yarım işlemi günlükten kurtar. Bu açıdan planımızla aynı çizgide.
- Onlarda **indirilen paket için SHA-256 yok**; bütünlük şifreli paketin (AES-GCM) kendi etiketine dayanıyor. Bizim SHA-256 + sabit alan adı + zip slip kuralları daha sıkı.
- Bizde eksik ve onlardan alınacak: devam eden indirme, yazılanların diskte varlığını doğrulama, kurulum sonrası "gerçekten değişti mi" ölçümü, yedek meta veri kurtarma, iptalde günlük.
- Onlarda `onar` yok; oyun güncellemesinde Steam "dosyaları doğrula"ya yönlendiriyorlar. Bizim sha256 ile bozulma tespiti daha iyi.
- **Satır numarası yok:** fetch aracı numara vermedi, referanslar dosya + fonksiyon/bölüm adıyla. Bazı dosyaların ortası (özellikle `patch_engine.cpp` sonu) model özeti; "(özet)" ile işaretlendi.

## 1) Paket tanımı, indirme, doğrulama

**Manifest** (`scripts/split_manifest.py`, `core/src/package_catalog/package_catalog.cpp` → `parseIndex`, `enrichPackage`)
- İki katman: hafif `index.json` (oyun adı, güncelleme tarihi, boyut, klasör adı, takma adlar, exe adları) ve oyun başına `packages/{appId}.json` (istek üzerine çekilir).
- Detayda: kurulum tipi (overlay / runtime / replace), ücretsiz/plus katman, varyantlar (sürüm veya platform), kurulum notları, katılımcılar, mağaza kimlikleri, oyun parmak izi (exe adları, anahtar dosyalar) ve **adım listesi** (copy, copyDir, run, delete, installFont, setSteamLanguage, rename…).
- `dataUrl`, `compressedChecksum` alanları betikte boş yer tutucu; index'te hash yok.
- Kurulu kayıt (`package_catalog.hpp` → `InstalledPackageState`): sürüm, oyun yolu, kurulan / eklenen / değiştirilen dosyalar, kurulum anındaki mağaza build'i (`gameStoreVersion`), kurulum tarihi.

**İndirme** (`qml/src/services/installflowservice.cpp` → `doInstall`; `translationdownloader.cpp` → `downloadPackage`, `startHttpRequest`)
- `dataUrl` yalnızca kendi CDN alan adıyla başlıyorsa indirilir; değilse yerel kuruluma düşer. Dış site bağlantıları (`externalUrl`) yalnız https ve tarayıcıda açılır, launcher indirmez.
- Yönlendirme yalnız aynı köken; sertifika sabitleme (TLS pinning) var.
- `{appId}.makine.part` dosyasına yazılır; `Range` ile devam eder; sunucu Range'i yok sayarsa baştan başlar. 1 saatten eski `.part` silinir (CDN'de dosya değişmiş olabilir), 7 günden eskiler açılışta temizlenir.
- Yeniden deneme: 5xx/408/429 ve ağ hataları; diğer 4xx denenmez. 60 sn veri gelmezse iptal. Aynı anda indirme sayısı sınırlı.
- Disk: en az 500 MB; boyut biliniyorsa 3 kat + 200 MB (bizim "boyut × 3" ile aynı).
- Boyut üst sınırı var (`kMaxPackageBytes`, değeri okunmadı).

**Doğrulama** (`translationdownloader.cpp` → `processDownloadedFile`; `core/src/file_integrity/file_integrity.cpp`)
- İndirilen pakette ayrı hash kontrolü yok; tek kapı AES-256-GCM etiketi (paket formatı tar+zstd+AES-GCM, delta için xdelta3). Etiket tutmazsa "bozuk veya kurcalanmış".
- `file_integrity.cpp` SHA-256 hesaplar, `.sha256` yan dosyasıyla sabit zamanlı karşılaştırır; ama okunan dosyalarda indirmeye bağlı değil.
- Katalog senkronu (`manifestsyncservice.cpp`, `docs/adr/0008-manifest-sync-architecture.md`): sürüm meta → fark ≤ 50 ise delta (`?since=N`) → hata/410'da tam katalog → olmazsa ETag'li eski index. Önbellek çevrimdışı çalışır. Sunucudan gelen `appId` yolda kullanılmadan önce `..` desenine karşı denetlenir; bilinmeyen değişiklik tipi tüm delta'yı reddettirir.

## 2) Yedek, geri alma, yarım kurulum

**Kurulum sırası** (`docs/install-flow.md` §6, `dev` dalı): oyun açık mı (`tasklist`) → oyun klasörüne gerçek yazma denemesi → indir (`.part`) → ezilecek dosya varsa yedek → yedek eksikse iptal → kopyala → **yazılanlar diskte mi** (antivirüs karantinası) → `installed_packages.json`'a kaydet.

**Yedek** (`qml/src/services/backupmanager.cpp`)
- Konum: kullanıcı veri klasörü altında `backups\{oyun}\{yedekId}\`; yalnız ezilecek ve oyunda zaten var olan dosyalar. Oyun klasörü kirlenmez (bizimle aynı).
- Meta veri `backups.json` (id, oyun, yol, tarih, boyut, dosya sayısı, mağaza build'i, yama sürümü), atomik yazılır. Bozulursa `reconstructBackupsFromDisk` diski tarayıp yeniden kurar.
- Tek dosya bile yedeklenemezse yedek tümden reddedilir, kurulum durur. Disk: tahmin + 100 MB. İptal desteği var.
- Oyun başına en fazla N yedek tutulur, en eskiler silinir (`cleanupOldBackups`).
- Yedek klasörü boşsa geri yükleme reddedilir, kullanıcıya Steam "dosyaları doğrula" önerilir.

**Geri alma** (`install-flow.md` §7; `patch_engine.cpp` → `restoreBackup`, `rollbackOperations` (özet))
- Yedek varsa geri koy + eklenenleri sil. Yedek yok ve orijinal değişmişse kaldırmayı reddet. Yedek yok ve sadece eklenmişse sil. Geri yükleme başlamıyorsa kaldırma hiç yapılmaz.
- Dosya başına geçici ad (`.makine_restore_tmp`) → boyut kontrolü → rename; tek dosya hatası bütün işlemi hatalı sayar.
- Yeni eklenen dosyalar yedekte yok; kurulu kayıtta `addedFiles` ve program kaynaklı olanlar `_program:` önekiyle tutulur.

**Yarım kalan işlem** (`core/src/crash_recovery/crash_recovery.cpp`; test: `tests/integration/test_operationjournal_recover.cpp`)
- `pending_operation.json`: tür (install / uninstall / backup_create / backup_restore), oyun, yedek yolu, başlangıç zamanı, **değiştirilen dosyaların listesi**. Belirli sayıda dosyada bir diske yazılır, atomik (tmp → rename). Aynı anda tek işlem.
- Kurtarma: yarım `install` → kayıtlı dosyalar silinir; `uninstall` → kalanlar silinip tamamlanır; yarım yedek klasörü silinir; yarım geri yükleme tamamlanır. Sonunda günlük silinir.
- Bu günlüğü açılışta kimin çağırdığı okunan dosyalarda görünmedi (doğrulanamadı).
- `patch_engine.cpp` `apply` hata/iptalde anında yedekten geri alır; geri alma da çökerse "elle geri yükleme gerekli" + yedek yolunu söyler.

**Oyun güncellemesi / onar**
- Kurulum anındaki `gameStoreVersion` kaydediliyor; sonradan karşılaştıran kod okunan dosyalarda yok (muhtemelen `gameservice.*`, okunmadı).
- Kendi "onar" mantığı yok. Yedek geri yüklenemezse Steam doğrulamasına yönlendirir. Parmak izi yalnız oyunu tanımak içindir, güncelleme algılamada kullanılmıyor.

## 3) Özel durumlar

- **Exe'li yama** (`docs/patch-programs.md`): paketi `%TEMP%` altına kopyalar, çalıştırmadan önce klasör dökümü (boyut + değişme zamanı) alır; Job Object içinde çalıştırır ("Durdur" tüm ağacı kapatır); 2 saat zaman aşımı; `.bat` içindeki sabit oyun yolunu ortam değişkeniyle değiştirir; bitince dökümü karşılaştırır, **çıkış kodu 0 ama değişiklik yoksa "kurulmadı" sayar**. Programın kaldırma aracı ve günlükleri saklanır; kaldırma programı yoksa yama hiç kurulmaz. Programın imzası/hash'i **doğrulanmıyor**; tek güvence paketin şifre etiketi. Device Guard engeli ayrı hata olarak sınıflanır. Oyun parmak izi uymazsa çalıştırmadan önce kullanıcıya sorulur ("Yine de kur").
- **Mod yükleyici (BepInEx, MelonLoader):** incelenen dosyalarda geçmiyor; ele alınışı bilinmiyor. Adım türleri ve `installMethod` ile paket içinde komut dizisi olarak çözüyor olabilirler (varsayım).
- **Anti-cheat:** `qml/qml/dialogs/AntiCheatWarningDialog.qml` kurulumdan önce uyarı gösteriyor (içeriği okunmadı).
- **Antivirüs:** `dinput8.dll`, `*.asi`, ScriptHook gibi dosyalar karantinaya girebildiği için yazılanlar kopyadan sonra diskte aranır; eksikse Windows Güvenliği dışlama yönergesi gösterilir.
- **Program Files / yönetici:** launcher bilerek yönetici istemez (yükseltme antivirüs yanlış alarmını artırır). Yazma izni QFileInfo ile değil **gerçek dosya oluşturarak** denenir; yazılamazsa indirmeden önce yönerge verilir. Yükseltme gereken exe'ler için UAC, ön kontrollerden sonra ayrı istenir (README'deki `makine-elevate.exe` kodda doğrulanmadı).
- **Oyun açık mı:** `tasklist` ile exe taranır; motorda ayrıca hedef dosya yazmaya açılamazsa "oyun çalışıyor olabilir", kilitli dosyada gecikmeli yeniden deneme.

## 4) Bizim planda eksik, onlardan alınacak (en çok 5)

1. **Kurulum sonrası "yazılanlar diskte mi" kontrolü** (install-flow §3/§6): antivirüs dosyayı sessizce silebilir; plan 4.4 yalnızca kopyalama hatasını ele alıyor. Kopyadan sonra her dosyanın varlığını + sha256'sını denetle, eksikse otomatik geri al.
2. **Devam eden indirme (`Range`) ve bayat `.part` kuralı** (`translationdownloader.cpp`): plan 3.1'de `.part` var ama devam yok. Büyük zip'te kesintiyi kurtarır; `.part` sha256 adlı olduğundan bayatlama sorunu zaten yok, devamı eklemek yeter. Sunucu Range'i yok sayarsa baştan başla, stall (60 sn veri yok) zaman aşımı ekle.
3. **Yedek meta verisi bozulursa diskten yeniden kurma** (`reconstructBackupsFromDisk`): planda `kurulum.json` yedek klasörünün içinde değilse tek bozuk dosya geri almayı kilitler. `kurulum.json` her yedek klasörüne yazılsın, `kurulumlar.json` bozulursa buradan yeniden üretilsin.
4. **Günlüğe kurulum sırasında dosya dosya ilerleme yazma** (`crash_recovery.cpp`: `modifiedFiles`): planımız yalnızca `basladi`/`tamam` tutuyor ve yedeğe dayanıyor; çalışır, ama geri alırken "hangi dosya yazıldı" bilinmediği için yeni dosyaların silinmesi tahmine kalır. Kopyalanan dosyaları `kurulum.json`'a kopya öncesi/sonrası işaretle (periyodik flush). Ayrıca kaldırmada `kurulum.json` yoksa "kayıt yok + orijinal değişmiş = kaldırmayı reddet" kuralını ekle (install-flow §7).
5. **Yedek alınamazsa kurulum durur + boş yedekte açık mesaj** ve **yedek dizini başka sürücüdeyse ayrı disk kontrolü** (onlarda da eksik, "kusur" olarak not): plan 3.1/1'deki "boyut × 3" yalnız bir sürücüyü sayıyor; `veri` klasörü ve oyun klasörü farklı sürücüdeyse ikisini ayrı hesapla.

Not: "kurulumdan sonra klasör gerçekten değişti mi" ölçümü (exe'li yamalar için) v1'de gerekmez; `exe` türünü açtığımızda alınmalı.

## 5) Bizim planın onlardan daha iyi olduğu noktalar

- **SHA-256 katalogda, indirmeden sonra zorunlu** (plan 2.1, 3.1/3). Onlarda indirilen pakette ayrı hash yok; dosyanın doğruluğu şifre etiketine ve kendi CDN'lerine güveniyor.
- **Zip slip, Windows adları (`CON`, `:` akışı), symlink/junction, zip bombası sınırları** (plan 4.2). İncelenen dosyalarda çıkarma kodu görünmedi; yalnız `isPathSafe` çağrıları ve "path traversal" günlüğü var; `validation.hpp` okunmadı, kapsamı doğrulanamadı.
- **Alan adı listesi programa gömülü, katalog genişletemez** (plan 4.1) ve yönlendirmede her adımda alan adı denetimi. Onlarda yönlendirme yalnız aynı köken; ikisi de iyi, bizimki katalogdan bağımsız.
- **Zip içeriğini dosya dosya önceden planlama, hiçbir şey yazmadan reddetme** (plan 4.2/3.1-4).
- **Oyun güncellemesi sonrası bozulma tespiti** (plan 3.4): kurulan dosyaların sha256'sı karşılaştırılıp `kurulu_bozulmus`, "yeniden kur"da eski yedek atılıp yenisi alınıyor. Onlarda güncelleme sonrası yedeği geçersiz sayan kural ve onar yok.
- **Yedeği kopyalamadan önce yalnızca kayıttaki sha256 aynıysa yeni dosyayı silme** (plan 3.2): kullanıcının sonradan değiştirdiği dosyaya dokunulmaz.
- **Arayüzden yol/adres/sha256 alınmaması** (plan 4.5).
- **Tek yama kuralı** (aynı oyuna iki yama üst üste kurulmaz) ve açık v1 kapsamı (yalnızca zip; exe ve mod yükleyici yalnız link). Onlarda exe çalıştırma 2 saat zaman aşımlı ve programın kendisi doğrulanmıyor; bu bizim için en büyük güvenlik riski olurdu.
- **Zip'in tek bir `.dll/.exe` içermesine katalogda açık izin şartı** (plan 4.2 `izinli_uzantilar`).

## Kusurlar (onlarda gözlenen, bizde tekrarlamayalım)
- `verifyIntegrity` yedek dosyası eksikse uyarıp geçiyor, yanlış "doğru" çıkabiliyor (özet).
- `Modify` işleminde son rename/copy hatası denetlenmiyor (özet).
- İndirilen paket önbelleği sınırsız büyüyor (install-flow §5). Bizde kurulum başarılıysa zip siliniyor; doğru.
- Yama-kaynağı güncellenince (`pakette hedef sürüm bilgisi yok`) ScriptHook/ASI yamalarının bozulduğunu bilmiyorlar (install-flow §5). Bizde `build_id` + sha256 var.

## Okunamayanlar
`validation.hpp`, `localpackagemanager.cpp`, `gameservice.*`, `operationjournal.h`, `networksecurity.h`, `cdnconfig.h`, `detailfetcher.*`, `runstage.h`, `changescan.h`, `gameprint.h`. Güncelleme algılama ve `makine-elevate` ile ilgili çıkarımlar bu yüzden eksik. Rakibin kapalı kaynaklı programlarına (örn. Anonymous) bakılmadı.
