# Technogenesis

Un labo, entre l'outil et le jeu, où l'on observe des formes de vie évoluer. On ne dirige jamais
une forme de vie : on change les réglages du labo et la vitesse du temps, et on regarde.

En ligne : `https://jokogames.com/technogenesis/`, le labo dans le navigateur sur `/technogenesis/play/`.
Téléchargements (Windows, Linux, macOS, Android) sur la
[dernière release](https://github.com/jokogames/technogenesis/releases/latest).

## Ce qu'il y a dedans

- **Un ADN qui est un programme** : une ligne de quatre pseudo-atomes (A, C, G, T), de longueur
  variable. Trois atomes font une instruction : les deux premiers disent laquelle, le troisième sa
  force, de 1 (A) à 4 (T). Chaque forme lit son brin en boucle, et c'est tout son comportement :

  | | A | C | G | T |
  |---|---|---|---|---|
  | **A** bouge | nage | tourne à gauche | tourne à droite | freine |
  | **C** agit sur soi | répare la membrane | s'ouvre à la fusion | attire des atomes | replie son brin |
  | **G** s'oriente | vers une autre forme | dos à la lumière | vers le chaud | vers le froid |
  | **T** décide | si lumière | si voisine | si abîmée | répète |

  Le corps vient aussi du brin : sa longueur fait la taille, ses proportions d'atomes la teinte, la
  membrane, la solidité et la longévité.
- **Un brin matériel** : il est replié dans le corps, et chaque atome y a sa place. En zoomant, on
  le voit atome par atome.
- **Le labo** : un carré d'eau, 100 formes de vie au départ, qui dérivent seules.
- **L'eau** : des zones chaudes s'y promènent. On y lit son code plus vite, mais la chaleur décroche
  des atomes. Les atomes arrachés et ceux des morts flottent un moment.
- **La fusion** : deux formes adultes, reposées, et que leur code a ouvertes à la fusion, font
  naître une nouvelle forme en se touchant. Les deux brins sont copiés avec quelques erreurs et
  croisés en un à trois points ; plus rarement, des instructions sont écrites deux fois, perdues ou
  inversées. Les parents restent, et se reposent avant la fusion suivante. Une population maximale
  freine les naissances.
- **Les rayons** : des bandes de lumière traversent le labo au hasard, de largeur, force et durée
  variables. Ils usent la membrane, peuvent la rompre (la forme se dissout), et abîment les atomes
  qu'ils traversent : l'un est changé pour un autre, l'autre arraché. Le trou rend son instruction
  illisible, jusqu'à ce qu'un atome libre touché par la forme le bouche, pas toujours le même.
- **La vieillesse** : chaque forme s'éteint au bout de sa longévité.

Dans le labo : **Espace** met en pause, **+ / −** change la vitesse (×¼ à ×64), **N** lance un
nouveau labo, un **clic** sur une forme liste ses instructions. La **molette** (ou deux doigts)
zoome, **glisser** déplace la vue, et **Z** ou « Voir le brin » va droit au brin de la forme choisie.
Le panneau **Réglages**
change le labo à tout moment (la population de départ vaut pour le prochain labo).

## Lancer

```powershell
./run.ps1          # le labo, dans une fenêtre
./run.ps1 -Web     # le labo dans le navigateur
./run.ps1 -Headless --labs 4 --seconds 3600 --every 300
./run.ps1 -Test    # les tests
```

Sous Linux et macOS : `./run.sh`, `./run.sh --web`... C'est la version release, sauf avec `-Debug` ;
`-Help` liste les options.

`technogenesis-headless` fait tourner plusieurs labos à la fois, sans fenêtre et aussi vite que la machine
le permet (Tokio), et affiche leur évolution : pratique pour essayer des réglages sur des heures
de temps du labo. `./run.ps1 -Headless -GameHelp` liste tous les réglages.

## Organisation

| Dossier | Contenu |
|---|---|
| `sim/` | La simulation, en Rust pur, sans rendu, déterministe et testée |
| `app/` | Le labo Bevy (fenêtre, web, Android) |
| `headless/` | Le programme sans fenêtre, avec Tokio |
| `android/` | La bibliothèque native et le projet Gradle de l'APK |
| `web/` | La page du labo dans le navigateur |
| `deploy/` | Construction du site, installation sur le serveur |
| `docs/` | Notes de conception, déploiement, Android |

## Publier

La CI ne tourne que sur un tag `v*` (la version de `Cargo.toml`) : elle vérifie, construit les
quatre téléchargements et le site, publie la release GitHub puis met le site en ligne. Voir
[docs/deploy.md](docs/deploy.md).

## Licence

Domaine public ([Unlicense](LICENSE)). La police Saira est sous licence OFL
(`app/assets/fonts/OFL.txt`).
