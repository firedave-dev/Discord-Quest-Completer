<h1 align="center">Discord Quest Completer</h1>

<p align="center">
  Terminez vos quêtes Discord sans installer les jeux.
</p>

> Application de bureau Windows qui simule le lancement d'un jeu vérifié par Discord.
> Elle permet de valider les quêtes Discord et d'afficher une activité de jeu,
> sans occuper des dizaines de gigaoctets sur votre disque.

---

## 📥 Installation

### Windows

Téléchargez la dernière version depuis la page [Releases](https://github.com/firedave-dev/discord-quest-completer/releases).

Vous pouvez également compiler l'application vous-même : voir [Environnement de développement](#-environnement-de-développement).

> [!IMPORTANT]
> Placez ou extrayez l'application dans un dossier où vous avez les droits d'écriture et d'exécution.
>
> L'application crée en effet de faux fichiers de jeu dans son propre dossier.
> Elle n'a pas besoin des droits administrateur, sauf si vous l'installez dans un
> emplacement protégé (`C:\Program Files\`, racine de `C:\`, etc.).

> [!NOTE]
> WebView2 est requis. Il est préinstallé sur Windows 11. Sur les versions
> antérieures, installez-le depuis [le site Microsoft](https://developer.microsoft.com/en-us/microsoft-edge/webview2).

## 🗑️ Désinstallation

Supprimez simplement le dossier dans lequel vous avez extrait l'application. Rien n'est installé ailleurs.

Le contenu du dossier ressemble à ceci :

```text
discord-quest-completer/
├── discord-quest-completer.exe  (application principale)
├── data/
│   ├── src-win.exe              (modèle de faux exécutable)
├── games/
│    ├── <id-du-jeu>/
```

---

## ✨ Fonctionnalités

- Simuler le lancement d'un jeu vérifié par Discord, sans l'installer.
- Valider les quêtes Discord nécessitant 15 minutes de jeu (les quêtes « diffuser le jeu » ne sont pas testées).
- Catalogue à jour : la liste des jeux détectables est récupérée automatiquement au démarrage.
- Interface en français, thème clair / sombre, journal d'activité intégré.

## ⚙️ Fonctionnement

L'application crée de petits exécutables qui imitent les processus des vrais jeux,
ceux que Discord surveille pour détecter un jeu vérifié et alimenter son Rich Presence.

Lorsqu'ils sont lancés, ces exécutables déclenchent la détection de Discord. Discord
vérifie le nom du processus, et parfois le dossier dans lequel il se trouve : c'est
exactement le mécanisme visible dans « Jeux enregistrés » des paramètres Discord.

Les faux exécutables sont placés dans un dossier `games/`, à côté de l'exécutable
principal. Depuis la version v2025.10.07, chaque faux exécutable pèse environ 250 Ko.
Il pourrait être plus léger, mais cela obligerait l'utilisateur à installer le runtime
.NET ; l'exécutable actuel utilise l'API Win32 via C++ pour rester compatible partout.

> [!TIP]
> Ces fichiers s'accumulent au fil des lancements. Vous pouvez supprimer manuellement
> les dossiers créés dans `games/` de temps en temps.

## 🎯 Cas d'usage

- Valider les quêtes Discord sans télécharger des dizaines de gigaoctets.
- Afficher un jeu récent sur votre statut, même sans le posséder.
- Économiser de l'espace disque tout en participant aux quêtes.
- Éviter d'installer l'anti-triche d'un jeu, ou contourner un PC trop peu puissant.
- Pratique avec une connexion lente ou un stockage limité.

---

## 🖥️ Plateformes prises en charge

- Windows 11 (non testé sur Windows 10, mais devrait fonctionner).

### 🐧 Linux et 🍎 macOS ?

_En bref : Linux et macOS ne sont pas pris en charge._

Seul Windows l'est aujourd'hui. L'objectif est de garder le faux exécutable très
léger (~100 Ko). Sous Windows, Rust et la crate `windows` permettent de créer une
fenêtre factice compilée en 136 Ko. Une version C# .NET ne pèse que 7 Ko, mais
exige le runtime .NET 4.7 chez l'utilisateur.

Pour Linux, la détection par Discord (Wine, Proton…) reste à explorer. Lancer la
version Windows sous Wine est également compliqué : certaines dépendances comme
WebView2 s'installent difficilement.

---

## 🛠️ Pile technique

- 🦀 Rust
- 🌐 Vue 3 + TypeScript
- 🎨 Tailwind CSS v4
- 🧰 Tauri 2

## 🧑‍💻 Environnement de développement

> [!TIP]
> Pour l'installation pas à pas de Rust/Cargo, la compilation Windows et la mise
> en ligne sur un dépôt privé, voir **[Deploiement.md](Deploiement.md)**.

### Éditeur recommandé

- [VS Code](https://code.visualstudio.com/) + [Volar](https://marketplace.visualstudio.com/items?itemName=Vue.volar) + [Tauri](https://marketplace.visualstudio.com/items?itemName=tauri-apps.tauri-vscode) + [rust-analyzer](https://marketplace.visualstudio.com/items?itemName=rust-lang.rust-analyzer)

### Prérequis

- Tauri — installez les [prérequis](https://tauri.app/start/prerequisites/), dont Rust.
- Node.js 20 ou plus récent.
- pnpm — gestionnaire de paquets utilisé pour la partie frontend.

### Démarrer

Installez les dépendances du frontend :

```bash
pnpm install
```

Compilez et copiez le faux exécutable depuis `src-win` vers les ressources de l'application Tauri :

```bash
pnpm build:runner:win && pnpm copy:runner:win
```

Lancez ensuite l'application en mode développement :

```bash
pnpm tauri dev
```

La liste des jeux détectables peut aussi être récupérée manuellement depuis l'API
Discord (`GET /api/applications/detectable`) et placée dans `src/assets/gamelist.json`.

### Structure du frontend

```text
src/
├── components/     composants réutilisables (recherche, dialogues, icônes…)
├── composables/    état global, thème, récupération du catalogue de jeux
├── constants/      identité de l'application et liens externes
├── pages/          Accueil et Journal
└── theme/          système de design (jetons de couleur, composants CSS)
```

Les couleurs, arrondis et styles de boutons sont centralisés dans
[`src/theme/style.css`](src/theme/style.css). Les liens externes et le nom de
l'application le sont dans [`src/constants/constants.ts`](src/constants/constants.ts).

---

## 💭 À propos du Rich Presence

L'application propose aussi une fonctionnalité expérimentale de Rich Presence.
Elle se connecte à la passerelle RPC de Discord pour envoyer une activité avec
l'identifiant du jeu sélectionné, même si celui-ci ne tourne pas réellement.

> [!WARNING]
> Cette option ne valide **pas** les quêtes : Discord doit détecter un vrai processus pour cela.
> Elle utilise l'identifiant d'une application Discord qui ne vous appartient pas, ce qui
> peut être considéré comme du « self-botting » et entraîner un signalement de votre compte.
> À utiliser à vos propres risques.

Voir la [documentation développeur Discord](https://discord.com/developers/docs/quick-start/getting-started#step-1-creating-an-app).

## ⚖️ Avertissement

Cet outil est fourni à des fins éducatives et pour un usage personnel. Respectez les
conditions d'utilisation de Discord ainsi que les droits de ses partenaires, des
éditeurs de jeux et des annonceurs.

Les auteurs et mainteneurs de ce projet ne sauraient être tenus responsables des
dommages, suspensions de compte ou autres conséquences liées à l'utilisation de ce
logiciel. Utilisation à vos propres risques.

Discord est une marque déposée de Discord Inc. Elle n'est citée ici qu'à titre
descriptif et n'implique aucune affiliation, sponsorisation ou approbation de la
part de Discord Inc.

---

## 📄 Licence

[Licence MIT](LICENSE) — © Mark Terence Tiglao, 2025.

Ce dépôt est maintenu par [firedave-dev](https://github.com/firedave-dev).
