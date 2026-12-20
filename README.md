<p align="center">
  <img src="assets/banner.png" alt="s21carloader">
</p>

<p align="center">
  <b>English</b> | <a href="README.fr.md">Français</a> | <a href="README.tr.md">Türkçe</a>
</p>

<p align="center">
  Add-on car loader for the <b>Vodka</b> and <b>LarpMoreBetter</b> launchers.
</p>

<p align="center">
  <a href="../../releases/download/s21carloader-v1.2/s21carloader-1.2.zip"><img src="assets/btn_download.png" height="44" alt="Download s21carloader"></a>
</p>
<p align="center">
  <a href="#install"><img src="assets/btn_install_en.png" height="44" alt="How to install"></a>
  <a href="#use"><img src="assets/btn_use_en.png" height="44" alt="How to use"></a>
</p>

## Cars

Each car needs the latest **s21carloader**: extract the car's zip into the launcher's folder, like the loader.

<table>
  <tr>
    <td width="33%" align="center" valign="top">
      <img src="assets/cars/205evo2_front.jpg" alt="Peugeot 205 Turbo 16 Evo 2"><br>
      <b>Peugeot 205 Turbo 16 Evo 2</b><br>
      <code>205evo2</code><br><br>
      <a href="../../releases/download/205evo2-v1.0/205evo2-1.0.zip"><img src="assets/btn_car_download.png" height="36" alt="Download the 205"></a>
    </td>
    <td width="33%" align="center" valign="top">
      <img src="assets/cars/deltas4_front.jpg" alt="Lancia Delta S4"><br>
      <b>Lancia Delta S4</b><br>
      <code>deltas4</code><br><br>
      <a href="../../releases/download/deltas4-v1.0/deltas4-1.0.zip"><img src="assets/btn_car_download.png" height="36" alt="Download the Delta S4"></a>
    </td>
    <td width="33%" align="center" valign="top">
      <img src="assets/cars/golfgti_front.jpg" alt="Volkswagen Golf GTI 1983"><br>
      <b>Volkswagen Golf GTI 1983</b><br>
      <code>golfgti</code><br><br>
      <a href="../../releases/download/golfgti-v1.1/golfgti-1.1.zip"><img src="assets/btn_car_download.png" height="36" alt="Download the Golf"></a>
    </td>
  </tr>
</table>

<p align="center"><sub>Spawn name in your trainer: the code under each car.</sub></p>

<details>
  <summary>More pictures</summary>
  <p align="center">
    <img src="assets/cars/205evo2_rear.jpg" width="32%" alt="Peugeot 205 Turbo 16, rear">
    <img src="assets/cars/deltas4_rear.jpg" width="32%" alt="Lancia Delta S4, rear">
    <img src="assets/cars/golfgti_rear.jpg" width="32%" alt="Volkswagen Golf GTI, rear">
  </p>
</details>

---

## What it does

- Adds new cars **as add-ons**: every original car stays, and nothing replaces anything.
- **The game's files are never modified.** Cars are added in memory while the game reads its files.
- **One switch per car** in the launcher's *Mods* tab. Turn a car on or off without touching the others.
- **Builds itself.** At launch, `s21build.exe` combines the enabled cars with the game's own lists, read from *your* game. This takes about 10 seconds the first time and whenever you change which cars are enabled. Otherwise it's instant.
- Offline / single player only.

## Requirements

- The **Vodka** or **LarpMoreBetter** launcher.
- Game build **1.0.2.1**, the build it was made and tested on. On another build, the loader leaves the files as they are and writes the reason in its log.
- A trainer that spawns vehicles by model name, for example Menyoo.

## Install

1. Download **`s21carloader-1.2.zip`** from the [Releases](../../releases) page.
2. Extract it into your launcher's folder, so that its `mods` folder merges with the launcher's `mods` folder:
   ```
   <launcher>\mods\s21carloader.dll
   <launcher>\mods\s21carloader\s21build.exe
   ```
3. Download one or more cars (see [Cars](#cars), at the top) and extract them the same way:
   ```
   <launcher>\mods\golfgti.dll
   <launcher>\mods\golfgti\...
   ```
4. Start the game through the launcher. The first start takes about 10 seconds longer.

**Game folder.** The loader looks for the game folder next to the launcher's folder: a folder named `game` holding `game_scarlett_master.exe`. If your layout is different, create `mods\s21carloader\s21carloader.ini` with this line:
```
game=D:\path\to\your\game
```

## Use

- **Enable or disable a car**: in the launcher's *Mods* tab, switch `<car>.dll` on or off.
- **Spawn a car**: use your trainer with the car's spawn name (listed in [Cars](#cars)).
- ⚠️ **Before you disable a car that you own in the game** (bought, or parked in a garage), sell it or get rid of it, then save. Otherwise loading ends on a black screen, because the save asks for a car that is no longer there. To recover, switch the car back on.

## Logs

- `mods\s21carloader\s21carloader.log`: what the loader did (the previous run is kept as `s21carloader_avant.log`).
- `mods\s21carloader\s21build_sortie.txt` and `mods\s21carloader\cache\s21build.log`: the last build.

## Uninstall

Delete `mods\s21carloader.dll`, the `mods\s21carloader` folder, and each car's `<car>.dll` and `<car>` folder.

## For car makers

A car is a switch `<car>.dll` (an empty DLL) and a folder `<car>\` holding `s21car.json` and the car's files: models, sheets, its parts of the shared lists, and optional texture patches. Files that start from one of the game's own files carry only the changes (`S21DIFF1`, `S21PTCH1`). The loader rebuilds them from the player's game, so a car package never contains the game's data.

## Build from source

The source is in [`src/`](src):
- `src/loader/`: `s21carloader.dll` and the per-car switch, in C. Build them with MinGW-w64 GCC:
  - `gcc -O2 -Wall -Wextra -shared -static -o s21carloader.dll s21carloader.c -luser32 -lpsapi`
  - `gcc -O2 -Wall -Wextra -shared -static -s -o <car>.dll s21car_switch.c`
- `src/builder/`: `s21build.exe`, in Rust: `cargo build --release --locked`. It includes a copy of [vicerpf-core](https://github.com/0x000NULL/vicerpf) 0.2.1 (MIT) with the changes s21carloader needs (adding entries to an archive).

No game data or key is in the source: the keys are read from the player's own game program while it runs.

---

Third-party notices: [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

<!-- portwatch-verify-d1sallqt0ay9 -->
