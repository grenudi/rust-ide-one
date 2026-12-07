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
            # Ours, not upstream's yet: the bridge sends `initialized` twice, which strict servers (nil) take for a protocol
            # error and exit on; a later send, after its handlers are registered, is the one kept (item rust-ide-bridge-gaps).
            ./packaging/arch/mcp-language-server/one-initialized.patch
            # Ours: a request rust-analyzer answers ContentModified (a change arrived while it computed) is asked again.
            ./packaging/arch/mcp-language-server/ask-again-when-content-modified.patch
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

        # The one table of file kinds (settings/languages.json): Zed's settings below are composed from it, the front
        # reads the same file (compiled into it) and the plugin's .lsp.json is rendered from it. Each server gets one
        # installed wrapper, rust-ide-ls-NAME, that runs the pinned package with its own arguments, so every client starts
        # it the same way and sends it no arguments or options of its own.
        languages = builtins.fromJSON (builtins.readFile ./settings/languages.json);
        serverPackage = s: if s.package == "rust-analyzer-wrapper" then rust-analyzer else pkgs.${s.package};
        serverWrappers = pkgs.lib.mapAttrs (name: s: pkgs.writeShellApplication {
          name = "rust-ide-ls-${name}";
          runtimeInputs = map (n: pkgs.${n}) (s.needs or [ ]);
          text = ''
            exec ${serverPackage s}/bin/${s.binary} ${pkgs.lib.escapeShellArgs s.args} "$@"
          '';
        }) languages.servers;
        lintPrograms = pkgs.lib.mapAttrs (_: l: "${pkgs.${l.package}}/bin/${l.binary}") languages.lints;

        # What the front is told: the bridge, each server's wrapper, each lint's program.
        front-config = pkgs.writeText "rust-ide-front.json" (builtins.toJSON {
          mcp_language_server = "${mcp-language-server}/bin/mcp-language-server";
          servers = pkgs.lib.mapAttrs (name: w: "${w}/bin/rust-ide-ls-${name}") serverWrappers;
          lints = lintPrograms;
        });

        # Zed's side of the table: each server's wrapper as its binary (no arguments of Zed's own), the language-server
        # order and the extension where the table names them. rust-analyzer keeps its own entry below.
        zedFromTable = {
          lsp = pkgs.lib.mapAttrs' (name: s: pkgs.lib.nameValuePair s.zed.name {
            binary = { path = "${serverWrappers.${name}}/bin/rust-ide-ls-${name}"; arguments = [ ]; };
          }) (pkgs.lib.filterAttrs (name: s: name != "rust-analyzer" && !(s.zed.agents_only or false)) languages.servers);
          languages = pkgs.lib.mapAttrs' (_: s: pkgs.lib.nameValuePair s.zed.language { language_servers = s.zed.language_servers; })
            (pkgs.lib.filterAttrs (_: s: s.zed ? language) languages.servers);
          # Zed installs these itself at its start, so it never suggests one: each kind's grammar extension and each
          # server's own (Zed's setting takes ids only, never a version: the rung-1 limit, recorded as limit zed-extension-versions).
          auto_install_extensions = pkgs.lib.listToAttrs (map (id: pkgs.lib.nameValuePair id true) (pkgs.lib.unique (
            (map (k: k.zed_extension) (builtins.filter (k: k ? zed_extension) languages.kinds))
            ++ (map (s: s.zed.extension) (builtins.filter (s: s.zed ? extension) (builtins.attrValues languages.servers)))
          )));
        };

        # Zed's settings for the lab host: the wrapper's path, and no rust-analyzer option.
        zed-settings = pkgs.writeText "zed-settings.json" (builtins.toJSON (
          pkgs.lib.foldl' pkgs.lib.recursiveUpdate (builtins.fromJSON (builtins.readFile ./settings/zed.json)) [
            zedFromTable
            { lsp.rust-analyzer.binary.path = "${rust-analyzer}/bin/rust-ide-analyzer"; }
          ]
        ));

        # Zed, as nixpkgs builds it at the locked revision (an upstream stable release until the rhizcut, decision
        # 2026-12-02-zed-through-our-rhizcut).
        zed = pkgs.zed-editor;

        # The host's GPU, declared once in settings/host-gpu.json: its Vulkan driver manifest and the folder of its
        # userspace libraries. Their version must match the host's kernel module, so they are the host's, never ours;
        # the libraries nix's loader needs beside them (libglvnd, X11's) are nix's.
        hostGpu = builtins.fromJSON (builtins.readFile ./settings/host-gpu.json);
        gpuSupport = pkgs.lib.makeLibraryPath [ pkgs.libglvnd pkgs.libxcb pkgs.libx11 pkgs.libxext pkgs.libxau pkgs.libxdmcp ];

        # The fonts of the try-out (FEATURES.md): installed for the user by the install app (a link under
        # ~/.local/share/fonts), found by fontconfig. Lilex is also bundled in Zed.
        fonts = pkgs.symlinkJoin {
          name = "rust-ide-fonts";
          paths = [ pkgs.iosevka (pkgs.iosevka-bin.override { variant = "Aile"; }) pkgs.jetbrains-mono pkgs.lilex ];
        };

        # What the launcher is told: one JSON file, the launcher's whole declaration from the flake.
        rust-ide-zed-config = pkgs.writeText "rust-ide-zed.json" (builtins.toJSON {
          zed = "${zed}/bin/zeditor";
          settings = "${zed-settings}";
          host_icd = hostGpu.icd;
          host_libs = hostGpu.libs;
          software_icd = "${pkgs.mesa}/share/vulkan/icd.d/lvp_icd.${pkgs.stdenv.hostPlatform.uname.processor}.json";
          support_libs = gpuSupport;
          sqlite3 = "${pkgs.sqlite}/bin/sqlite3";
          scale = builtins.fromJSON (builtins.readFile ./settings/scale.json);
          desktop = builtins.fromJSON (builtins.readFile ./settings/desktop.json);
          fonts = { lilex = "Lilex"; iosevka = "Iosevka"; iosevka-aile = "Iosevka Aile"; jetbrains-mono = "JetBrains Mono"; };
        });

        # Two Rust programs (src/), one package. rust-ide-zed is the one command the author runs: Zed with the composition's settings in a data
        # folder of its own, the font asked for, the size the display's own data gives, on the host GPU. rust-ide-front is the
        # MCP server the plugin starts (src/front.rs): it answers at once and starts the bridge for a Rust project only when a
        # session works in one.
        # LD_LIBRARY_PATH reaches everything Zed starts - its terminals and tasks too - so nix's libX11 and libglvnd
        # shadow the host's for host programs run from there: a cost accepted for the GPU, not yet checked.
        rust-ide-zed = pkgs.rustPlatform.buildRustPackage {
          pname = "rust-ide-zed";
          version = "0.0.0";
          src = pkgs.lib.fileset.toSource {
            root = ./.;
            fileset = pkgs.lib.fileset.unions [ ./Cargo.toml ./Cargo.lock ./src ./settings/scale.json ./settings/desktop.json ./settings/languages.json ./tests/fixtures ];
          };
          cargoLock.lockFile = ./Cargo.lock;
          nativeBuildInputs = [ pkgs.makeWrapper ];
          # The unit tests read settings/scale.json and a captured EDID, both in the source above.
          postInstall = ''
            wrapProgram $out/bin/rust-ide-zed --set-default RUST_IDE_ZED_CONFIG ${rust-ide-zed-config}
            wrapProgram $out/bin/rust-ide-front --set-default RUST_IDE_FRONT_CONFIG ${front-config}
            wrapProgram $out/bin/rust-ide-broker --set-default RUST_IDE_FRONT_CONFIG ${front-config}
          '';
        };

        # The weekly pin move (decision 2026-12-03-pin-move-weekly, the author's yes): a branch from main with
        # `nix flake update`, a staging install into a folder of its own (XDG_* pointed away, so the real install and
        # the author's links are not touched), the proofs run against that install, and `land` only when they pass;
        # then the real install is replaced from the landed main. A failing proof stops the job (the unit fails, its
        # log is in the journal) and nothing lands. One-off glue: commands in order, no parsing.
        pin-move = pkgs.writeShellApplication {
          name = "rust-ide-pin-move";
          runtimeInputs = [ pkgs.git pkgs.nix ];
          text = ''
            export AGENT_NAME=rust-ide-one-builder.pin-move
            # shellcheck disable=SC1091
            . "$HOME/Projects/grenudi/ideal-agent/scripts/agent-env"
            cd "$HOME/Projects/grenudi/rust-ide-one"
            branch "builder/pin-move-$(date +%F-%H%M)"
            here="$PWD"
            nix --extra-experimental-features 'nix-command flakes' flake update
            git diff --quiet flake.lock && { echo "the pins are current: nothing to move"; cd "$HOME"; git -C "$HOME/Projects/grenudi/rust-ide-one" worktree remove --force "$here"; exit 0; }
            stage="$AGENT_BUILD/pin-move-stage"
            ( export XDG_DATA_HOME="$stage/data" XDG_BIN_HOME="$stage/bin" XDG_CONFIG_HOME="$stage/config"
              nix --extra-experimental-features 'nix-command flakes' run .#install
              cargo test )
            git commit -q flake.lock -m "build: the weekly pin move (nix flake update), proofs green on a staging install"
            land
            nix --extra-experimental-features 'nix-command flakes' run --refresh github:grenudi/rust-ide-one#install
          '';
        };

        # The user units for it, kept by the composition and linked by the install app; enabling the timer is the
        # one command `systemctl --user enable --now rust-ide-pin-move.timer`.
        pin-move-service = pkgs.writeText "rust-ide-pin-move.service" ''
          [Unit]
          Description=Move rust-ide-one's pins (nix flake update) when the proofs pass on the result
          [Service]
          Type=oneshot
          ExecStart=%h/.local/share/${root}/bin/rust-ide-pin-move
        '';
        pin-move-timer = pkgs.writeText "rust-ide-pin-move.timer" ''
          [Unit]
          Description=Move rust-ide-one's pins, every week
          [Timer]
          OnCalendar=Mon 07:00
          RandomizedDelaySec=30m
          Persistent=true
          [Install]
          WantedBy=timers.target
        '';

        # What the install app puts in the gc root: the binaries every client starts.
        composition = pkgs.symlinkJoin {
          name = "rust-ide-one";
          paths = [ rust-analyzer bridge rust-ide-zed fonts pin-move ] ++ pkgs.lib.attrValues serverWrappers ++ map (l: pkgs.${l.package}) (pkgs.lib.attrValues languages.lints);
          postBuild = ''
            ln -s ${zed-settings} $out/zed-settings.json
            mkdir -p $out/share/systemd/user
            ln -s ${pin-move-service} $out/share/systemd/user/rust-ide-pin-move.service
            ln -s ${pin-move-timer} $out/share/systemd/user/rust-ide-pin-move.timer
          '';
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
              data="''${XDG_DATA_HOME:-$HOME/.local/share}"
              mkdir -p "$data/fonts"
              ln -sfn "$place/share/fonts" "$data/fonts/rust-ide-one"
              units="''${XDG_CONFIG_HOME:-$HOME/.config}/systemd/user"
              mkdir -p "$units"
              ln -sfn "$place/share/systemd/user/rust-ide-pin-move.service" "$units/rust-ide-pin-move.service"
              ln -sfn "$place/share/systemd/user/rust-ide-pin-move.timer" "$units/rust-ide-pin-move.timer"
              # The timer is enabled by a link of our own in timers.target.wants, pointing at the unit link above (never at
              # a store path, which a later garbage collection would leave dangling); systemd is told only for the real
              # install, a staging one having its own XDG_CONFIG_HOME.
              mkdir -p "$units/timers.target.wants"
              ln -sfn "$units/rust-ide-pin-move.timer" "$units/timers.target.wants/rust-ide-pin-move.timer"
              if [ -z "''${XDG_CONFIG_HOME:-}" ]; then
                systemctl --user daemon-reload
                systemctl --user start rust-ide-pin-move.timer
              fi
              echo "installed: $(readlink "$place")"
            '';
          }}/bin/rust-ide-install";
        };
      });
    };
}
