<p align="center">
  <img src="assets/banner.png" alt="s21carloader">
</p>

<p align="center">
  Add-on car loader for the <b>Vodka</b> and <b>LarpMoreBetter</b> launchers.<br>
  Chargeur de voitures add-on pour les launchers <b>Vodka</b> et <b>LarpMoreBetter</b>.
</p>

<p align="center">
  <a href="../../releases/download/s21carloader-v1.2/s21carloader-1.2.zip"><img src="assets/btn_download.png" height="44" alt="Download s21carloader"></a>
</p>
<p align="center">
  <a href="#install"><img src="assets/btn_install_en.png" height="44" alt="How to install"></a>
  <a href="#installation"><img src="assets/btn_install_fr.png" height="44" alt="Comment installer"></a>
  <a href="#use"><img src="assets/btn_use_en.png" height="44" alt="How to use"></a>
  <a href="#utilisation"><img src="assets/btn_use_fr.png" height="44" alt="Utilisation"></a>
</p>

## Cars / Voitures

Each car needs the latest **s21carloader**: extract the car's zip into the launcher's folder, like the loader.<br>
Chaque voiture a besoin de la dernière version de **s21carloader** : extrais le zip de la voiture dans le dossier du launcher, comme le chargeur.

<table>
  <tr>
    <td width="33%" align="center" valign="top">
      <img src="assets/cars/205evo2_front.jpg" alt="Peugeot 205 Turbo 16 Evo 2"><br>
      <b>Peugeot 205 Turbo 16 Evo 2</b><br>
      <code>205evo2</code><br>
      Menyoo: <code>0xC096617F4AA27449</code><br><br>
      <a href="../../releases/download/205evo2-v1.1/205evo2-1.1.zip"><img src="assets/btn_car_download.png" height="36" alt="Download the 205"></a>
    </td>
    <td width="33%" align="center" valign="top">
      <img src="assets/cars/deltas4_front.jpg" alt="Lancia Delta S4"><br>
      <b>Lancia Delta S4</b><br>
      <code>deltas4</code><br>
      Menyoo: <code>0x1F9A11715763C3BA</code><br><br>
      <a href="../../releases/download/deltas4-v1.1/deltas4-1.1.zip"><img src="assets/btn_car_download.png" height="36" alt="Download the Delta S4"></a>
    </td>
    <td width="33%" align="center" valign="top">
      <img src="assets/cars/golfgti_front.jpg" alt="Volkswagen Golf GTI 1983"><br>
      <b>Volkswagen Golf GTI 1983</b><br>
      <code>golfgti</code><br>
      Menyoo: <code>0xFDD573AB679C0CC6</code><br><br>
      <a href="../../releases/download/golfgti-v1.2/golfgti-1.2.zip"><img src="assets/btn_car_download.png" height="36" alt="Download the Golf"></a>
    </td>
  </tr>
</table>

<p align="center"><sub>In Menyoo, spawn the car with its Menyoo code (0x...) under each car / Dans Menyoo, fais apparaître la voiture avec son code Menyoo (0x...) sous chaque voiture.</sub></p>

<details>
  <summary>More pictures / Plus d'images</summary>
  <p align="center">
    <img src="assets/cars/205evo2_rear.jpg" width="32%" alt="Peugeot 205 Turbo 16, rear">
    <img src="assets/cars/deltas4_rear.jpg" width="32%" alt="Lancia Delta S4, rear">
    <img src="assets/cars/golfgti_rear.jpg" width="32%" alt="Volkswagen Golf GTI, rear">
  </p>
</details>

---

## English

### What it does

- Adds new cars **as add-ons**: every original car stays, and nothing replaces anything.
- **The game's files are never modified.** Cars are added in memory while the game reads its files.
- **One switch per car** in the launcher's *Mods* tab. Turn a car on or off without touching the others.
- **Builds itself.** At launch, `s21build.exe` combines the enabled cars with the game's own lists, read from *your* game. This takes about 10 seconds the first time and whenever you change which cars are enabled. Otherwise it's instant.
- Offline / single player only.

### Requirements

- The **Vodka** or **LarpMoreBetter** launcher.
- Game build **1.0.2.1**, the build it was made and tested on. On another build, the loader leaves the files as they are and writes the reason in its log.
- A trainer that spawns vehicles, for example Menyoo (it spawns a car by its Menyoo code, 0x...).

### Install

1. Download **`s21carloader-1.2.zip`** from the [Releases](../../releases) page.
2. Extract it into your launcher's folder, so that its `mods` folder merges with the launcher's `mods` folder:
   ```
   <launcher>\mods\s21carloader.dll
   <launcher>\mods\s21carloader\s21build.exe
   ```
