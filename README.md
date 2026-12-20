# s21carloader

![s21carloader](assets/banner.png)

Add-on car loader for the **Vodka** and **LarpMoreBetter** launchers.

[English](#english) · [Français](#français) · [Cars / Voitures](#cars--voitures)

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
- A trainer that spawns vehicles by model name, for example Menyoo.

### Install

1. Download **`s21carloader-1.1.zip`** from the [Releases](../../releases) page.
2. Extract it into your launcher's folder, so that its `mods` folder merges with the launcher's `mods` folder:
   ```
   <launcher>\mods\s21carloader.dll
   <launcher>\mods\s21carloader\s21build.exe
   ```
3. Download one or more cars (see [Cars](#cars--voitures)) and extract them the same way:
   ```
   <launcher>\mods\golfgti.dll
   <launcher>\mods\golfgti\...
   ```
4. Start the game through the launcher. The first start takes about 10 seconds longer.

**Game folder.** The loader looks for the game folder next to the launcher's folder: a folder named `game` holding `game_scarlett_master.exe`. If your layout is different, create `mods\s21carloader\s21carloader.ini` with this line:
```
game=D:\path\to\your\game
```

### Use

- **Enable or disable a car**: in the launcher's *Mods* tab, switch `<car>.dll` on or off.
- **Spawn a car**: use your trainer with the car's spawn name (listed in [Cars](#cars--voitures)).
- ⚠️ **Before you disable a car that you own in the game** (bought, or parked in a garage), sell it or get rid of it, then save. Otherwise loading ends on a black screen, because the save asks for a car that is no longer there. To recover, switch the car back on.

### Logs

- `mods\s21carloader\s21carloader.log`: what the loader did (the previous run is kept as `s21carloader_avant.log`).
- `mods\s21carloader\s21build_sortie.txt` and `mods\s21carloader\cache\s21build.log`: the last build.

### Uninstall

Delete `mods\s21carloader.dll`, the `mods\s21carloader` folder, and each car's `<car>.dll` and `<car>` folder.

### For car makers

A car is a switch `<car>.dll` (an empty DLL) and a folder `<car>\` holding `s21car.json` and the car's files: models, sheets, its parts of the shared lists, and optional texture patches. Files that start from one of the game's own files carry only the changes (`S21DIFF1`, `S21PTCH1`). The loader rebuilds them from the player's game, so a car package never contains the game's data.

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
- Un trainer qui fait apparaître un véhicule par son nom de modèle, par exemple Menyoo.

### Installation

1. Télécharge **`s21carloader-1.1.zip`** depuis la page [Releases](../../releases).
2. Extrais-le dans le dossier de ton launcher, pour que son dossier `mods` se fonde avec le dossier `mods` du launcher :
   ```
   <launcher>\mods\s21carloader.dll
   <launcher>\mods\s21carloader\s21build.exe
   ```
3. Télécharge une ou plusieurs voitures (voir [Voitures](#cars--voitures)) et extrais-les de la même façon :
   ```
   <launcher>\mods\golfgti.dll
   <launcher>\mods\golfgti\...
   ```
4. Lance le jeu par le launcher. Le premier lancement prend environ 10 secondes de plus.

**Dossier du jeu.** Le chargeur cherche le dossier du jeu à côté de celui du launcher : un dossier nommé `game` qui contient `game_scarlett_master.exe`. Si ton installation est rangée autrement, crée `mods\s21carloader\s21carloader.ini` avec cette ligne :
```
game=D:\chemin\vers\ton\jeu
```

### Utilisation

- **Activer ou couper une voiture** : dans l'onglet *Mods* du launcher, active ou désactive `<voiture>.dll`.
- **Faire apparaître une voiture** : utilise ton trainer avec le nom de la voiture (indiqué dans [Voitures](#cars--voitures)).
- ⚠️ **Avant de couper une voiture que tu possèdes dans le jeu** (achetée, ou garée dans un garage), vends-la ou débarrasse-t'en, puis sauvegarde. Sinon le chargement finit sur un écran noir, parce que la sauvegarde réclame une voiture qui n'est plus là. Pour t'en sortir, rallume la voiture.

### Journaux

- `mods\s21carloader\s21carloader.log` : ce qu'a fait le chargeur (le lancement précédent est gardé dans `s21carloader_avant.log`).
- `mods\s21carloader\s21build_sortie.txt` et `mods\s21carloader\cache\s21build.log` : la dernière construction.

### Désinstallation

Supprime `mods\s21carloader.dll`, le dossier `mods\s21carloader`, et pour chaque voiture son `<voiture>.dll` et son dossier `<voiture>`.

### Pour les créateurs de voitures

Une voiture, c'est un interrupteur `<voiture>.dll` (une DLL vide) et un dossier `<voiture>\` qui contient `s21car.json` et les fichiers de la voiture : modèles, fiches, sa part des listes communes, et des retouches de textures si besoin. Les fichiers qui partent d'un fichier du jeu ne contiennent que les changements (`S21DIFF1`, `S21PTCH1`). Le chargeur les reconstruit à partir du jeu du joueur, donc un paquet de voiture ne contient jamais les données du jeu.

---

## Cars / Voitures

Each car needs the latest **s21carloader**. Extract the car's zip into the launcher's folder, like the loader.
Chaque voiture a besoin de la dernière version de **s21carloader**. Extrais le zip de la voiture dans le dossier du launcher, comme le chargeur.

### Peugeot 205 Turbo 16 Evo 2

<p>
  <img src="assets/cars/205evo2_front.jpg" width="49%" alt="Peugeot 205 Turbo 16, front">
  <img src="assets/cars/205evo2_rear.jpg" width="49%" alt="Peugeot 205 Turbo 16, rear">
</p>

Spawn name / Nom : `205evo2` · Download / Téléchargement : **[205evo2-1.0.zip](../../releases/download/205evo2-v1.0/205evo2-1.0.zip)**

### Volkswagen Golf GTI 1983

<p>
  <img src="assets/cars/golfgti_front.jpg" width="49%" alt="Volkswagen Golf GTI, front">
  <img src="assets/cars/golfgti_rear.jpg" width="49%" alt="Volkswagen Golf GTI, rear">
</p>

Spawn name / Nom : `golfgti` · Download / Téléchargement : **[golfgti-1.0.zip](../../releases/download/golfgti-v1.0/golfgti-1.0.zip)**

---

Third-party notices: [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
