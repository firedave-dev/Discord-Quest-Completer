<div align="center">

<img src="public/logo.png" alt="" width="112" />

# Discord Quest Completer

**Terminez vos quêtes Discord sans installer les jeux.**

![Plateforme](https://img.shields.io/badge/plateforme-Windows-4149d6)
![Version](https://img.shields.io/badge/version-1.1.2-4149d6)
![Langues](https://img.shields.io/badge/langues-anglais%20%7C%20fran%C3%A7ais-4149d6)
![Licence](https://img.shields.io/badge/licence-MIT-ffc83d)

[English](README.md) · **Français**

<img src="docs/images/home-fr.png" alt="Page d'accueil : un jeu sélectionné dans la liste, prêt à être lancé" width="820" />

</div>

> [!WARNING]
> **Projet open source, à des fins éducatives uniquement.**
>
> Simuler un jeu pour valider des quêtes est **contraire aux conditions d'utilisation
> de Discord**. Votre compte peut être suspendu et vos récompenses retirées. Toute
> personne qui utilise ce logiciel le fait **à ses risques et périls**.
>
> Ce projet n'est ni affilié à Discord Inc., ni approuvé par Discord Inc.

## Sommaire

- [Fonctionnalités](#fonctionnalités)
- [Installation](#installation)
- [Utilisation](#utilisation)
- [Fonctionnement](#fonctionnement)
- [Développement](#développement)
- [Avertissement](#avertissement)
- [Crédits et licence](#crédits-et-licence)

## Fonctionnalités

| | |
| --- | --- |
| **Simulation de jeu** | Discord voit un jeu vérifié comme lancé, sans l'installer. |
| **Arrêt automatique** | Le jeu se ferme tout seul, après 15 minutes ou la durée de votre choix. |
| **Rotation automatique** | Enchaîne plusieurs jeux, chacun pendant une durée tirée au hasard entre deux bornes. |
| **Votre liste** | Les jeux ajoutés sont toujours là à la prochaine ouverture de l'application. |
| **Catalogue à jour** | Les jeux que Discord sait détecter sont téléchargés au démarrage. Sans internet, une copie est utilisée. |
| **Deux langues** | Anglais et français, depuis le bouton en haut de la fenêtre. |
| **Modes clair et sombre** | Ou identique à Windows. |
| **Journal d'activité** | Tout ce que fait l'application, prêt à copier dans un signalement. |

Les quêtes qui demandent de *jouer* pendant 15 minutes sont prises en charge. Celles
qui demandent de *diffuser* un jeu n'ont pas été testées.

## Installation

**Configuration requise :** Windows 11. Windows 10 devrait fonctionner mais n'a pas été
testé ; il peut nécessiter [WebView2](https://developer.microsoft.com/fr-fr/microsoft-edge/webview2),
déjà inclus dans Windows 11.

Téléchargez l'un de ces fichiers depuis la page [Releases](https://github.com/firedave-dev/Discord-Quest-Completer/releases) :

| Fichier | Usage |
| --- | --- |
| `discord-quest-completer-win32-x64-….zip` | Version portable : extraire, puis lancer le `.exe` |
| `Discord.Quest.Completer_…_x64-setup.exe` | Installateur |

> [!IMPORTANT]
> Avec la version portable, gardez le dossier `data` à côté du `.exe` et choisissez un
> dossier où vous avez le droit d'écrire. Évitez `C:\Program Files` : l'application crée
> ses fichiers dans son propre dossier.

**Pour désinstaller** la version portable, supprimez son dossier. Rien n'est enregistré
ailleurs, à part votre liste de jeux et vos réglages.

## Utilisation

1. **Recherchez** un jeu et ajoutez-le à votre liste.
2. **Sélectionnez-le** dans la colonne de gauche.
3. Cliquez sur **Lancer** et laissez la fenêtre ouverte. Elle se ferme toute seule à la fin du temps.

Vérifiez votre profil Discord : le jeu doit apparaître comme activité en cours.

Le jeu tourne 15 minutes, sauf si vous choisissez une autre durée, de 1 à 60 minutes.
Décochez la case pour l'arrêter vous-même. Si Discord n'a pas fini de compter quand le jeu
s'arrête, relancez-le une minute ou deux.

### Rotation automatique

<div align="center">
<img src="docs/images/rotation-fr.png" alt="Page Rotation : réglages à gauche, file de jeux à droite" width="820" />
</div>

La page **Rotation** enchaîne plusieurs jeux. Choisissez d'où viennent les jeux, les
durées minimale et maximale par jeu, et le nombre de jeux à lancer.

| Réglage | Valeurs autorisées |
| --- | --- |
| Durée par jeu | 1 à 60 minutes |
| Nombre de jeux | 1 à 24 |

## Fonctionnement

Discord reconnaît un jeu au nom de son processus, et parfois au dossier dans lequel il
se trouve. C'est ce que montre la page *Jeux enregistrés* des paramètres Discord.

Pour chaque jeu, l'application copie un petit programme d'environ 250 Ko, lui donne le
nom attendu par Discord, puis le lance. Ce programme se contente d'ouvrir une fenêtre
qui affiche le jeu et le temps écoulé.

Arrêter un jeu ne ferme que ce petit programme. Le vrai jeu, si vous l'avez, reste ouvert.

```text
discord-quest-completer/
├── discord-quest-completer.exe    l'application
├── data/
│   └── src-win.exe                le petit programme copié
└── games/
    └── <id du jeu>/               un dossier par jeu simulé
```

Le dossier `games` grossit avec le temps. Vous pouvez vider son contenu dès qu'aucun jeu
n'est en cours.

<details>
<summary><strong>Et le Rich Presence ?</strong></summary>

<br />

Les options avancées permettent aussi d'afficher un jeu sur votre profil sans lancer de
processus. Cette fonctionnalité est expérimentale et **ne valide pas les quêtes**. Elle
utilise l'identifiant d'une application qui ne vous appartient pas, ce que Discord peut
considérer comme du « self-botting ».

</details>

<details>
<summary><strong>Et Linux ou macOS ?</strong></summary>

<br />

Ils ne sont pas pris en charge. Le programme simulé est écrit pour Windows, et la façon
dont Discord détecte les jeux lancés avec Wine ou Proton reste à étudier.

</details>

## Développement

Réalisé avec [Tauri 2](https://tauri.app), [Rust](https://www.rust-lang.org),
[Vue 3](https://vuejs.org), TypeScript et [Tailwind CSS 4](https://tailwindcss.com).

Il faut [Node.js](https://nodejs.org) 20 ou plus récent, [pnpm](https://pnpm.io) 8 et les
[prérequis de Tauri](https://tauri.app/start/prerequisites/), dont Rust.

```bash
pnpm install              # installe les dépendances
pnpm build:runner:win     # compile la fenêtre de simulation…
pnpm copy:runner:win      # …et la copie dans l'application
pnpm tauri dev            # lance l'application
```

Pour compiler la version finale, lancez `pnpm tauri build`.

| Dossier | Contenu |
| --- | --- |
| `src/` | Interface : pages, composants et état partagé |
| `src/i18n/` | Textes anglais et français |
| `src-tauri/` | Partie Rust de l'application : fichiers, processus, téléchargements |
| `src-win/` | Fenêtre de simulation copiée pour chaque jeu |
| `.github/workflows/` | Vérifications et préparation des releases |

Pour ajouter une langue, suivez le commentaire en haut de [`src/i18n/index.ts`](src/i18n/index.ts).

Guide détaillé, de l'installation de Rust à la publication : [Deploiement.md](Deploiement.md).

## Avertissement

Ce logiciel est fourni pour étudier la façon dont Discord détecte les jeux. Avant de
l'utiliser, assurez-vous d'avoir compris ce qui suit :

- Il est **contraire aux [conditions d'utilisation de Discord](https://discord.com/terms)**.
- Votre compte peut être limité, suspendu ou supprimé.
- Le logiciel est fourni **sans aucune garantie**. Ni ses auteurs ni ses mainteneurs ne
  peuvent être tenus responsables des conséquences de son utilisation.
- Respectez les droits des éditeurs de jeux et des partenaires de Discord.

Discord est une marque de Discord Inc., citée ici à titre purement descriptif.

## Crédits et licence

Basé sur [discord-quest-completer](https://github.com/markterence/discord-quest-completer)
de Mark Terence Tiglao. Cette version est maintenue par [firedave-dev](https://github.com/firedave-dev).

Distribué sous [licence MIT](LICENSE). Une [traduction française](LICENSE.fr.md) est fournie pour information.
