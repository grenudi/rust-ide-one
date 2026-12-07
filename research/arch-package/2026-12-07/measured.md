# rust-ide-one against the osctrl-arch way, measured 2026-12-07

What this folder holds: the measurements behind research `arch-package-how-it-stands` - the composition's pieces,
the version the flake pins (nix eval at flake.lock's nixpkgs, locked 2026-12-01) and what Arch offers the same day
(`pacman -Si` on the lab machine, CachyOS repositories included; the AUR RPC for what pacman lacks).

| Piece (settings/languages.json or flake) | Flake pin | Arch, 2026-12-07 | AUR |
|---|---|---|---|
| zed (zed-editor) | 1.30.2 | extra 1.31.0-1 | - |
| rust-analyzer | 2026-11-23 | 20261130 (cachyos-extra-v3; extra has it too) | - |
| mcp-language-server, three patches carried | 0.1.1 | not in repos | 0.1.1-2, unpatched |
| tombi | 1.11.3 | 1.11.4 | - |
| nil | 2026-07-23 | not in repos | not found |
| json (vscode-langservers-extracted) | - | extra vscode-json-languageserver 1.136.0 | vscode-langservers-extracted 4.10.0 |
| yaml-language-server | - | extra 1.24.0 | - |
| marksman | - | 20260208 | - |
| bash-language-server + shellcheck | - | extra 5.6.0, 0.12.0 | - |
| clangd (clang) | - | 23.1.5 | - |
| dts-lsp | 0.1.7 | not in repos | not found |
| kconfig-lsp | 0.4.0 | not in repos | not found |
| checkmake (lint) | 0.3.2 | not in repos | 0.3.2-1 |
| fonts: Iosevka, Iosevka Aile, JetBrains Mono, Lilex | - | extra ttc-iosevka, ttc-iosevka-aile, ttf-jetbrains-mono, ttf-lilex | - |
| mesa (software Vulkan), sqlite | - | in repos | - |

Arch is at or ahead of the pin for every piece both have. Five pieces are in no binary repository: the patched
bridge, nil, dts-lsp, kconfig-lsp, checkmake.

## Against the osctrl-arch way

| What osctrl-arch does | rust-ide-one today |
|---|---|
| depends= lists every runtime need; pacman satisfies them | no pacman declaration: ~20 programs come from the nix store, a second owner beside pacman (zed and rust-analyzer are installed twice on this machine) |
| units, sysusers, tmpfiles installed under /usr/lib by the package; osctrl.target turns setup on and off | the pin-move user units linked from the gc root by the install app; the timer enabled by a hand-made link in timers.target.wants |
| removing the package removes everything it put down | no teardown: nothing removes the links in ~/.local/bin, ~/.local/share/fonts, ~/.config/systemd/user or the gc root |
| a clean-container install test in CI | proofs run against a staging install on the lab; CI checks the base only (tad.yml) |
| signed pacman repository through the conveyor | none |

Costs the nix way carries that an Arch package does not: settings/host-gpu.json and LD_LIBRARY_PATH so nix's Zed
finds the host's Vulkan (shadowing the host's libX11 for every program Zed starts), and a store beside pacman.
