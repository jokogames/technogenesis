# Technogenesis

Un labo, entre l'outil et le jeu, où l'on observe des formes de vie évoluer. On ne dirige jamais
une forme de vie : on change les réglages du labo et la vitesse du temps, et on regarde.

En ligne : `https://jokogames.com/technogenesis/`, le labo dans le navigateur sur `/technogenesis/play/`.
Téléchargements (Windows, Linux, macOS, Android) sur la
[dernière release](https://github.com/jokogames/technogenesis/releases/latest).

## Ce qu'il y a dedans

- **Des atomes** de quatre sortes (A, C, G, T). Tout en est fait, et une forme qui disparaît les rend
  à l'eau : la population se limite toute seule, chacune prend ses atomes aux autres. Les rayons en
  détruisent, les zones chaudes en apportent de nouveaux, jusqu'à un maximum réglable.
- **Une membrane** de 24 plaques, un atome chacune. Elle se troue, et ce sont les grains relâchés
  par le code qui la rebouchent.
- **Une instruction pour toutes les copies** : quelques instructions copiées font un messager, le brin
  entier fait une fille, et la cellule se coupe en deux. Un messager qui se copie lui-même est un
  virus, sans que rien ne l'ait prévu.
- **Des bouts de code dans l'eau** : ils sortent par les trous d'une membrane ou d'une forme morte, et
  entrent dans une autre, qui les lit.
- **Un ADN qui est un programme** : trois atomes font une instruction. Aucune ne parle de nager ou
  de tourner :

  | | A | C | G | T |
  |---|---|---|---|---|
  | **A** compte | compte les grains *x* | ajoute *n* | retire *n* | divise par *n* |
  | **C** fabrique | accroche l'atome *x* | relâche des grains *x* | vise le côté *x* | accorde sur *x* |
  | **G** compare | si charge ≥ *n* | si charge < *n* | si un grain *x* | si aucun grain *x* |
  | **T** conduit | repère *x* | saute au repère *x* | attend un grain *x* | copie jusqu'au repère *x*, ou tout |

- **Des ribosomes** : les fils d'exécution. L'un glisse sur le brin, l'autre lit les messagers,
  des copies de quelques instructions. On les voit avancer en zoomant.
- **Des chaînes d'atomes** plantées dans la membrane, seuls organes de la cellule. Chaque A pousse,
  chaque C sent, chaque T attrape, chaque G brûle. Une chaîne qui mêle A et C sent et pousse toute seule.
- **Des grains** : un atome qui porte un signal (nourriture, lumière, chaleur, contact), dérive dans
  la cellule et excite la première chaîne accordée qu'il touche. Le mouvement naît de là.
- **L'énergie** : la chaleur, le soleil et les rayons chargent les atomes de l'eau. Une forme les mange,
  les brûle, et tout ce qu'elle fait en coûte. À zéro, elle se désagrège, sauf si elle en brûle un à
  temps.
- **Un brin matériel** : il est replié dans le corps, et chaque atome y a sa place.
- **Le labo** : cent formes au départ, la moitié issue de quatre ancêtres écrits à la main, l'autre
  de brins au hasard.
- **L'eau** : carrée, ronde, en couloir, en anneau ou en deux bassins reliés ; avec des murs ou sans
  fin ; calme, traversée d'un courant ou en tourbillon ; de 300 à 3 000 unités de large. Le jour et la
  nuit s'y suivent, et des zones chaudes s'y promènent : on y lit son code plus vite, mais la chaleur
  décroche des atomes. On règle aussi son énergie et son épaisseur.
- **La fusion** : deux formes adultes et reposées qui se touchent en font aussi une nouvelle, si elles
  ont à elles deux les atomes de son brin et de sa membrane. Les deux brins sont copiés avec quelques erreurs et
  croisés ; plus rarement, des instructions sont écrites deux fois, perdues ou inversées.
- **Les rayons** : des bandes de lumière usent les membranes jusqu'à les rompre, cassent les
  chaînes, décrochent les ribosomes, et changent ou arrachent les atomes des brins.
- **L'usure** : une membrane perd ses plaques, une chaîne ses atomes. Une forme qui ne mange plus se
  désagrège. Personne ne meurt de vieillesse.

Dans le labo : **Espace** met en pause, **+ / −** change la vitesse (×¼ à ×64), **N** lance un
nouveau labo, un **clic** sur une forme liste ses instructions. La **molette** (ou deux doigts)
zoome, **glisser** déplace la vue, et **Z** ou « Voir le brin » va droit au brin de la forme choisie.
Le panneau **Réglages**
change le labo à tout moment (la population et les atomes de départ valent pour le prochain labo).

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
