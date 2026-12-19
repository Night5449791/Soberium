# Soberium

<!-- description: A native GTK4/libadwaita launcher for Roblox and Roblox Studio, with Cordial and Quadra backends. -->

Soberium is a native Linux launcher for Roblox and Roblox Studio, built with
GTK4 and libadwaita. It can use either the **Cordial** backend, which runs
Roblox's official Android build directly on Linux, or the **Quadra** backend,
which runs Roblox through the Rosemary runner. Cordial is the default backend
and supports Roblox Player; Quadra supports Roblox and Roblox Studio (x86_64
only). Switch between them in Settings → General.

Installing and running Soberium is covered in the
[Soberium README](../README.md) and in
[Installing Soberium](install.md). These pages cover the launcher, its Cordial
backend, and how to build on it.

Soberium's documentation and much of its code is built on the
[Cordial](https://github.com/luohoa97/cordial) runtime by luohoa97 and
contributors (GPL-3.0-or-later) and the
[Quadra](https://github.com/QuadraHQ/quadra) launcher interface by QuadraHQ and
contributors (MIT). Many technical pages and ADRs here describe the bundled
Cordial runtime and backend.

<!-- cards -->
- [Status](status.md): What works in Soberium's Cordial backend today, what is partly working, and what is broken.
- [Plugins](plugins-overview.md): Small programs that add features to Cordial, such as Discord status or FastFlag presets.
- [Asset overrides](asset-overrides.md): Replace the app's own textures, fonts and interface images, without modifying any files.
- [Writing a plugin](plugin-development.md): From an empty folder to a working plugin, and the full API reference.
- [Cordial releases](releases/v0.27.0.md): Historical Cordial runtime release notes and what is still broken in each version.
<!-- /cards -->

Bugs and feature requests for Soberium go on
[GitHub](https://github.com/Night5449791/Soberium/issues). Questions and
reports for the bundled Cordial runtime can also go to the
[Cordial issue tracker](https://github.com/luohoa97/cordial/issues).
