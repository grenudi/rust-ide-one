<!-- Generated from data/ by tad. Do not edit by hand. -->

# Links

### Row 1

Part
: flake

Touches
: built-composition

How
: is built into, by nix build into the gc root


### Row 2

Part
: built-composition

Touches
: rust-analyzer

How
: holds the binary of


### Row 3

Part
: built-composition

Touches
: bridge

How
: holds the binary of


### Row 4

Part
: plugin

Touches
: bridge

How
: starts, through its launcher, from the built composition


### Row 5

Part
: plugin

Touches
: claude-lsp-tool

How
: declares rust-analyzer for, in lspServers


### Row 6

Part
: agent-session

Touches
: plugin

How
: loads


### Row 7

Part
: agent-session

Touches
: bridge

How
: asks over MCP; its end ends it


### Row 8

Part
: agent-session

Touches
: claude-lsp-tool

How
: asks


### Row 9

Part
: bridge

Touches
: rust-analyzer

How
: starts and speaks LSP to


### Row 10

Part
: claude-lsp-tool

Touches
: rust-analyzer

How
: starts and speaks LSP to


### Row 11

Part
: rust-analyzer

Touches
: ra-settings

How
: reads


### Row 12

Part
: rust-analyzer

Touches
: toolchain

How
: runs cargo check and expands macros with


### Row 13

Part
: rust-analyzer

Touches
: target-dir

How
: builds checks into


### Row 14

Part
: zed

Touches
: zed-remote-server

How
: opens the lab project through


### Row 15

Part
: zed-remote-server

Touches
: rust-analyzer

How
: starts and speaks LSP to


### Row 16

Part
: author

Touches
: zed

How
: works in


### Row 17

Part
: pin-move

Touches
: flake

How
: changes flake.lock of
