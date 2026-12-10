# tufm3ctl

[English](README.md)

**ASUS TUF Gaming M3 Gen II** faresini (USB `0b05:1a9b`) Linux'ta yapılandırmak için Rust ile yazılmış bir komut satırı aracı. Fareyle doğrudan `hidraw` üzerinden konuşur; kernel modülü veya arka plan servisi gerekmez.

## Özellikler

- DPI ön ayarları (4 slot, 100–8000, 50'şer adım)
- Polling rate (125 / 250 / 500 / 1000 Hz)
- Tuş yanıt süresi (debounce) ve açı yakalama
- RGB aydınlatma: mod, renk ve parlaklık
- Tuş atama (fare tuşu, klavye tuşu veya devre dışı)
- Fare üzerindeki profiller (3) ve ayarları fare belleğine kaydetme
- Protokol araştırması için ham paket erişimi

## Gereksinimler

- `hidraw` ve `udev` olan bir Linux sistemi
- Derlemek için Rust araç zinciri (edition 2024)

## Kurulum

### Derlenmiş dosya

[Releases](https://github.com/dinler03/tufm3ctl/releases) sayfasından `tufm3ctl-<sürüm>-linux-x86_64.tar.gz` dosyasını indirin. Statik bir dosyadır ve her x86_64 Linux dağıtımında çalışır.

```bash
tar xzf tufm3ctl-*-linux-x86_64.tar.gz
cd tufm3ctl-*-linux-x86_64
sudo ./install.sh        # udev kuralını kurar (bir kez)
./tufm3ctl info
```

### Kaynaktan derleme

```bash
git clone https://github.com/dinler03/tufm3ctl.git
cd tufm3ctl
cargo build --release
sudo ./install.sh
```

`install.sh`, oturum açmış kullanıcıya yalnızca farenin yapılandırma arayüzüne erişim veren bir udev kuralı kurar (klavye ve imleç arayüzlerine dokunmaz). Sonrasında erişim hâlâ reddediliyorsa fareyi çıkarıp tekrar takın.

Çalıştırılabilir dosya: `target/release/tufm3ctl`.

## Kullanım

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

**LED modları:** `static`, `breathing`, `cycle`, `rainbow`, `reactive`, `custom`, `battery`. Parlaklık 0–100 (yüzde).

**Tuşlar:** `left`, `right`, `middle`, `back`, `forward`, `dpi`, `wheel-up`, `wheel-down`.

**Atama hedefleri:** `left`, `right`, `middle`, `back`, `forward`, `dpi-cycle`, `dpi-target`, `wheel-up`, `wheel-down`, `key:<ad>` (harf, rakam, `f1`–`f12`, `enter`, `esc`, `space`, ok tuşları, …), ham HID usage kodu için `key:0xNN` veya `disabled`.

> Emin olmadığınız değerleri kaydetmeyin. Atamalar farenin kendi belleğinde saklanır; yeniden başlatma ve başka bilgisayarlarda da geçerli kalır. Önce `--no-save` ile deneyin, düzeltmek için `buttons reset` kullanın.

## Mimari

```
src/
  proto.rs    Saf protokol katmanı: 64 baytlık paketleri kurar/çözer, değerleri doğrular. I/O yok.
  device.rs   Yapılandırma arayüzünü sysfs üzerinden bulur, hidraw ile paket alışverişi yapar.
  main.rs     İkisini birleştiren clap tabanlı komut satırı arayüzü.
70-asus-tuf-m3-gen2.rules   Yapılandırma arayüzü için udev kuralı (uaccess)
install.sh                  udev kuralını kurar
```

Fare üç USB arayüzü sunar. 0 ve 1 numaralı arayüzler standart klavye ve imleçtir; **2 numaralı arayüz** yapılandırma için kullanılan, üreticiye özgü bir HID arayüzüdür (usage page `0xFF01`, 64 baytlık raporlar, rapor ID yok). `device.rs` bu arayüzü HID ID'si ve USB arayüz numarasıyla eşleştirerek bulur.

Her istek 64 baytlık bir pakettir: little-endian 16 bitlik bir komut ve ardından parametreler. Fare tek bir 64 baytlık paketle yanıt verir; `0xAAFF` kodu hata veya uyku durumunu belirtir. Ayarlama komutları anlık durumu değiştirir; kalıcı hâle getirmek için ayrı bir kaydet komutu gönderilir.

`proto.rs` yan etkisizdir, bu yüzden protokol katmanının tamamı donanım olmadan çalışan birim testleriyle kapsanır.

## Geliştirme

```bash
cargo build
cargo test            # birim testleri, fare gerekmez
cargo test dpi_       # bir alt küme
```

`raw` alt komutu rastgele bir paket gönderip yanıtı yazdırır; belgelenmemiş komutları keşfetmek için kullanışlıdır:

```bash
tufm3ctl raw 12,03,00
```

## Durum

Donanımda doğrulananlar: DPI, polling rate, debounce, açı yakalama, tuş atama ve static/breathing LED modları.
Henüz doğrulanmayanlar: diğer LED modları ve profil geçişi.
Desteklenmeyenler: makrolar.

## Sorumluluk reddi

Bu proje ASUSTeK Computer Inc. ile bağlantılı değildir ve onun tarafından onaylanmamıştır. ASUS, TUF Gaming ve Armoury Crate ilgili sahiplerinin ticari markalarıdır. Kullanım riski size aittir.

## Teşekkür

Cihaz protokolü [libratbag](https://github.com/libratbag/libratbag) projesi tarafından herkese açık olarak belgelenmiştir ve değerli bir kaynak olmuştur.

## Lisans

[GNU Genel Kamu Lisansı v3.0 veya sonrası](LICENSE) (GPL-3.0-or-later) kapsamında lisanslanmıştır. Türkçe özet için [LICENSE.tr.md](LICENSE.tr.md) dosyasına bakın; hukuki olarak geçerli olan İngilizce metindir.

Hazır binary içindeki üçüncü taraf kodların lisansları [THIRD-PARTY-LICENSES.md](THIRD-PARTY-LICENSES.md) dosyasında listelenmiştir.
