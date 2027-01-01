<div align="center">

<img src="public/logo.png" alt="" width="112" />

# Discord Quest Completer

**Complete Discord quests without installing the games.**

![Platform](https://img.shields.io/badge/platform-Windows-4149d6)
![Version](https://img.shields.io/badge/version-1.1.2-4149d6)
![Languages](https://img.shields.io/badge/languages-English%20%7C%20French-4149d6)
![License](https://img.shields.io/badge/license-MIT-ffc83d)

**English** · [Français](README.fr.md)

<img src="docs/images/home-en.png" alt="Home page: a game selected in the list, ready to be started" width="820" />

</div>

> [!WARNING]
> **Open source project, for educational purposes only.**
>
> Simulating a game to complete quests is **against Discord's Terms of Service**.
> Your account may be suspended and your rewards withdrawn. Whoever uses this
> software does so **entirely at their own risk**.
>
> This project is not affiliated with, or approved by, Discord Inc.

## Contents

- [Features](#features)
- [Installation](#installation)
- [Usage](#usage)
- [How it works](#how-it-works)
- [Development](#development)
- [Disclaimer](#disclaimer)
- [Credits and license](#credits-and-license)

## Features

| | |
| --- | --- |
| **Game simulation** | Discord sees a verified game as running, without installing it. |
| **Automatic stop** | The game closes by itself, after 15 minutes or the time you choose. |
| **Automatic rotation** | Runs several games in a row, each for a random time between two limits. |
| **Your own list** | The games you add are still there the next time you open the application. |
| **Up-to-date catalogue** | The games that Discord can detect are downloaded at startup. Without internet, a copy is used. |
| **Two languages** | English and French, from the button at the top of the window. |
| **Light and dark modes** | Or the same as Windows. |
| **Activity log** | Everything the application does, ready to copy into a bug report. |

Quests that ask you to *play* for 15 minutes are supported. Quests that ask you to
*stream* a game have not been tested.

## Installation

**Requirements:** Windows 11. Windows 10 should work but has not been tested; it may
need [WebView2](https://developer.microsoft.com/en-us/microsoft-edge/webview2), which
Windows 11 already includes.

Download one of these files from the [Releases](https://github.com/firedave-dev/Discord-Quest-Completer/releases) page:

| File | Use |
| --- | --- |
| `discord-quest-completer-win32-x64-….zip` | Portable version: extract it, then run the `.exe` |
| `Discord.Quest.Completer_…_x64-setup.exe` | Installer |

> [!IMPORTANT]
> With the portable version, keep the `data` folder next to the `.exe` and choose a
> folder you can write to. Avoid `C:\Program Files`: the application creates its
> files in its own folder.

**To uninstall** the portable version, delete its folder. Nothing is stored elsewhere,
except your list of games and your settings.

## Usage

1. **Search** for a game and add it to your list.
2. **Select** it in the left column.
3. Click **Start** and leave the window open. It closes by itself when the time is up.

Check your Discord profile: the game should appear as your current activity.

The game runs for 15 minutes unless you choose another time, from 1 to 60 minutes. Untick
the box to stop it yourself. If Discord has not finished counting when the game stops, start
it again for a minute or two.

### Automatic rotation

<div align="center">
<img src="docs/images/rotation-en.png" alt="Rotation page: settings on the left, queue of games on the right" width="820" />
</div>

The **Rotation** page runs several games one after the other. Choose where the games
come from, the shortest and longest time per game, and how many games to run.

| Setting | Allowed values |
| --- | --- |
| Time per game | 1 to 60 minutes |
| Number of games | 1 to 24 |

## How it works

Discord recognises a game by the name of its process, and sometimes by the folder it
is in. This is what you see under *Registered Games* in the Discord settings.

For each game, the application copies a small program of about 250 KB, gives it the
name Discord expects, and starts it. This program only opens a window that shows the
game and the elapsed time.

Stopping a game only closes this small program. The real game, if you have it, stays open.

```text
discord-quest-completer/
├── discord-quest-completer.exe    the application
├── data/
│   └── src-win.exe                the small program that is copied
└── games/
    └── <game id>/                 one folder per simulated game
```

The `games` folder grows over time. You can delete its content whenever no game is running.

<details>
<summary><strong>What about Rich Presence?</strong></summary>

<br />

The advanced options can also display a game on your profile without starting a
process. This feature is experimental and **does not complete quests**. It uses the
identifier of an application that does not belong to you, which Discord may treat as
"self-botting".

</details>

<details>
<summary><strong>What about Linux and macOS?</strong></summary>

<br />

They are not supported. The simulated program is written for Windows, and how Discord
detects games run through Wine or Proton remains to be studied.

</details>

## Development

Built with [Tauri 2](https://tauri.app), [Rust](https://www.rust-lang.org),
[Vue 3](https://vuejs.org), TypeScript and [Tailwind CSS 4](https://tailwindcss.com).

You need [Node.js](https://nodejs.org) 20 or later, [pnpm](https://pnpm.io) 8 and the
[Tauri prerequisites](https://tauri.app/start/prerequisites/), which include Rust.

```bash
pnpm install              # install the dependencies
pnpm build:runner:win     # build the simulation window…
pnpm copy:runner:win      # …and copy it into the application
pnpm tauri dev            # start the application
```

To build the final version, run `pnpm tauri build`.

| Folder | Content |
| --- | --- |
| `src/` | Interface: pages, components and shared state |
| `src/i18n/` | English and French texts |
| `src-tauri/` | Rust side of the application: files, processes, downloads |
| `src-win/` | Simulation window copied for each game |
| `.github/workflows/` | Checks and preparation of releases |

To add a language, follow the comment at the top of [`src/i18n/index.ts`](src/i18n/index.ts).

A more detailed guide is available in French: [Deploiement.md](Deploiement.md).

## Disclaimer

This software is provided to study how Discord detects games. Before using it, make
sure you understand the following:

- It is **against the [Discord Terms of Service](https://discord.com/terms)**.
- Your account may be limited, suspended or deleted.
- The software is provided **without any warranty**. Neither its authors nor its
  maintainers can be held responsible for the consequences of its use.
- Respect the rights of game publishers and of Discord's partners.

Discord is a trademark of Discord Inc. It is mentioned here for descriptive purposes only.

## Credits and license

Based on [discord-quest-completer](https://github.com/markterence/discord-quest-completer)
by Mark Terence Tiglao. This version is maintained by [firedave-dev](https://github.com/firedave-dev).

Distributed under the [MIT license](LICENSE).
