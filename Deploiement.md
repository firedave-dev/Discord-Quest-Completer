# Déploiement — Discord Quest Completer

Guide complet : installer Rust/Cargo, compiler l'application sous Windows, puis
publier ce dossier dans un dépôt **privé** sur votre compte GitHub
([firedave-dev](https://github.com/firedave-dev)).

Toutes les commandes se lancent depuis la racine du projet, dans **PowerShell**.

---

## 1. Prérequis

| Outil | Version minimale | État sur votre machine |
| --- | --- | --- |
| Node.js | 20+ | ✅ v26.5.1 |
| pnpm | 8+ | ✅ 8.15.3 |
| Git | 2.x | ✅ 2.55 |
| Rust / Cargo | stable | ✅ 1.97.1 (`stable-x86_64-pc-windows-msvc`) |
| MSVC Build Tools | VS 2022 | ✅ Build Tools 2022 — 17.14 |
| WebView2 | — | ✅ préinstallé sur Windows 11 |
| GitHub CLI (`gh`) | — | ❌ optionnel, voir 3.3 |

> [!NOTE]
> Les sections 1 et 2 ont été exécutées avec succès le 19/08/2026 : les durées et
> tailles indiquées plus bas sont celles réellement mesurées sur cette machine.

### 1.1 Outils de compilation C++ (à faire **avant** Rust)

Rust utilise l'éditeur de liens de Microsoft (`link.exe`) sous Windows. Sans lui,
la compilation échoue avec `linker 'link.exe' not found`.

```powershell
winget install --id Microsoft.VisualStudio.2022.BuildTools --override "--quiet --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
```

Sans `winget`, téléchargez [Build Tools pour Visual Studio 2022](https://visualstudio.microsoft.com/fr/downloads/#build-tools-for-visual-studio-2022)
et cochez la charge de travail **« Développement Desktop en C++ »** (elle inclut
le SDK Windows, indispensable pour la crate `windows`).

### 1.2 Rust et Cargo

```powershell
winget install --id Rustlang.Rustup
```

Ou téléchargez [`rustup-init.exe`](https://rustup.rs) et lancez-le : choisissez
l'option `1) Proceed with standard installation`.

> [!IMPORTANT]
> **Fermez puis rouvrez votre terminal** après l'installation : le `PATH` n'est
> mis à jour que dans les nouvelles sessions. C'est la cause n°1 de
> « cargo n'est pas reconnu » juste après une installation réussie.

Vérification :

```powershell
rustc --version   # ex. rustc 1.8x.0 (…)
cargo --version   # ex. cargo 1.8x.0 (…)
```

La chaîne d'outils doit être `stable-x86_64-pc-windows-msvc` (et non `gnu`) :

```powershell
rustup default stable-x86_64-pc-windows-msvc
```

### 1.3 WebView2

Préinstallé sur Windows 11. Sur Windows 10, installez le
[runtime WebView2](https://developer.microsoft.com/fr-fr/microsoft-edge/webview2).

---

## 2. Compiler l'application

### 2.1 Dépendances du frontend

```powershell
pnpm install
```

### 2.2 Compiler le faux exécutable (`src-win`)

C'est le petit binaire que Discord détecte à la place du vrai jeu. Il doit être
compilé **et copié** dans les ressources de Tauri avant toute compilation de l'app.

```powershell
pnpm sync:runner
```

Durée mesurée : **13 s**, pour un binaire de **237 Ko**.

Ce raccourci enchaîne trois étapes :

| Script | Rôle |
| --- | --- |
| `build:runner:win` | `cargo build --release` dans `src-win/` |
| `copy:runner:win` | copie l'exe vers `src-tauri/resources/` |
| `copy:resources` | copie l'exe vers `src-tauri/target/release/data/` |

> La dernière étape échoue tant que `src-tauri/target/release/` n'existe pas
> (avant la toute première compilation Tauri). C'est sans conséquence : relancez
> `pnpm copy:resources` après l'étape 2.4.

### 2.3 Lancer en mode développement

```powershell
pnpm tauri dev
```

La première exécution compile toutes les dépendances Rust : comptez **5 à 15 minutes**.
Les suivantes sont quasi instantanées grâce au cache. Le frontend se recharge à chaud
à chaque modification d'un fichier `.vue` ou `.css`.

### 2.4 Générer la version finale

```powershell
pnpm tauri build
pnpm copy:resources
```

Durée mesurée pour la première compilation : **11 min 09 s** (compilation Rust)
plus ~3 min de mise en paquet, WiX étant téléchargé au passage.

Les fichiers produits :

```text
src-tauri/target/release/
├── discord-quest-completer.exe                        16,7 Mo  ← application
├── data/src-win.exe                                    237 Ko  ← faux exécutable (requis !)
└── bundle/
    ├── msi/Discord Quest Completer_25.4.18_…msi        6,2 Mo  ← installateur MSI
    └── nsis/Discord Quest Completer_25.4.18_…exe       4,3 Mo  ← installateur NSIS
```

> `data/src-win.exe` est déjà placé par Tauri (clé `resources` de `tauri.conf.json`).
> La commande `pnpm copy:resources` ne fait que garantir qu'il est à jour.

> [!IMPORTANT]
> Pour une distribution **portable**, l'exe principal ne suffit pas : copiez
> `discord-quest-completer.exe` **et** le dossier `data/` dans le même répertoire.
> Sans `data/src-win.exe`, l'application ne peut créer aucun faux jeu.
>
> Placez l'ensemble dans un dossier où vous avez les droits d'écriture — le
> dossier `games/` y est créé au premier lancement. Évitez `C:\Program Files\`.

### 2.5 Vérifier le frontend seul (rapide, sans Rust)

```powershell
pnpm build     # vue-tsc + vite, ~3 s
```

---

## 3. Publier sur un dépôt privé

> [!NOTE]
> **Les étapes 3.1 et 3.2 sont déjà faites.** Le dépôt local est initialisé sur la
> branche `main` avec deux commits (100 fichiers, 2,6 Mo) et un `.gitattributes`.
> Il ne reste plus qu'à créer le dépôt distant et à envoyer : passez en 3.3 ou 3.4.
>
> Les commits portent l'identité Git configurée sur la machine
> (`dav.js <adresse-masquee@example.com>`). Pour les réattribuer à `firedave-dev`,
> corrigez l'identité (3.1) puis lancez
> `git rebase --root --exec "git commit --amend --no-edit --reset-author"`.

Deux méthodes pour la suite : la ligne de commande (`gh`, recommandée) ou l'interface web.

### 3.1 Vérifier l'identité Git

```powershell
git config --global user.name
git config --global user.email
```

Si ces valeurs ne correspondent pas à votre compte GitHub, corrigez-les :

```powershell
git config --global user.name "firedave-dev"
git config --global user.email "votre-adresse@example.com"
```

### 3.2 Initialiser le dépôt local

```powershell
git init -b main
git add .
git commit -m "Version initiale : interface française repensée"
```

`git add .` respecte les `.gitignore` du projet : `node_modules/`, `dist/`,
les dossiers `target/` de Rust et les `.exe` compilés sont exclus automatiquement.
Vérifiez avant de valider :

```powershell
git status --short
```

> Le fichier `src/assets/gamelist.json` (1,5 Mo) **doit** être versionné : c'est
> la liste de secours utilisée hors ligne.

### 3.3 Méthode A — GitHub CLI (recommandée)

```powershell
winget install --id GitHub.cli
```

> [!IMPORTANT]
> Lancez cette commande **vous-même, dans un terminal interactif** : `winget` peut
> demander une confirmation ou une élévation qu'un script automatisé ne peut pas
> fournir (l'installation reste alors bloquée sans message).

Rouvrez le terminal, puis :

```powershell
gh auth login
```

Choisissez `GitHub.com` → `HTTPS` → `Login with a web browser`, et collez le code
affiché dans le navigateur.

Création du dépôt privé et premier envoi en une commande :

```powershell
gh repo create firedave-dev/discord-quest-completer --private --source=. --remote=origin --push
```

### 3.4 Méthode B — Interface web

1. Sur [github.com/new](https://github.com/new) : nom `discord-quest-completer`,
   visibilité **Private**. **N'ajoutez ni README, ni .gitignore, ni licence** —
   ils existent déjà et créeraient un conflit.
2. Reliez et envoyez :

```powershell
git remote add origin https://github.com/firedave-dev/discord-quest-completer.git
git push -u origin main
```

L'authentification demandera un
[jeton d'accès personnel](https://github.com/settings/tokens) (portée `repo`) à
utiliser comme mot de passe — pas votre mot de passe GitHub.

---

## 4. Configurer les GitHub Actions

Trois workflows sont fournis. En dépôt privé, ils consomment vos minutes Actions
gratuites (2 000/mois sur un compte Free).

### 4.1 `build-release.yaml` — compilation et pré-version

Déclenchement **manuel** (onglet *Actions* → *publish* → *Run workflow*).

> [!WARNING]
> Ce workflow télécharge la liste des jeux depuis un secret et **échoue** s'il est
> absent. Créez-le dans *Settings → Secrets and variables → Actions → New repository secret* :
>
> | Nom | Valeur |
> | --- | --- |
> | `GAME_LIST_URL` | `https://discord.com/api/applications/detectable` |

Le résultat est publié en **pre-release au statut brouillon** : allez dans
*Releases* pour la relire et la publier.

### 4.2 `pages.yaml` — miroir de la liste des jeux

Publie quotidiennement `detectable.json` sur GitHub Pages. Il attend les secrets
`DETECTABLE_ENDPOINT`, `DETECTABLE_VERSIONED_ENDPOINT` et la variable
`DETECTABLE_VERSION`.

> [!NOTE]
> **GitHub Pages n'est pas disponible sur les dépôts privés** avec un compte Free
> (il faut Pro/Team/Enterprise). Sans cela, supprimez `.github/workflows/pages.yaml`
> pour éviter un échec quotidien par courriel.

Si vous activez ce miroir un jour, pointez l'application dessus : l'URL est isolée
dans une constante commentée, en haut de
[`src-tauri/src/lib.rs`](src-tauri/src/lib.rs) (`GAMELIST_MIRROR_URL`). Pensez
aussi à autoriser le domaine dans `src-tauri/capabilities/default.json`.

### 4.3 `rust-check.yml` — vérification planifiée

Compile le code Rust tous les 2 jours et sur chaque pull request. Aucun secret requis.
Supprimez le bloc `schedule:` si vous ne voulez pas de compilation automatique.

---

## 5. Faire évoluer le projet ensuite

```powershell
git switch -c ma-modification    # nouvelle branche
# … modifications …
pnpm build                       # vérifie le frontend
git add .
git commit -m "Description du changement"
git push -u origin ma-modification
```

Rafraîchir la liste des jeux embarquée :

```powershell
curl.exe -L -o src/assets/gamelist.json https://discord.com/api/applications/detectable
```

> Le fichier brut fait ~12 Mo. La version versionnée dans ce dépôt a été réduite
> aux exécutables Windows uniquement (1,5 Mo, 10 447 jeux). Si vous remplacez le
> fichier par la version brute, l'application fonctionnera mais son poids augmentera.

---

## 6. Dépannage

| Message | Cause et solution |
| --- | --- |
| `cargo n'est pas reconnu` | Terminal ouvert avant l'installation → fermez-le et rouvrez-en un. |
| `linker 'link.exe' not found` | Build Tools C++ absents → étape 1.1. |
| `error: Microsoft Visual C++ 14.0 or greater is required` | Idem : charge de travail « Développement Desktop en C++ ». |
| `failed to run custom build command for 'windows'` | SDK Windows manquant dans les Build Tools. |
| `src-win.exe: No such file or directory` | Lancez `pnpm sync:runner` avant de compiler. |
| L'app démarre mais aucun jeu ne se lance | `data/src-win.exe` absent à côté de l'exe, ou dossier en lecture seule. |
| `pnpm tauri build` très lent | Normal la première fois (compilation complète de Rust). |
| `remote: Repository not found` au push | Dépôt privé + authentification : refaites `gh auth login` ou régénérez le jeton. |

---

## 7. Rappel légal

Ce projet est sous [licence MIT](LICENSE) © Mark Terence Tiglao, 2025. Vous pouvez
le republier, y compris en privé, à condition de conserver le fichier `LICENSE` et
la mention de l'auteur d'origine — c'est déjà le cas dans ce dépôt.
