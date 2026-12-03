# The display, measured 2026-12-03 on the lab machine

From the shell of a session (read only):

- `XDG_SESSION_TYPE=wayland`, `WAYLAND_DISPLAY=wayland-1`, `DISPLAY=:0` (Xwayland), `XDG_CURRENT_DESKTOP=KDE`.
- `xrdb -query`: `Xft.dpi: 96`.
- `kscreen-doctor -j`: output HDMI-A-2, size 1920x1080, `sizeMM` 527 x 296, `scale` 1, mode 1920x1080@144.
- 1920 px / 527 mm * 25.4 = 92.5 dpi; the diagonal is 604 mm = 23.8 inches.
- The composition's Zed settings (`~/.local/share/rust-ide-one/zed/config/settings.json`) hold `auto_update` and the rust-analyzer path only: no font or scale setting, so Zed's defaults hold: buffer 15 px, UI 16 px, line height comfortable.
- Zed's log (same data folder) says: GPU GTX 1080, NVIDIA 580.196.07.
- Points at 92.5 dpi: px * 72 / 92.5, so 15 px = 11.7 pt, 16 px = 12.5 pt. Consolas 10 pt at 96 dpi = 13.3 px.
