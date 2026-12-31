# tufm3ctl

[English](README.md)

**ASUS TUF Gaming M3 Gen II** faresini (USB `0b05:1a9b`) Linux'ta grafik arayüzden veya komut satırından ayarlayın. Rust ile yazılmıştır. Fareyle doğrudan `hidraw` üzerinden konuşur; kernel modülü veya arka plan servisi gerekmez.

<a href="https://github.com/dinler03/tufm3ctl/releases/latest/download/tufm3ctl-linux-x86_64.tar.gz"><img src="docs/download-tr.svg" alt="Linux için indir" width="300" height="56"></a>

x86_64. İndirdikten sonra çalıştırılacak üç komut için [Kurulum](#kurulum) bölümüne bakın.

## Ekran görüntüleri

![Aydınlatma sayfası](docs/screenshots/tr-lighting.png)

![Tuş atama sayfası](docs/screenshots/tr-buttons.png)

![Performans sayfası](docs/screenshots/tr-performance.png)

## Özellikler

- DPI kademeleri (4 adet, 100–8000, 50'şer adım)
- Yoklama hızı (125 / 250 / 500 / 1000 Hz)
- Tıklama tepki süresi (debounce) ve açı yakalama
- RGB aydınlatma: efekt, renk ve parlaklık, ekranda önizlemeli
- Tuş atama: fare işlevi, klavye tuşu veya devre dışı
- Fare üzerindeki profiller (3) ve ayarları fare belleğine kaydetme
- İngilizce ve Türkçe grafik arayüz
- Komut satırı aracı (protokol araştırması için ham paket erişimi dahil)

## Gereksinimler

- `hidraw` ve `udev` olan x86_64 Linux
- Grafik arayüz: glibc 2.35 veya üstü (Ubuntu 22.04 ve sonrası ya da benzeri), OpenGL ve Wayland veya X11 masaüstü
- Komut satırı aracı: ek gereksinimi yoktur (statik derlenmiştir)

## Kurulum

### Hazır paket

[Son sürümü indirin](https://github.com/dinler03/tufm3ctl/releases/latest/download/tufm3ctl-linux-x86_64.tar.gz), ardından:

```bash
tar xzf tufm3ctl-linux-x86_64.tar.gz
cd tufm3ctl-*-linux-x86_64
sudo ./install.sh
```

Bu komut udev kuralını, iki programı (`/usr/local/bin` altına) ve uygulama menüsündeki **TUF M3 Gen II** girdisini kurar. Kaldırmak için `sudo ./install.sh --uninstall` çalıştırın.

udev kuralı, oturum açmış kullanıcıya yalnızca farenin yapılandırma arayüzüne erişim verir; klavye ve imleç arayüzlerine dokunmaz. Sonrasında erişim hâlâ reddediliyorsa fareyi çıkarıp tekrar takın.

### Kaynaktan derleme

Güncel kararlı bir Rust araç zinciri gerekir.

```bash
git clone https://github.com/dinler03/tufm3ctl.git
cd tufm3ctl
cargo build --release --workspace
sudo ./install.sh
```

## Grafik arayüz

Uygulama menüsünden **TUF M3 Gen II**'yi açın veya `tufm3ctl-gui` çalıştırın.

- Bir tuşun işlevini değiştirmek için fare çiziminde o tuşa tıklayın.
- Değişiklikler yalnızca **Uygula** (veya Ctrl+S) ile gönderilir.
- **Fişten çekince kalsın** seçeneği ayarları farenin kendi belleğine kaydeder.
- En az bir tuşun sol tık olarak kalması gerekir.

Arayüz sistem dilinizi kullanır (Türkçe veya İngilizce); sağ üstten değiştirebilirsiniz. Profiller arayüzde 1–3, komut satırında 0–2 olarak numaralanır.

## Komut satırı

```bash
tufm3ctl info                                   # tüm mevcut ayarları göster
tufm3ctl dpi 2 1200                             # slot 1-4, 100-8000, 50'nin katı
tufm3ctl rate 1000                              # 125 | 250 | 500 | 1000
tufm3ctl debounce 8                             # 4-32 ms, 4'ün katı
tufm3ctl snapping on                            # on | off
tufm3ctl led --mode static --color ff0000 --brightness 80
tufm3ctl buttons                                # mevcut atamaları göster
tufm3ctl buttons set back key:a                 # klavye tuşu ata
tufm3ctl buttons set forward disabled
tufm3ctl buttons reset                          # varsayılan atamalara dön
tufm3ctl profile 1                              # profili göster veya değiştir (0-2)
tufm3ctl save                                   # ayarları fareye kaydet
```

Varsayılan olarak her değişiklik fare belleğine de kaydedilir. Değişikliği geçici uygulamak için `--no-save` kullanın.

**LED modları:** `static`, `breathing`, `cycle`, `reactive`. Parlaklık 0–100 (yüzde).

**Tuşlar:** `left`, `right`, `middle`, `back`, `forward`, `dpi`, `wheel-up`, `wheel-down`.

**Atama hedefleri:** `left`, `right`, `middle`, `back`, `forward`, `dpi-cycle`, `dpi-target`, `wheel-up`, `wheel-down`, `key:<ad>` (harf, rakam, `f1`–`f12`, `enter`, `esc`, `space`, ok tuşları, …), ham HID usage kodu için `key:0xNN` veya `disabled`.

> Emin olmadığınız değerleri kaydetmeyin. Atamalar farenin kendi belleğinde saklanır; yeniden başlatma ve başka bilgisayarlarda da geçerli kalır. Önce `--no-save` ile deneyin, düzeltmek için `buttons reset` kullanın.

## Mimari

```
src/
  proto.rs    Saf protokol katmanı: 64 baytlık paketleri kurar/çözer, değerleri doğrular. I/O yok.
  device.rs   Yapılandırma arayüzünü sysfs üzerinden bulur, hidraw ile paket alışverişi yapar.
  config.rs   Bir profilin tamamını okur, yalnızca değişenleri geri yazar.
  lib.rs      İki programın paylaştığı kütüphane.
  main.rs     Komut satırı arayüzü (clap).
gui/          Grafik arayüz (egui); komut satırı aracı küçük kalsın diye ayrı bir paket.
packaging/    Uygulama menüsü girdisi ve simgesi.
70-asus-tuf-m3-gen2.rules   Yapılandırma arayüzü için udev kuralı (uaccess)
install.sh                  kuralı, programları ve menü girdisini kurar
```

Fare üç USB arayüzü sunar. 0 ve 1 numaralı arayüzler standart klavye ve imleçtir; **2 numaralı arayüz** yapılandırma için kullanılan, üreticiye özgü bir HID arayüzüdür (usage page `0xFF01`, 64 baytlık raporlar, rapor ID yok). `device.rs` bu arayüzü HID ID'si ve USB arayüz numarasıyla eşleştirerek bulur.

Her istek 64 baytlık bir pakettir: little-endian 16 bitlik bir komut ve ardından parametreler. Fare tek bir 64 baytlık paketle yanıt verir; `0xAAFF` kodu hata veya uyku durumunu belirtir. Ayarlama komutları anlık durumu değiştirir; kalıcı hâle getirmek için ayrı bir kaydet komutu gönderilir.

`proto.rs` yan etkisizdir, `config.rs` içindeki değişiklik planlaması da saftır; ikisi de donanım olmadan çalışan birim testleriyle kapsanır.

## Geliştirme

```bash
cargo build --workspace
cargo test --workspace   # birim testleri, fare gerekmez
cargo run -p tufm3ctl-gui
cargo test dpi_       # bir alt küme
```

`raw` alt komutu rastgele bir paket gönderip yanıtı yazdırır; belgelenmemiş komutları keşfetmek için kullanışlıdır:

```bash
tufm3ctl raw 12,03,00
```

## Durum

Donanımda doğrulananlar: DPI, yoklama hızı, debounce, açı yakalama, tuş atama, dört aydınlatma efektinin tamamı ve profil geçişi.
Desteklenmeyenler: makrolar. Fare, protokoldeki gökkuşağı, özel ve pil efektleriyle sağ yan geri/ileri işlevlerine de yanıt vermediği için bunlar sunulmaz.

Sürümler arasındaki değişiklikler için [CHANGELOG.md](CHANGELOG.md) dosyasına bakın.

## Sorumluluk reddi

Bu proje ASUSTeK Computer Inc. ile bağlantılı değildir ve onun tarafından onaylanmamıştır. ASUS, TUF Gaming ve Armoury Crate ilgili sahiplerinin ticari markalarıdır. Kullanım riski size aittir.

## Teşekkür

Cihaz protokolü [libratbag](https://github.com/libratbag/libratbag) projesi tarafından herkese açık olarak belgelenmiştir ve değerli bir kaynak olmuştur.

## Lisans

[GNU Genel Kamu Lisansı v3.0 veya sonrası](LICENSE) (GPL-3.0-or-later) kapsamında lisanslanmıştır. Türkçe özet için [LICENSE.tr.md](LICENSE.tr.md) dosyasına bakın; hukuki olarak geçerli olan İngilizce metindir.

Hazır programlardaki üçüncü taraf kod ve yazı tiplerinin lisansları [THIRD-PARTY-LICENSES.md](THIRD-PARTY-LICENSES.md) dosyasında listelenmiştir.
