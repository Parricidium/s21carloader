<p align="center">
  <img src="assets/banner.png" alt="s21carloader">
</p>

<p align="center">
  <a href="README.md">English</a> | <a href="README.fr.md">Français</a> | <b>Türkçe</b>
</p>

<p align="center">
  <b>Vodka</b> ve <b>LarpMoreBetter</b> launcher'ları için eklenti (add-on) araba yükleyici.
</p>

<p align="center">
  <a href="../../releases/download/s21carloader-v1.2/s21carloader-1.2.zip"><img src="assets/btn_download.png" height="44" alt="s21carloader'ı indir"></a>
</p>
<p align="center">
  <a href="#kurulum">Nasıl kurulur</a> &nbsp;·&nbsp;
  <a href="#kullanım">Nasıl kullanılır</a> &nbsp;·&nbsp;
  <a href="#arabalar">Arabalar</a>
</p>

## Arabalar

Her araba için **s21carloader**'ın en son sürümü gerekir: arabanın zip dosyasını, yükleyicide olduğu gibi launcher'ın klasörüne çıkarın.

<table>
  <tr>
    <td width="33%" align="center" valign="top">
      <img src="assets/cars/205evo2_front.jpg" alt="Peugeot 205 Turbo 16 Evo 2"><br>
      <b>Peugeot 205 Turbo 16 Evo 2</b><br>
      <code>205evo2</code><br><br>
      <a href="../../releases/download/205evo2-v1.0/205evo2-1.0.zip"><img src="assets/btn_car_download.png" height="36" alt="205'i indir"></a>
    </td>
    <td width="33%" align="center" valign="top">
      <img src="assets/cars/deltas4_front.jpg" alt="Lancia Delta S4"><br>
      <b>Lancia Delta S4</b><br>
      <code>deltas4</code><br><br>
      <a href="../../releases/download/deltas4-v1.0/deltas4-1.0.zip"><img src="assets/btn_car_download.png" height="36" alt="Delta S4'ü indir"></a>
    </td>
    <td width="33%" align="center" valign="top">
      <img src="assets/cars/golfgti_front.jpg" alt="Volkswagen Golf GTI 1983"><br>
      <b>Volkswagen Golf GTI 1983</b><br>
      <code>golfgti</code><br><br>
      <a href="../../releases/download/golfgti-v1.1/golfgti-1.1.zip"><img src="assets/btn_car_download.png" height="36" alt="Golf'ü indir"></a>
    </td>
  </tr>
</table>

<p align="center"><sub>Trainer'ınızda yazacağınız spawn adı: her arabanın altındaki kod.</sub></p>

<details>
  <summary>Daha fazla görsel</summary>
  <p align="center">
    <img src="assets/cars/205evo2_rear.jpg" width="32%" alt="Peugeot 205 Turbo 16, arkadan">
    <img src="assets/cars/deltas4_rear.jpg" width="32%" alt="Lancia Delta S4, arkadan">
    <img src="assets/cars/golfgti_rear.jpg" width="32%" alt="Volkswagen Golf GTI, arkadan">
  </p>
</details>

---

## Ne yapar?

- Yeni arabaları **eklenti olarak** ekler: orijinal arabaların hepsi yerinde kalır, hiçbir şeyin yerine bir şey konmaz.
- **Oyunun dosyaları asla değiştirilmez.** Arabalar, oyun dosyalarını okurken bellekte eklenir.
- Launcher'ın *Mods* sekmesinde **her araba için bir anahtar** bulunur. Bir arabayı, diğerlerine dokunmadan açıp kapatabilirsiniz.
- **Kendi kendine hazırlanır.** Açılışta `s21build.exe`, etkin arabaları oyunun kendi listeleriyle birleştirir; bu listeler *sizin* oyununuzdan okunur. İşlem, ilk seferde ve etkin arabaları her değiştirdiğinizde yaklaşık 10 saniye sürer. Bunun dışında anında gerçekleşir.
- Yalnızca çevrimdışı / tek oyunculu modda çalışır.

## Gereksinimler

- **Vodka** veya **LarpMoreBetter** launcher'ı.
- Oyunun **1.0.2.1** sürümü; yükleyici bu sürümde hazırlandı ve test edildi. Başka bir sürümde yükleyici dosyalara dokunmaz ve nedenini günlük (log) dosyasına yazar.
- Araçları model adıyla oluşturabilen (spawn) bir trainer, örneğin Menyoo.

