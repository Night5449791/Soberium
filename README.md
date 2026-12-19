<p align="center">
  <img src="crates/soberium/data/soberium.svg" alt="Soberium" width="140">
</p>

# Soberium

A native Linux launcher for Roblox and Roblox Studio, built with GTK4 and
libadwaita. Soberium can use either the **Cordial** backend, which runs
Roblox's official Android build directly on Linux, or the **Quadra** backend,
which runs Roblox through the Rosemary runner.

GPL-3.0-or-later. The GTK4/libadwaita launcher in `crates/soberium` is derived
from Quadra and is licensed under MIT; see [`crates/soberium/LICENSE`](crates/soberium/LICENSE).

## Features

- **Backend selection**: choose Cordial or Quadra in Settings → General.
  Cordial runs Roblox builds directly and supports Roblox Player. Quadra uses
  Rosemary and supports Roblox and Roblox Studio (x86_64 only).
- **Home**: launch Roblox or Roblox Studio, view playtime and live logs, and
  keep Soberium running in the background with a system tray icon.
- **Servers**: server history, joining by game ID or `roblox.com` link, and a
  preferred region.
- **Customization**: built-in themes, imported CSS themes, custom background
  images and animations, interface fonts, Roblox cursor presets, custom fonts,
  death sounds and old character sounds.
- **Mods**: replace Roblox files from a user mods directory, with crash
  protection and the ability to set overrides aside.
- **Performance and tweaks**: FastFlags with import/export and an allowlist,
  environment variables, launch wrapper, MangoHud, GPU selection, CPU core
  limits, display sync and refresh rate, telemetry blocking, and web-window and
  compositing options.
- **Integration**: Discord Rich Presence, application menu shortcuts for
  Soberium, Roblox and Roblox Studio, and handlers for `roblox://`,
  `roblox-studio://`, `.rbxl` and `.rbxlx` files.
- **Diagnostics**: hardware report and a one-click diagnostics archive.
- **Command line**: `--roblox`, `--studio`, `--hardware-report`,
  `--collect-diagnostics [folder]`, and direct `LINK` or `PLACE FILE`
  arguments.

## Requirements

- Linux with GTK 4.18+ and libadwaita 1.9+
- Rust 1.85+ (the launcher crates use edition 2024)
- For the web-window binary: WebKitGTK 6.0 and libsoup 3
- For the Cordial backend: the `cordial-shell` and `cordial-run` helpers
  built from this repository, placed next to the `soberium` binary or
  available on `PATH` (`SOBERIUM_CORDIAL_SHELL` can also point to
  `cordial-shell`)
- The Quadra backend downloads its own Rosemary runtime on first use

## Build from source

```bash
git clone https://github.com/Night5449791/Soberium.git
cd Soberium

cargo build --release -p soberium -p soberium-web-window
cargo build --release -p cordial-shell -p cordial-runtime
```

The release binaries are `target/release/soberium`,
`target/release/soberium-web-window`, `target/release/cordial-shell` and
`target/release/cordial-run`.

## Install for the current user

```bash
LIBEXEC="$HOME/.local/libexec/soberium"
install -d "$LIBEXEC" "$HOME/.local/bin"
install -m755 \
  target/release/soberium \
  target/release/soberium-web-window \
  target/release/cordial-shell \
  target/release/cordial-run \
  "$LIBEXEC/"
ln -sfn ../libexec/soberium/soberium "$HOME/.local/bin/soberium"

for icon in crates/soberium/data/icons/hicolor/*/apps/io.github.Night5449791.Soberium.png; do
  size="${icon#crates/soberium/data/icons/hicolor/}"
  install -Dm644 "$icon" "$HOME/.local/share/icons/hicolor/$size"
done
install -Dm644 crates/soberium/data/soberium.svg \
  "$HOME/.local/share/icons/hicolor/scalable/apps/io.github.Night5449791.Soberium.svg"
install -Dm644 crates/soberium/data/io.github.Night5449791.Soberium.desktop \
  "$HOME/.local/share/applications/io.github.Night5449791.Soberium.desktop"
sed -i "s|^Exec=.*|Exec=$LIBEXEC/soberium|" \
  "$HOME/.local/share/applications/io.github.Night5449791.Soberium.desktop"
gtk-update-icon-cache -q -t -f "$HOME/.local/share/icons/hicolor"
update-desktop-database -q "$HOME/.local/share/applications"
```

Run `soberium` from a terminal or launch **Soberium** from your application
menu. The shortcuts and link handlers can also be created or removed later in
Settings → Integration.

## Packaging

Only two package builds are maintained: AppImage and Flatpak. The
[`Packaging` workflow](.github/workflows/packaging.yml) builds both on standard
GitHub-hosted runners, which are free for public repositories. Pushing a `v*`
tag attaches both files to the GitHub release; manual runs and pull requests
upload them as workflow artifacts.

- AppImage: `packaging/appimage/build-appimage.sh` (uses a Fedora 44 container
  for GTK 4.18+, libadwaita 1.9+ and WebKitGTK 6.0)
- Flatpak: `packaging/build-flatpak.sh` (needs `flatpak`, `flatpak-builder` and
  the Flathub remote for the GNOME SDK extensions)

Soberium is not submitted to Flathub. Like Cordial, it publishes its own
Flatpak OSTree remote on GitHub Pages. All `io.github.Night5449791.*` apps
share one remote, `Night5449791`:

```bash
flatpak remote-add --if-not-exists Night5449791 \
  https://night5449791.github.io/flatpak/night5449791.flatpakrepo
flatpak install Night5449791 io.github.Night5449791.Soberium
```

The remote is published from the
[`Night5449791/flatpak`](https://github.com/Night5449791/flatpak) repository;
dispatch its workflow with a Soberium ref to publish a build.

## Configuration and data

- Settings: `~/.config/soberium/config.toml`
- Data (Rosemary, prefixes, logs, web-window state): `~/.local/share/quadra/`
- Cache: `~/.cache/quadra/`

The default backend is Cordial. Quadra's Rosemary data stays under the
`quadra` data directory, which is the launcher's existing data location.

## Credits and licence

Soberium builds on the [Cordial](https://github.com/luohoa97/cordial) runtime
by luohoa97 and contributors (GPL-3.0-or-later) and on the
[Quadra](https://github.com/QuadraHQ/quadra) launcher interface by QuadraHQ and
contributors (MIT). Upstream notices and third-party attributions are kept in
[`NOTICE`](NOTICE) and [`THIRD-PARTY-NOTICES.md`](THIRD-PARTY-NOTICES.md).

Roblox and Roblox Studio are trademarks of Roblox Corporation. Soberium is not
affiliated with or endorsed by Roblox Corporation.
