#!/bin/bash
# The proof of the installed package (backlog rust-ide-arch-package), run as root in a clean Arch container holding
# this checkout at /src: a user with sudo runs the README's own install lines (packaging/test/install.sh, every
# question given its default answer), then the proofs (cargo test) run against what pacman installed. With a package
# file as $1 (a pull request's build), the lines install it in place of [grenudi]'s.
set -euo pipefail
# go: the proofs build upstream's bridge without our patches as their control (tests/common, bare_bridge_program)
pacman -Syu --noconfirm --needed sudo base-devel git go >/dev/null
pacman-key --init >/dev/null 2>&1
useradd -m prover
echo 'prover ALL=(ALL) NOPASSWD: ALL' > /etc/sudoers.d/prover
cp -r /src /home/prover/rust-ide-one && chown -R prover: /home/prover/rust-ide-one
if [ -n "${1:-}" ]; then
  # [grenudi] for the pieces, this build for rust-ide-one: the README's lines, the last one installing the file
  sed '$d' /home/prover/rust-ide-one/packaging/test/install.sh > /home/prover/lines.sh
  echo "sudo pacman -Syu && sudo pacman -U $1" >> /home/prover/lines.sh
else
  cp /home/prover/rust-ide-one/packaging/test/install.sh /home/prover/lines.sh
fi
chown prover: /home/prover/lines.sh
# yes ends by SIGPIPE when the lines are done: its own status is not the lines'
{ yes '' || true; } | sudo -Hu prover bash -euo pipefail /home/prover/lines.sh
pacman -Q rust-ide-one
# what a login session gives the user and the container does not: its runtime folder (the broker's socket lives there)
run=/run/user/$(id -u prover)
install -d -m 700 -o prover -g prover "$run"
sudo -Hu prover env XDG_RUNTIME_DIR="$run" bash -euo pipefail -c 'cd ~/rust-ide-one && cargo test --locked'
