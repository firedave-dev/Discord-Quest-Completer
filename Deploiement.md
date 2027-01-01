# Déploiement — Discord Quest Completer

Guide complet : installer les outils, compiler l'application sous Windows, puis
publier votre propre copie sur GitHub.

Toutes les commandes se lancent depuis la racine du projet, dans **PowerShell**.

---

## 1. Prérequis

| Outil | Version minimale |
| --- | --- |
| Node.js | 20 |
| pnpm | 8 |
| Git | 2 |
| Rust et Cargo | stable (`stable-x86_64-pc-windows-msvc`) |
| MSVC Build Tools | Visual Studio 2022 |
| WebView2 | déjà présent sur Windows 11 |
| GitHub CLI (`gh`) | facultatif, voir la partie 3 |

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
plus la mise en paquet de l'installateur.

Les fichiers produits :

```text
src-tauri/target/release/
├── discord-quest-completer.exe                        16,7 Mo  ← application
├── data/src-win.exe                                    237 Ko  ← faux exécutable (requis !)
└── bundle/
    └── nsis/Discord Quest Completer_1.1.2_…exe        4,3 Mo  ← installateur NSIS
```

> `pnpm copy:resources` place `src-win.exe` dans le dossier `data/`. Créez ce dossier s'il
> n'existe pas : les versions récentes de Cargo empêchent Tauri de le faire.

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

## 3. Publier votre propre copie

La licence MIT vous autorise à modifier et à republier le projet, à condition de garder
le fichier `LICENSE`.

Le plus simple est de cliquer sur **Fork** en haut de la
[page du projet](https://github.com/firedave-dev/Discord-Quest-Completer), puis de
récupérer votre copie :

```powershell
git clone https://github.com/<votre-compte>/Discord-Quest-Completer.git
cd Discord-Quest-Completer
pnpm install
```

Avec la [ligne de commande GitHub](https://cli.github.com), une seule commande fait les deux :

```powershell
gh repo fork firedave-dev/Discord-Quest-Completer --clone
```

> [!TIP]
> Votre adresse e-mail est inscrite dans chacun de vos commits. Pour ne pas la rendre
> publique, utilisez l'adresse anonyme fournie dans les
> [réglages de GitHub](https://github.com/settings/emails) :
>
> ```powershell
> git config user.email "<identifiant>+<votre-compte>@users.noreply.github.com"
> ```

---

## 4. Configurer les GitHub Actions

Trois workflows sont fournis. Aucun ne démarre tout seul à heure fixe : ils se lancent
depuis l'onglet *Actions* → *Run workflow*. Ils sont gratuits sur un dépôt public.

### 4.1 `build-release.yaml` : préparer une release

1. Mettez à jour la version dans `package.json`, `src-tauri/tauri.conf.json` et
   `src-tauri/Cargo.toml`.
2. Écrivez les notes dans `docs/releases/v<version>.md`.
3. Lancez le workflow *publish*. Aucun secret n'est nécessaire.

Le résultat est une release au statut **brouillon**, avec le ZIP portable et
l'installateur. Relisez-la dans *Releases*, puis publiez-la.

### 4.2 `pages.yaml` : miroir de la liste des jeux

Publie `detectable.json` sur GitHub Pages. Il attend les secrets `DETECTABLE_ENDPOINT`,
`DETECTABLE_VERSIONED_ENDPOINT` et la variable `DETECTABLE_VERSION`.

> [!NOTE]
> L'application n'en a pas besoin : elle utilise le miroir du projet d'origine.
> Sur un compte gratuit, GitHub Pages n'est disponible que pour les dépôts publics.

Si vous activez ce miroir un jour, remplacez l'adresse `GAMELIST_MIRROR_URL` dans
[`src-tauri/src/lib.rs`](src-tauri/src/lib.rs) et autorisez le domaine dans
`src-tauri/capabilities/default.json`.

### 4.3 `rust-check.yml` : vérifications

Teste et compile toute l'application, à la demande et sur chaque pull request qui modifie
le code. Aucun secret n'est nécessaire.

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
| `remote: Repository not found` au push | Vous n'êtes pas connecté à GitHub, ou pas avec le bon compte : lancez `gh auth login`. |

---

## 7. Rappel légal

Ce projet est sous [licence MIT](LICENSE) ([traduction](LICENSE.fr.md)) © Mark Terence
Tiglao, 2025, et firedave-dev, 2026-2027. Vous pouvez
le republier, y compris en privé, à condition de conserver le fichier `LICENSE` et
la mention de l'auteur d'origine — c'est déjà le cas dans ce dépôt.
