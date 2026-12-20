<p align="center">
  <img src="assets/banner.png" alt="s21carloader">
</p>

<p align="center">
  <a href="README.md">English</a> | <b>Français</b> | <a href="README.tr.md">Türkçe</a>
</p>

<p align="center">
  Chargeur de voitures add-on pour les launchers <b>Vodka</b> et <b>LarpMoreBetter</b>.
</p>

<p align="center">
  <a href="../../releases/download/s21carloader-v1.2/s21carloader-1.2.zip"><img src="assets/btn_download.png" height="44" alt="Télécharger s21carloader"></a>
</p>
<p align="center">
  <a href="#installation"><img src="assets/btn_install_fr.png" height="44" alt="Comment installer"></a>
  <a href="#utilisation"><img src="assets/btn_use_fr.png" height="44" alt="Utilisation"></a>
</p>

## Voitures

Chaque voiture a besoin de la dernière version de **s21carloader** : extrais le zip de la voiture dans le dossier du launcher, comme le chargeur.

<table>
  <tr>
    <td width="33%" align="center" valign="top">
      <img src="assets/cars/205evo2_front.jpg" alt="Peugeot 205 Turbo 16 Evo 2"><br>
      <b>Peugeot 205 Turbo 16 Evo 2</b><br>
      <code>205evo2</code><br><br>
      <a href="../../releases/download/205evo2-v1.0/205evo2-1.0.zip"><img src="assets/btn_car_download.png" height="36" alt="Télécharger la 205"></a>
    </td>
    <td width="33%" align="center" valign="top">
      <img src="assets/cars/deltas4_front.jpg" alt="Lancia Delta S4"><br>
      <b>Lancia Delta S4</b><br>
      <code>deltas4</code><br><br>
      <a href="../../releases/download/deltas4-v1.0/deltas4-1.0.zip"><img src="assets/btn_car_download.png" height="36" alt="Télécharger la Delta S4"></a>
    </td>
    <td width="33%" align="center" valign="top">
      <img src="assets/cars/golfgti_front.jpg" alt="Volkswagen Golf GTI 1983"><br>
      <b>Volkswagen Golf GTI 1983</b><br>
      <code>golfgti</code><br><br>
      <a href="../../releases/download/golfgti-v1.1/golfgti-1.1.zip"><img src="assets/btn_car_download.png" height="36" alt="Télécharger la Golf"></a>
    </td>
  </tr>
</table>

<p align="center"><sub>Nom à taper dans ton trainer : le code sous chaque voiture.</sub></p>

<details>
  <summary>Plus d'images</summary>
  <p align="center">
    <img src="assets/cars/205evo2_rear.jpg" width="32%" alt="Peugeot 205 Turbo 16, arrière">
    <img src="assets/cars/deltas4_rear.jpg" width="32%" alt="Lancia Delta S4, arrière">
    <img src="assets/cars/golfgti_rear.jpg" width="32%" alt="Volkswagen Golf GTI, arrière">
  </p>
</details>

---

## Ce que ça fait

- Ajoute de nouvelles voitures **en add-on** : toutes les voitures d'origine restent, rien n'est remplacé.
- **Les fichiers du jeu ne sont jamais modifiés.** Les voitures sont ajoutées en mémoire pendant que le jeu lit ses fichiers.
- **Un interrupteur par voiture** dans l'onglet *Mods* du launcher. On allume ou on coupe une voiture sans toucher aux autres.
- **Il se construit tout seul.** Au lancement, `s21build.exe` combine les voitures activées avec les listes du jeu, lues dans *ton* jeu. Ça prend environ 10 secondes la première fois et à chaque changement de voitures activées. Sinon, c'est instantané.
- Hors ligne / solo uniquement.

## Prérequis

- Le launcher **Vodka** ou **LarpMoreBetter**.
- La version **1.0.2.1** du jeu, celle sur laquelle il a été fait et testé. Sur une autre version, le chargeur laisse les fichiers tels quels et écrit pourquoi dans son journal.
- Un trainer qui fait apparaître un véhicule par son nom de modèle, par exemple Menyoo.

## Installation

1. Télécharge **`s21carloader-1.2.zip`** depuis la page [Releases](../../releases).
2. Extrais-le dans le dossier de ton launcher, pour que son dossier `mods` se fonde avec le dossier `mods` du launcher :
   ```
   <launcher>\mods\s21carloader.dll
   <launcher>\mods\s21carloader\s21build.exe
   ```
3. Télécharge une ou plusieurs voitures (voir [Voitures](#voitures), en haut) et extrais-les de la même façon :
   ```
   <launcher>\mods\golfgti.dll
   <launcher>\mods\golfgti\...
   ```
4. Lance le jeu par le launcher. Le premier lancement prend environ 10 secondes de plus.

**Dossier du jeu.** Le chargeur cherche le dossier du jeu à côté de celui du launcher : un dossier nommé `game` qui contient `game_scarlett_master.exe`. Si ton installation est rangée autrement, crée `mods\s21carloader\s21carloader.ini` avec cette ligne :
```
game=D:\chemin\vers\ton\jeu
```

## Utilisation

- **Activer ou couper une voiture** : dans l'onglet *Mods* du launcher, active ou désactive `<voiture>.dll`.
- **Faire apparaître une voiture** : utilise ton trainer avec le nom de la voiture (indiqué dans [Voitures](#voitures)).
- ⚠️ **Avant de couper une voiture que tu possèdes dans le jeu** (achetée, ou garée dans un garage), vends-la ou débarrasse-t'en, puis sauvegarde. Sinon le chargement finit sur un écran noir, parce que la sauvegarde réclame une voiture qui n'est plus là. Pour t'en sortir, rallume la voiture.

## Journaux

- `mods\s21carloader\s21carloader.log` : ce qu'a fait le chargeur (le lancement précédent est gardé dans `s21carloader_avant.log`).
- `mods\s21carloader\s21build_sortie.txt` et `mods\s21carloader\cache\s21build.log` : la dernière construction.

## Désinstallation

Supprime `mods\s21carloader.dll`, le dossier `mods\s21carloader`, et pour chaque voiture son `<voiture>.dll` et son dossier `<voiture>`.

## Pour les créateurs de voitures

Une voiture, c'est un interrupteur `<voiture>.dll` (une DLL vide) et un dossier `<voiture>\` qui contient `s21car.json` et les fichiers de la voiture : modèles, fiches, sa part des listes communes, et des retouches de textures si besoin. Les fichiers qui partent d'un fichier du jeu ne contiennent que les changements (`S21DIFF1`, `S21PTCH1`). Le chargeur les reconstruit à partir du jeu du joueur, donc un paquet de voiture ne contient jamais les données du jeu.

## Compiler soi-même

Le code est dans [`src/`](src) :
- `src/loader/` : `s21carloader.dll` et l'interrupteur de chaque voiture, en C. À compiler avec GCC MinGW-w64 :
  - `gcc -O2 -Wall -Wextra -shared -static -o s21carloader.dll s21carloader.c -luser32 -lpsapi`
  - `gcc -O2 -Wall -Wextra -shared -static -s -o <voiture>.dll s21car_switch.c`
- `src/builder/` : `s21build.exe`, en Rust : `cargo build --release --locked`. Il contient une copie de [vicerpf-core](https://github.com/0x000NULL/vicerpf) 0.2.1 (MIT), avec les changements dont s21carloader a besoin (ajouter des entrées à une archive).

Le code ne contient aucune donnée du jeu ni aucune clé : les clés sont lues dans le programme du jeu du joueur, pendant qu'il tourne.

---

Mentions relatives aux composants tiers : [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