## Kurulum

1. [Releases](../../releases) sayfasından **`s21carloader-1.2.zip`** dosyasını indirin.
2. Zip'i launcher'ınızın klasörüne çıkarın; böylece `mods` klasörü, launcher'ın `mods` klasörüyle birleşir:
   ```
   <launcher>\mods\s21carloader.dll
   <launcher>\mods\s21carloader\s21build.exe
   ```
3. Bir veya daha fazla araba indirin (en üstteki [Arabalar](#arabalar) bölümüne bakın) ve aynı şekilde çıkarın:
   ```
   <launcher>\mods\golfgti.dll
   <launcher>\mods\golfgti\...
   ```
4. Oyunu launcher üzerinden başlatın. İlk açılış yaklaşık 10 saniye daha uzun sürer.

**Oyun klasörü.** Yükleyici, oyun klasörünü launcher'ın klasörünün yanında arar: içinde `game_scarlett_master.exe` bulunan, `game` adlı bir klasör. Klasör düzeniniz farklıysa, şu satırı içeren `mods\s21carloader\s21carloader.ini` dosyasını oluşturun:
```
game=D:\oyununuzun\bulundugu\klasor
```

## Kullanım

- **Bir arabayı açmak veya kapatmak için**: launcher'ın *Mods* sekmesinde `<araba>.dll` anahtarını açın ya da kapatın.
- **Bir araba oluşturmak (spawn) için**: trainer'ınızda arabanın spawn adını kullanın ([Arabalar](#arabalar) bölümünde listelenir).
- ⚠️ **Oyunda sahip olduğunuz (satın aldığınız veya garajda park halindeki) bir arabayı kapatmadan önce**, arabayı satarak ya da başka bir şekilde elden çıkararak oyundan kaldırın, ardından oyunu kaydedin. Aksi halde kayıt artık var olmayan bir araba istediği için yükleme siyah ekranda takılır. Düzeltmek için arabayı yeniden açın.

## Günlükler

- `mods\s21carloader\s21carloader.log`: yükleyicinin yaptıkları (önceki çalıştırma `s21carloader_avant.log` adıyla saklanır).
- `mods\s21carloader\s21build_sortie.txt` ve `mods\s21carloader\cache\s21build.log`: son build işlemi.

## Kaldırma

`mods\s21carloader.dll` dosyasını, `mods\s21carloader` klasörünü ve her arabanın `<araba>.dll` dosyasıyla `<araba>` klasörünü silin.

## Araba geliştiriciler için

Bir araba; `<araba>.dll` anahtarından (boş bir DLL) ve `s21car.json` dosyasıyla arabanın dosyalarını içeren bir `<araba>\` klasöründen oluşur. Arabanın dosyaları şunlardır: modeller, veri tabloları (sheets), ortak listelerdeki kendi payı ve isteğe bağlı doku yamaları. Oyunun kendi dosyalarından yola çıkan dosyalar yalnızca değişiklikleri taşır (`S21DIFF1`, `S21PTCH1`). Yükleyici bunları oyuncunun oyunundan yeniden oluşturur; dolayısıyla bir araba paketi oyunun verilerini asla içermez.

## Kaynaktan derleme

Kaynak kod [`src/`](src) klasöründedir:
- `src/loader/`: `s21carloader.dll` ve her arabanın anahtarı, C dilinde. MinGW-w64 GCC ile derleyin:
  - `gcc -O2 -Wall -Wextra -shared -static -o s21carloader.dll s21carloader.c -luser32 -lpsapi`
  - `gcc -O2 -Wall -Wextra -shared -static -s -o <araba>.dll s21car_switch.c`
- `src/builder/`: `s21build.exe`, Rust ile: `cargo build --release --locked`. İçinde, s21carloader'ın ihtiyaç duyduğu değişikliklerle (arşive girdi ekleme) birlikte [vicerpf-core](https://github.com/0x000NULL/vicerpf) 0.2.1 (MIT) kütüphanesinin bir kopyası bulunur.

Kaynak kodda oyun verisi ya da şifreleme anahtarı yoktur: anahtarlar, oyuncunun kendi oyun programından, program çalışırken okunur.

---

Üçüncü taraf bildirimleri: [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
