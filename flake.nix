# The composed Rust IDE: every version is pinned by flake.lock and nowhere else. Built at install
# (`nix run .#install`: nix build into the gc root named by install-root) and only run from what is installed.
{
  description = "rust-ide-one: Zed's rust-analyzer, and the bridge agents rename and navigate through";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";

  outputs = { self, nixpkgs }:
    let
      systems = [ "x86_64-linux" "aarch64-linux" ];
      each = f: nixpkgs.lib.genAttrs systems (system: f nixpkgs.legacyPackages.${system});
      root = nixpkgs.lib.removeSuffix "\n" (builtins.readFile ./plugin/install-root);
    in
    {
      packages = each (pkgs: rec {
        # rust-analyzer's user settings: settings/rust-analyzer.toml in the place rust-analyzer looks.
        ra-settings = pkgs.runCommand "rust-analyzer-settings" { } ''
          mkdir -p $out/rust-analyzer
          cp ${./settings/rust-analyzer.toml} $out/rust-analyzer/rust-analyzer.toml
        '';

        # The bridge as nixpkgs builds it, without our patches: the control proofs compare the patched one with.
        mcp-language-server-bare = pkgs.mcp-language-server;

        # The trial bridge (backlog rust-ide-bridge-trial): zeenix/rust-analyzer-mcp, not in nixpkgs. Not part of the
        # composition until a decision keeps it; the trial test builds it from here.
        rust-analyzer-mcp = pkgs.rustPlatform.buildRustPackage {
          pname = "rust-analyzer-mcp";
          version = "0.4.0";
          src = pkgs.fetchFromGitHub {
            owner = "zeenix";
            repo = "rust-analyzer-mcp";
            rev = "6b0e839d06017a5a5ac6b4e28a4a5bf389e53993";
            hash = "sha256-sNT1lIca4KEaKhwJS7nmACZ2TjiRKjnELfaO9Asn/Dc=";
          };
          cargoHash = "sha256-LcX9VO1ArCdiq5j57JB/Tkfw6pAl6QvckhzMRv5C5dA=";
          # Its tests start a real rust-analyzer.
          doCheck = false;
        };

        # The pinned rust-analyzer as nixpkgs builds it: the control a proof compares the wrapper with.
        rust-analyzer-bare = pkgs.rust-analyzer;

        # The one rust-analyzer every client starts: the pinned binary reading the one settings file.
        # XDG_CONFIG_HOME also reaches what rust-analyzer spawns (cargo, rustc): their own XDG config is
        # hidden - rust-analyzer has no settings-path option that avoids it (backlog rust-ide-effective-config).
        rust-analyzer = pkgs.writeShellApplication {
          name = "rust-ide-analyzer";
          text = ''
            XDG_CONFIG_HOME=${ra-settings} exec ${rust-analyzer-bare}/bin/rust-analyzer "$@"
          '';
        };

        # mcp-language-server with its open fixes carried: exit when its input closes (#140), rename
        # against fresh buffers (#141). Each is dropped when upstream merges it (backlog rust-ide-bridge-gaps).
        mcp-language-server = pkgs.mcp-language-server.overrideAttrs (old: {
          patches = (old.patches or [ ]) ++ [
            (pkgs.fetchpatch {
              name = "exit-when-input-closes-pr-140.patch";
              url = "https://github.com/isaacphi/mcp-language-server/commit/7eb5f2f3369797bb07aaa6ea9c651782c01b41dd.patch";
              hash = "sha256-XLDL7KU2vFl3XFwAwgnTQwGtRnvV4SL7Lax+TqZ5pes=";
            })
            (pkgs.fetchpatch {
              name = "fresh-buffers-before-rename-pr-141.patch";
              url = "https://github.com/isaacphi/mcp-language-server/commit/e212948bcbb7baab2e686f5e0ad4243efca5016c.patch";
              hash = "sha256-UkO12n9mKtrG84wFrk1piJzFTFvqTD+n/b8/RS24/Iw=";
            })
          ];
          # The patches carry integration tests that need a language server; dropped with the patches.
          doCheck = false;
        });

        # The bridge as the plugin's .mcp.json starts it: `rust-ide-bridge --workspace DIR`.
        bridge = pkgs.writeShellApplication {
          name = "rust-ide-bridge";
          text = ''
            exec ${mcp-language-server}/bin/mcp-language-server --lsp ${rust-analyzer}/bin/rust-ide-analyzer "$@"
          '';
        };

        # Zed's settings for the lab host: the wrapper's path, and no rust-analyzer option.
        zed-settings = pkgs.writeText "zed-settings.json" (builtins.toJSON (
          pkgs.lib.recursiveUpdate (builtins.fromJSON (builtins.readFile ./settings/zed.json))
            { lsp.rust-analyzer.binary.path = "${rust-analyzer}/bin/rust-ide-analyzer"; }
        ));

        # Zed, as nixpkgs builds it at the locked revision (an upstream stable release until the rhizcut, decision
        # 2026-12-02-zed-through-our-rhizcut).
        zed = pkgs.zed-editor;

        # The host's GPU, declared once in settings/host-gpu.json: its Vulkan driver manifest and the folder of its
        # userspace libraries. Their version must match the host's kernel module, so they are the host's, never ours;
        # the libraries nix's loader needs beside them (libglvnd, X11's) are nix's.
        hostGpu = builtins.fromJSON (builtins.readFile ./settings/host-gpu.json);
        gpuSupport = pkgs.lib.makeLibraryPath [ pkgs.libglvnd pkgs.libxcb pkgs.libx11 pkgs.libxext pkgs.libxau pkgs.libxdmcp ];

        # The one command the author runs: Zed with the composition's settings, in a data folder of its own
        # (--user-data-dir: database, extensions, logs and config there). Its settings.json is this build's
        # zed-settings, linked at every start: settings are changed in settings/, not in Zed's window.
        # Zed draws with the host GPU (research rust-ide-zed-gpu-measured): the host driver's manifest first, mesa's
        # software Vulkan after it as the fallback when the host has no such files (find links nothing then). LD_LIBRARY_PATH
        # reaches everything Zed starts - its terminals and tasks too - so nix's libX11 and libglvnd shadow the host's for
        # host programs run from there: a cost accepted for the GPU, not yet checked against any program.
        rust-ide-zed = pkgs.writeShellApplication {
          name = "rust-ide-zed";
          text = ''
            dir="''${XDG_DATA_HOME:-$HOME/.local/share}/rust-ide-one/zed"
            mkdir -p "$dir/config" "$dir/gpu"
            ln -sf ${zed-settings} "$dir/config/settings.json"
            find ${hostGpu.libs} -maxdepth 1 \( -name "libnvidia-*.so*" -o -name "libGLX_nvidia.so*" -o -name "libEGL_nvidia.so*" \) -exec ln -sf {} "$dir/gpu/" \;
            export VK_DRIVER_FILES="${hostGpu.icd}:${pkgs.mesa}/share/vulkan/icd.d/lvp_icd.${pkgs.stdenv.hostPlatform.uname.processor}.json"
            export LD_LIBRARY_PATH="$dir/gpu:${gpuSupport}''${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
            exec ${zed}/bin/zeditor --user-data-dir "$dir" "$@"
          '';
        };

        # What the install app puts in the gc root: the binaries every client starts.
        composition = pkgs.symlinkJoin {
          name = "rust-ide-one";
          paths = [ rust-analyzer bridge rust-ide-zed ];
          postBuild = "ln -s ${zed-settings} $out/zed-settings.json";
        };

        default = composition;
      });

      # The one declarer of the gc root: install-root, under the user's data home.
      apps = each (pkgs: {
        install = {
          type = "app";
          program = "${pkgs.writeShellApplication {
            name = "rust-ide-install";
            runtimeInputs = [ pkgs.nix ];
            text = ''
              place="''${XDG_DATA_HOME:-$HOME/.local/share}/${root}"
              mkdir -p "$(dirname "$place")"
              nix --extra-experimental-features 'nix-command flakes' build --out-link "$place" ${self}#composition
              bin="''${XDG_BIN_HOME:-$HOME/.local/bin}"
              mkdir -p "$bin"
              [ ! -e "$bin/rust-ide-zed" ] || [ -L "$bin/rust-ide-zed" ] || { echo "$bin/rust-ide-zed is a file of yours: not replaced"; exit 1; }
              ln -sfn "$place/bin/rust-ide-zed" "$bin/rust-ide-zed"
              echo "installed: $(readlink "$place")"
            '';
          }}/bin/rust-ide-install";
        };
      });
    };
}
