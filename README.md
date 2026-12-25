# Neverours Tweaker

Windows için **Rust** ve **eframe / egui** ile geliştirilmiş, güvenli, geri alınabilir sistem optimizasyon ve uygulama kurulum aracı.

> **Sürüm:** `v1.0` • **Platform:** Windows • **Dil Desteği:** Türkçe / English

---

## Özellikler

### Dashboard
- Sistem özeti: CPU (çekirdek/iş parçacığı), GPU ve VRAM, RAM (toplam/boş/MHz), işletim sistemi ve build, anakart, BIOS, disk (C: ve SSD algılama), monitör sayısı ve yenileme hızı (Hz), çalışma süresi (uptime) ve pil algılama.
- Anlık donanım izleme istatistikleri.

### Tweaks (79 Geri Alınabilir Ayar)
4 farklı kategori altında kayıt defteri (Registry) ve servis düzenlemeleri:
- **Performans / FPS** (Game DVR, Game Mode, HAGS, ağ kısıtlaması, güç planı, giriş/menü gecikmeleri, FTH, NTFS vb.)
- **Gizlilik** (Telemetri, reklam kimliği, etkinlik geçmişi, Bing web araması, konum, CEIP, hata raporlama, pano/ayar bulut eşitlemesi, Recall/AI vb.)
- **Arayüz** (Görev çubuğu ve pencere animasyonları vb.)
- **Servisler** (Gereksiz arka plan servislerinin yapılandırılması)

Hazır profiller (**Presets**):
- `Gamer`
- `Privacy`
- `Minimal`

Yapılan değişiklikler uygulama içinden geri alınabilir (**Undo**).

### Installer (Toplu Uygulama Kurulumu)
`winget` kullanarak sessiz modda kurulum yapar ve zaten yüklü olan uygulamaları otomatik olarak atlar:
- **Tarayıcılar:** Google Chrome, Brave, Mozilla Firefox, Opera, Vivaldi
- **Temel Araçlar:** 7-Zip, Everything, SumatraPDF, Notepad++, IrfanView
- **Medya & Kayıt:** ScreenToGif, ShareX, VLC Media Player
- **Geliştirici:** Git, VS Code, .NET Desktop Runtime 8, PowerToys

### Ayarlar ve Çalıştırma Ekranı
- **Dil:** Türkçe (`TR`) / English (`EN`)
- **Tema:** Koyu / Açık mod ve 5 farklı vurgu rengi
- **Canlı Log Ekranı:** Zaman damgalı işlem günlüğü (2.000 satıra kadar) ve gerektiğinde yeniden başlatma bildirimi
- Şeffaf, çerçevesiz açılış ekranı (**Splash Screen**)

---

## Gereksinimler

- Windows 10 / 11
- **Yönetici (Administrator) yetkisi** — uygulama yönetici olarak başlatılmazsa otomatik olarak UAC yükseltme ister.
- Uygulama kurulum sekmesi için **`winget`** (Windows Package Manager)
- Kaynak koddan derlemek için **Rust** (stable toolchain)

---

## Kullanım

### Grafik Arayüz (GUI)
Depodaki [NeveroursTweaker.exe](NeveroursTweaker.exe) dosyasını veya derlediğiniz çıktıyı çalıştırın.

### Komut Satırı (Headless Mod)
Arayüz açmadan doğrudan bir hazır profil uygulamak için:

```powershell
.\NeveroursTweaker.exe --apply-preset gamer
.\NeveroursTweaker.exe --apply-preset privacy
.\NeveroursTweaker.exe --apply-preset minimal
```

---

## Kaynak Koddan Derleme

```powershell
git clone https://github.com/batw7/Tweaker.git
cd Tweaker
cargo build --release
```

Release profili `strip = true`, `lto = true` ve `codegen-units = 1` ile yapılandırılmıştır. Derlenen çalıştırılabilir dosya `target\release\neverours-tweaker.exe` konumunda oluşturulur.

---

## Proje Yapısı

```text
src/
├── main.rs            # Giriş noktası, UAC kontrolü, CLI parametreleri, pencere ayarları
├── app.rs             # Ana GUI uygulaması, sekmeler, tema ve dil metinleri
├── dashboard.rs       # Sistem bilgisi toplama (CIM/PowerShell)
├── live.rs            # Canlı sistem istatistikleri
├── tweaks.rs          # 79 tweak tanımı, preset'ler, uygulama ve geri alma mantığı
├── tweak_programs.rs  # Yardımcı tweak program tanımları
├── installer.rs       # winget tabanlı sessiz uygulama kurulum yöneticisi
├── splash.rs          # Açılış ekranı
├── state.rs           # Çalıştırma durumu, ilerleme ve log yönetimi
└── util.rs            # Gizli süreç çalıştırma, PowerShell, UAC ve yeniden başlatma yardımcıları
```

---

## Uyarı

Bu araç Windows kayıt defteri (Registry) ve sistem servislerinde değişiklik yapar. Her ne kadar ayarlar geri alınabilir şekilde tasarlanmış olsa da, büyük değişikliklerden önce bir **Sistem Geri Yükleme Noktası** oluşturmanız önerilir.
