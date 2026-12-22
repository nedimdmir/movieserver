# MovieServer

Ev ağında çalışan, **tek dosyalı (single binary)**, **Rust** ile yazılmış, **Netflix tarzı** ve **güvenlik odaklı** ev medya sunucusu. Windows, Linux ve macOS'ta ek kurulum olmadan çalışır; TV, telefon, tablet ve diğer bilgisayarlardan yalnızca tarayıcı ile yerel IP üzerinden erişilir.

## Öne Çıkan Özellikler

- **Tek Dosya, Yüksek Performans:** Saf Rust + Axum + Tokio. Düşük RAM/CPU kullanımı, sıfır veritabanı kurulumu.
- **Netflix Tarzı & Smart TV Uyumlu Arayüz:** Ana sayfa vitrini, kategoriler, anlık arama, ok tuşları / TV kumandası (D-Pad) odak navigasyonu.
- **Akıllı Kütüphane Tarama:** `media/` klasörüne attığınız dosyaları otomatik sınıflandırır (`S01E02` / `1x02` dizi tanıma, yıl ve sürüm etiketi temizleme).
- **Aynı Anda Birden Fazla Cihaz:** HTTP Range (`206 Partial Content`) desteğiyle hızlı ileri/geri sarma ve paralel yayın.
- **Opsiyonel FFmpeg Desteği:** Sistemde `ffmpeg` kuruluysa MKV/AVI/MOV/TS dosyalarını otomatik transmux/transcode eder ve eksik kapak resimlerini üretir.
- **Türkçe Altyazı Desteği:** `.srt` ve `.vtt` dosyalarını otomatik algılar, Windows-1254 (Türkçe ANSI) ve UTF-8 kodlamalarını destekler, `<script>` gibi zararlı etiketleri temizler.
- **Çoklu Profil & İzlemeye Devam Et:** Evdeki her cihaz/kişi için ayrı profil ve kaldığı yerden devam etme.
- **Derinlemesine Savunma (Güvenlik):** Yalnızca LAN IP kabulü, salt-okunur sunum, uzantı + sihirli bayt doğrulaması, sıkı CSP, symlink/path traversal engeli, opsiyonel ev içi PIN ve SHA-256 doğrulama.

Ağ/bilgisayar izolasyonu ve virüs korumasının sınırları hakkında **mutlaka** [SECURITY.md](SECURITY.md) dosyasını okuyun.

## Hızlı Başlangıç

1. Release sayfasından işletim sisteminize uygun tek dosyayı indirin (veya kaynak koddan derleyin).
2. Aynı dizinde `media` klasörü oluşturup içeriklerinizi bırakın:
   ```text
   media/
     Filmler/
       Inception.2010.mp4
       Inception.2010.tr.srt
       Inception.2010.jpg
     Diziler/
       Dark/
         Dark.S01E01.mp4
         Dark.S01E01.tr.srt
         poster.jpg
     Videolar/
       Tatil.2025.mp4
   ```
3. Çalıştırın:
   ```bash
   ./movieserver
   # Windows: .\movieserver.exe
   # PIN ile: ./movieserver --pin 1234 --media-dir D:\Filmler --port 8080
   ```
4. Ekranda yazan `http://<YEREL_IP>:8080` adresini Smart TV, telefon veya diğer bilgisayarın tarayıcısına yazın.

## Komut Satırı Seçenekleri

| Seçenek | Varsayılan | Açıklama |
|---|---|---|
| `--host <IP>` | `0.0.0.0` | Dinlenecek ağ adresi |
| `--port <PORT>` | `8080` | Sunucu portu |
| `--media-dir <YOL>` | `./media` | Film/dizi/video klasörü |
| `--data-dir <YOL>` | `./.movieserver-data` | Profil/izleme durumu ve küçük resim klasörü |
| `--pin <PIN>` | Kapalı | İsteğe bağlı ev içi giriş PIN'i (4-32 karakter) |
| `--max-transcodes <N>` | `2` | Eş zamanlı FFmpeg dönüşüm limiti |
| `--max-connections <N>` | `64` | Eş zamanlı maksimum bağlantı |
| `--rescan-secs <SN>` | `300` | Otomatik klasör tarama aralığı |
| `--allow-non-lan` | Kapalı | Yerel ağ dışı IP'lere izin ver (önerilmez) |
| `--print-firewall-rules` | — | Windows/Linux/macOS güvenlik duvarı kurallarını yazdır |
| `-V, --version` | — | Sürüm ve çalışan binary SHA-256 özetini yazdır |

## Kaynak Koddan Derleme

```bash
cargo build --release
```

Çıktı tek dosya olarak `target/release/movieserver` (`movieserver.exe`) konumunda oluşur.

## Hazır İkili Dosyalar (Windows / Linux / macOS)

GitHub deposuna `v*` etiketi (`git tag v0.1.0 && git push --tags`) gönderildiğinde GitHub Actions otomatik olarak şu dosyaları üretir:

- `movieserver-windows-x86_64.exe`
- `movieserver-linux-x86_64`
- `movieserver-macos-arm64`
- `movieserver-macos-x86_64`
- `SHA256SUMS.txt`

## Docker (İzole Çalıştırma)

```bash
docker build -t movieserver .
docker run -d --name movieserver \
  --read-only \
  --cap-drop ALL \
  --security-opt no-new-privileges \
  -p 8080:8080 \
  -v /path/to/media:/media:ro \
  -v /path/to/data:/data \
  movieserver
```