3. Download one or more cars (see [Cars](#cars--voitures), at the top) and extract them the same way:
   ```
   <launcher>\mods\golfgti.dll
   <launcher>\mods\golfgti\...
   ```
4. Start the game through the launcher. The first start takes about 10 seconds longer.

> [!IMPORTANT]
> **Game folder.** The loader finds the game by itself only if your folders look like this (folder names can differ, except `game`):
> ```
> Grand Theft Auto VI\
> ├── game\           <- holds game_scarlett_master.exe
> └── <launcher>\
>     └── mods\
> ```
> Otherwise it stops with **`s21build: the game's folder is not found: write game=<folder> in s21carloader.ini`**. Then:
> 1. Find the folder that holds **`game_scarlett_master.exe`**.
> 2. Create the file **`<launcher>\mods\s21carloader\s21carloader.ini`** with this line, your own path, **no quotes**, the folder only (not the .exe):
>    ```
>    game=D:\path\to\your\game
>    ```
> 3. Check that the file is really named `s21carloader.ini` and not `s21carloader.ini.txt` (Explorer: *View > Show > File name extensions*).
> 4. Save it as **UTF-8** (Notepad's default). If it is still not found, leave the first line empty and put the `game=` line on the second line.
>
> If your folders already look like the picture above, you need no `.ini` file.

### Use

- **Enable or disable a car**: in the launcher's *Mods* tab, switch `<car>.dll` on or off.
- **Spawn a car**: in Menyoo, run the car's script (each car's zip puts one in `menyooStuff\scripts\`), or spawn it with its Menyoo code (0x..., listed in [Cars](#cars--voitures)).
- ⚠️ **Before you disable a car that you own in the game** (bought, or parked in a garage), sell it or get rid of it, then save. Otherwise loading ends on a black screen, because the save asks for a car that is no longer there. To recover, switch the car back on.

### Logs

- `mods\s21carloader\s21carloader.log`: what the loader did (the previous run is kept as `s21carloader_avant.log`).
- `mods\s21carloader\s21build_sortie.txt` and `mods\s21carloader\cache\s21build.log`: the last build.

### Uninstall

Delete `mods\s21carloader.dll`, the `mods\s21carloader` folder, and each car's `<car>.dll` and `<car>` folder.

### For car makers

A car is a switch `<car>.dll` (an empty DLL) and a folder `<car>\` holding `s21car.json` and the car's files: models, sheets, its parts of the shared lists, and optional texture patches. Files that start from one of the game's own files carry only the changes (`S21DIFF1`, `S21PTCH1`). The loader rebuilds them from the player's game, so a car package never contains the game's data.

### Build from source

The source is in [`src/`](src):
- `src/loader/`: `s21carloader.dll` and the per-car switch, in C. Build them with MinGW-w64 GCC:
  - `gcc -O2 -Wall -Wextra -shared -static -o s21carloader.dll s21carloader.c -luser32 -lpsapi`
  - `gcc -O2 -Wall -Wextra -shared -static -s -o <car>.dll s21car_switch.c`
- `src/builder/`: `s21build.exe`, in Rust: `cargo build --release --locked`. It includes a copy of [vicerpf-core](https://github.com/0x000NULL/vicerpf) 0.2.1 (MIT) with the changes s21carloader needs (adding entries to an archive).

No game data or key is in the source: the keys are read from the player's own game program while it runs.

---

## Français

### Ce que ça fait

- Ajoute de nouvelles voitures **en add-on** : toutes les voitures d'origine restent, rien n'est remplacé.
- **Les fichiers du jeu ne sont jamais modifiés.** Les voitures sont ajoutées en mémoire pendant que le jeu lit ses fichiers.
- **Un interrupteur par voiture** dans l'onglet *Mods* du launcher. On allume ou on coupe une voiture sans toucher aux autres.
- **Il se construit tout seul.** Au lancement, `s21build.exe` combine les voitures activées avec les listes du jeu, lues dans *ton* jeu. Ça prend environ 10 secondes la première fois et à chaque changement de voitures activées. Sinon, c'est instantané.
- Hors ligne / solo uniquement.

### Prérequis

- Le launcher **Vodka** ou **LarpMoreBetter**.
- La version **1.0.2.1** du jeu, celle sur laquelle il a été fait et testé. Sur une autre version, le chargeur laisse les fichiers tels quels et écrit pourquoi dans son journal.
- Un trainer qui fait apparaître un véhicule, par exemple Menyoo (il fait apparaître une voiture par son code Menyoo, 0x...).

### Installation

1. Télécharge **`s21carloader-1.2.zip`** depuis la page [Releases](../../releases).
2. Extrais-le dans le dossier de ton launcher, pour que son dossier `mods` se fonde avec le dossier `mods` du launcher :
   ```
   <launcher>\mods\s21carloader.dll
   <launcher>\mods\s21carloader\s21build.exe
   ```
3. Télécharge une ou plusieurs voitures (voir [Voitures](#cars--voitures), en haut) et extrais-les de la même façon :
   ```
   <launcher>\mods\golfgti.dll
   <launcher>\mods\golfgti\...
   ```
4. Lance le jeu par le launcher. Le premier lancement prend environ 10 secondes de plus.

> [!IMPORTANT]
> **Dossier du jeu.** Le chargeur ne trouve le jeu tout seul que si tes dossiers sont rangés comme ça (les noms peuvent changer, sauf `game`) :
> ```
> Grand Theft Auto VI\
> ├── game\           <- contient game_scarlett_master.exe
> └── <launcher>\
>     └── mods\
> ```
> Sinon il s'arrête avec **`s21build: the game's folder is not found: write game=<folder> in s21carloader.ini`**. Dans ce cas :
> 1. Trouve le dossier qui contient **`game_scarlett_master.exe`**.
> 2. Crée le fichier **`<launcher>\mods\s21carloader\s21carloader.ini`** avec cette ligne, ton propre chemin, **sans guillemets**, le dossier seulement (pas le .exe) :
>    ```
>    game=D:\chemin\vers\ton\jeu
>    ```
> 3. Vérifie que le fichier s'appelle bien `s21carloader.ini` et pas `s21carloader.ini.txt` (Explorateur : *Affichage > Afficher > Extensions de noms de fichiers*).
> 4. Enregistre-le en **UTF-8** (le choix par défaut du Bloc-notes). S'il n'est toujours pas trouvé, laisse la première ligne vide et mets la ligne `game=` sur la deuxième.
>
> Si tes dossiers sont déjà rangés comme sur le schéma, tu n'as besoin d'aucun fichier `.ini`.

### Utilisation

- **Activer ou couper une voiture** : dans l'onglet *Mods* du launcher, active ou désactive `<voiture>.dll`.
- **Faire apparaître une voiture** : dans Menyoo, lance le script de la voiture (le zip de chaque voiture en met un dans `menyooStuff\scripts\`), ou fais-la apparaître avec son code Menyoo (0x..., indiqué dans [Voitures](#cars--voitures)).
- ⚠️ **Avant de couper une voiture que tu possèdes dans le jeu** (achetée, ou garée dans un garage), vends-la ou débarrasse-t'en, puis sauvegarde. Sinon le chargement finit sur un écran noir, parce que la sauvegarde réclame une voiture qui n'est plus là. Pour t'en sortir, rallume la voiture.

### Journaux

- `mods\s21carloader\s21carloader.log` : ce qu'a fait le chargeur (le lancement précédent est gardé dans `s21carloader_avant.log`).
- `mods\s21carloader\s21build_sortie.txt` et `mods\s21carloader\cache\s21build.log` : la dernière construction.

### Désinstallation

Supprime `mods\s21carloader.dll`, le dossier `mods\s21carloader`, et pour chaque voiture son `<voiture>.dll` et son dossier `<voiture>`.

### Pour les créateurs de voitures

Une voiture, c'est un interrupteur `<voiture>.dll` (une DLL vide) et un dossier `<voiture>\` qui contient `s21car.json` et les fichiers de la voiture : modèles, fiches, sa part des listes communes, et des retouches de textures si besoin. Les fichiers qui partent d'un fichier du jeu ne contiennent que les changements (`S21DIFF1`, `S21PTCH1`). Le chargeur les reconstruit à partir du jeu du joueur, donc un paquet de voiture ne contient jamais les données du jeu.

### Compiler soi-même

Le code est dans [`src/`](src) :
- `src/loader/` : `s21carloader.dll` et l'interrupteur de chaque voiture, en C. À compiler avec GCC MinGW-w64 :
  - `gcc -O2 -Wall -Wextra -shared -static -o s21carloader.dll s21carloader.c -luser32 -lpsapi`
  - `gcc -O2 -Wall -Wextra -shared -static -s -o <voiture>.dll s21car_switch.c`
- `src/builder/` : `s21build.exe`, en Rust : `cargo build --release --locked`. Il contient une copie de [vicerpf-core](https://github.com/0x000NULL/vicerpf) 0.2.1 (MIT), avec les changements dont s21carloader a besoin (ajouter des entrées à une archive).

Le code ne contient aucune donnée du jeu ni aucune clé : les clés sont lues dans le programme du jeu du joueur, pendant qu'il tourne.

---

---

Third-party notices: [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

<!-- portwatch-verify-d1sallqt0ay9 -->
