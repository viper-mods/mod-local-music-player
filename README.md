# GTA VI Local Music Player Mod

A VIper mod for GTA VI that plays your own MP3 files from a local folder while driving in-game. No Spotify Premium, no internet connection needed — fully offline.

## Features
- 🎵 Plays MP3 files from a `music/` folder
- ⌨️ Keyboard hotkeys: numpad `/` (play/pause), `→` (next), `←` (prev), `↓` (stop)
- 🎮 Controller support: uses the game's `INPUT_CONTEXT` button (interact button)
- 📺 "Now Playing" notifications in-game
- 🔄 Auto-loops through all tracks
- 🌐 Fully offline — no API, no account, no Premium needed

## How it works
This mod uses the [VIper modding framework](https://gitlab.com/viper-mods-group/viper) and communicates with a Python companion bridge via files:

1. **In-game mod (Rust DLL)** — handles hotkeys, sends commands to the bridge
2. **Bridge (Python script)** — plays MP3s using Windows MCI, reports current track

## Requirements
- GTA VI (Xbox Series build 1.0.2.1) on PC
- [VIper](https://gitlab.com/viper-mods-group/viper) v0.2.12+
- Python 3.x
- Windows 10/11

## Installation
1. Download VIper from [GitLab releases](https://gitlab.com/viper-mods-group/viper/-/releases)
2. Extract `viper.exe` into your GTA VI game folder (`D:\XCL\` or wherever)
3. Copy `local_music.dll` into `<game folder>\mods\`
4. Copy `local-music-bridge.py` into `<game folder>\`
5. Create a `music\` folder in the game directory
6. Put your MP3 files in `<game folder>\music\`
7. Run `local-music-bridge.py` (keep it running)
8. Run `viper.exe` → click Play

## Controls
| Key/Button | Action |
|---|---|
| Numpad `/` or Context button | Play / Pause |
| `→` (Right Arrow) | Next track |
| `←` (Left Arrow) | Previous track |
| `↓` (Down Arrow) | Stop |

## Building from source
`Cargo.toml` takes VIper from GitHub, pinned by commit, so the mod builds on its own:

```sh
# Build the mod DLL (from the repository root)
rustup target add x86_64-pc-windows-msvc
cargo build --release --locked
# -> target/x86_64-pc-windows-msvc/release/local_music.dll

# The bridge is Python - no build needed
python local-music-bridge.py
```

## Credits
- **VIper modding framework** by [viper-community](https://gitlab.com/viper-mods-group/viper) (GPL-3.0) — the mod loader, Rust SDK, and patcher
- **Spotify Radio mod** by viper-community — original IPC protocol and mod structure that this mod is based on
- **VIctory** (Xbox emulator) by [Marvisak](https://github.com/Marvisak/VIctory) and [trustno1-coder](https://github.com/trustno1-coder/VIctory-NVIDIA)
- **rpf9-audio** by [jaylikesbunda](https://github.com/jaylikesbunda/rpf9-audio) — audio format research
- **AWC_from_RPF9_Extractor** by [Albotterin](https://github.com/Albotterin/AWC_from_RPF9_Extractor) — audio extraction research
- **GTA VI** by Rockstar Games / Take-Two Interactive

Keys can be rebound in the VIper launcher's Key Bindings. VIper has no main-keyboard `/` key yet,
so play/pause defaults to numpad `/`.

## Legal
This mod contains no game code, data, or assets. You need your own legally obtained copy of GTA VI. Not affiliated with, endorsed by, or sponsored by Rockstar Games or Take-Two Interactive.

## Support

[![Buy Me a Coffee](https://img.shields.io/badge/Buy%20Me%20a%20Coffee-whovswho80g-yellow?style=for-the-badge&logo=buymeacoffee&logoColor=white)](https://buymeacoffee.com/whovswho80g)

**Buy Me a Coffee:** https://buymeacoffee.com/whovswho80g

## Releasing

The VIper store builds every release of the mod DLL from this repository on GitHub Actions. Bump
`version` in `Cargo.toml`, add a `## v<version>` section to `CHANGELOG.md`, and merge the change
into `main` through a pull request. See
[docs/mod-repos.md](https://github.com/viper-community/viper/blob/main/docs/mod-repos.md).
Don't edit `.github/` or `CODEOWNERS`: they come from the VIper template.

## License
GPL-3.0-or-later (same as VIper)


