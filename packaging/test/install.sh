curl -fsSL https://grenudi.github.io/arch-repository/key.asc -o /tmp/grenudi-repo.asc
sudo pacman-key --add /tmp/grenudi-repo.asc
sudo pacman-key --lsign-key 9D20247C632A47A6AEEA6753C388B6405FCCD5BE
# shellcheck disable=SC2016  # $arch is pacman's, not the shell's
printf '\n[grenudi]\nServer = https://grenudi.github.io/arch-repository/$arch\nSigLevel = Required\n' | sudo tee -a /etc/pacman.conf
sudo pacman -Syu rust-ide-one
