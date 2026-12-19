# Installing Soberium

<!-- description: Build Soberium from source and install it for the current user. -->
<!-- icon: download -->

Soberium can be installed by building it from source and copying its binaries,
icons and desktop entry into your home directory. Prebuilt AppImage and Flatpak
bundles are produced by the
[`Packaging` GitHub Actions workflow](../.github/workflows/packaging.yml) and
attached to `v*` releases. Only those two package formats are maintained; there
is no deb, rpm, AUR or Nix package for Soberium.

## What you need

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

The binaries live in `~/.local/libexec/soberium/`, and
`~/.local/bin/soberium` is a symlink to the launcher there. Keeping the
helpers in the same directory is what lets the launcher find `cordial-shell`
without extra configuration. Run `soberium` from a terminal or launch
**Soberium** from your application menu. The shortcuts and link handlers can
also be created or removed later in Settings → Integration.

## Configuration and data

- Settings: `~/.config/soberium/config.toml`
- Data (Rosemary, prefixes, logs, web-window state): `~/.local/share/quadra/`
- Cache: `~/.cache/quadra/`

The default backend is Cordial. Quadra's Rosemary data stays under the
`quadra` data directory, which is the launcher's existing data location.

## First run and backend

Choose the backend in **Settings → General**:

- **Cordial** (default) runs Roblox's official Android build directly on Linux
  and supports Roblox Player. If no build is installed yet, press **Install**
  in Soberium to download one with `cordial-shell --install-build`. Roblox
  Studio is not available with the Cordial backend.
- **Quadra** runs Roblox through the Rosemary runner and supports Roblox and
  Roblox Studio (x86_64 only). Quadra downloads its Rosemary runtime on first
  use.

If the Cordial backend cannot find `cordial-shell` next to the `soberium`
binary or on `PATH`, set `SOBERIUM_CORDIAL_SHELL` to the path of
`cordial-shell`.

## Flatpak and AppImage packaging

Soberium publishes into the shared `Night5449791` Flatpak remote on GitHub
Pages, like Cordial; it is not submitted to Flathub. The same remote hosts every
`io.github.Night5449791.*` app.

```bash
flatpak remote-add --if-not-exists Night5449791 \
  https://night5449791.github.io/flatpak/night5449791.flatpakrepo
flatpak install Night5449791 io.github.Night5449791.Soberium
```

The `packaging/` directory contains only the AppImage and Flatpak recipes:
- AppImage: `packaging/appimage/build-appimage.sh` writes
  `Soberium-v<version>-<arch>.AppImage` into `dist/appimage/` by default. It
  must run in an environment with GTK 4.18+, libadwaita 1.9+ and WebKitGTK 6.0;
  the workflow uses a Fedora 44 container for those libraries.
- Flatpak: `packaging/build-flatpak.sh` builds `io.github.Night5449791.Soberium` and
  writes `target/release/soberium.flatpak`. It needs `flatpak`,
  `flatpak-builder` and the Flathub remote for the GNOME SDK extensions.

Both builds include the `cordial-shell` and `cordial-run` helpers used by the
Cordial backend, plus `soberium` and `soberium-web-window`.
