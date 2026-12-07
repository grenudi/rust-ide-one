<!-- Generated from data/ by tad. Do not edit by hand. -->

# Subjects

<a id="editor"></a>
### The editor (Zed, through our rhizcut)

What
: Zed as the IDE's face, forked as grenudi/zed and kept by a rhizoid cutting: upstream followed, our patches carried


<a id="agent-bridge"></a>
### The agent bridge

What
: How a session reaches the engines: the editor's agent protocol (ACP) and its language-server proxy, and the interim ways (mcp-language-server, Claude Code's LSP tool)


<a id="language-server"></a>
### rust-analyzer

What
: rust-analyzer itself: its version and the one set of settings the editor and the bridge both read


<a id="composition"></a>
### The composition

What
: rust-ide-one as one declared whole: which editor, language server and bridges, at which versions, built how, where it runs and how the author opens it


<a id="ide-features"></a>
### What makes it a proper IDE

What
: The list of features a proper IDE has, with Visual Studio for C# as the reference: what we have, the gaps and who closes them (the features table, FEATURES.md)


<a id="ide-languages"></a>
### The languages the composition's files use

What
: Nix, Makefile, TOML, JSON, YAML, Markdown, shell, Rust: the best free server for each and how the composition pins it


<a id="ide-schemas"></a>
### Schemas for config files

What
: JSON Schema completion and error marks for TOML and other config files: who owns each format's schema and who wires it


<a id="ide-scale"></a>
### The IDE's scale on the display

What
: How big Zed draws on this machine's display, who decides it, and the rule from the display's own size


<a id="ide-fonts"></a>
### The IDE's font

What
: The free monospace fonts compared for compact, dense code, the default and the narrower alternative


<a id="ide-agents-use"></a>
### Every agent works through the IDE

What
: Which sessions load the plugin, whether agents open a Zed window the author can watch, and how every agent that works on code gets the IDE


<a id="ide-threads"></a>
### Agents as threads in one Zed

What
: Builders and code-touching agents run as ACP threads inside a warm Zed per project in focus, sharing its one rust-analyzer, instead of desktop sessions beside the IDE


<a id="ide-kernel-tools"></a>
### Kernel tools in the IDE

What
: Where each Linux kernel tool (clangd, checkpatch, sparse, smatch, Coccinelle, dtbs_check, cscope, Elixir, b4) belongs: the IDE, the skills or a lane's checks


<a id="arch-package"></a>
### rust-ide-one as an Arch package

What
: How rust-ide-one reaches an Arch machine: a pacman package that declares its needs, its setup and teardown, published signed
