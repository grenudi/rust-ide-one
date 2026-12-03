# #:schema lines in linux-phone-oco, 2026-12-03

`grep -rh '^#:schema' --include='*.toml'` in linux-phone-oco (119 .toml files, 27 with a line):

- 13 part.schema.json (lab-tools main), 9 distro.schema.json, 2 declaration.schema.json, 1 install.schema.json: raw.githubusercontent.com/linux-phone-oco/lab-tools/main/osfact/schema/...
- 2 device.schema.json at a tag (lpoco-lab-v0.55.10, lpoco-lab-v0.53.2).
- surya-lab/device.toml, lab-tools/oco.toml, Cargo.toml: none.

lab-tools/osfact/schema holds composition, declaration, distro, install, part schemas; lab-tools/manifest/device.schema.json the device one. tad-engine and ideal-knowledge-base: no *.schema.json found. lab-tools, rust-ide-one and ideal-knowledge-base are public repositories (gh repo view), so the raw URLs need no token.
