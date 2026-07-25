# yt-powermenu

GUI power menu (Rust + GTK4) buat Hyprland/Niri: **Lock**, **Sleep**, **Reboot**, **Shutdown** — tinggal manggil script `yt-power` lo yang udah ada.

Styling pakai Catppuccin Mocha + JetBrains Mono Nerd Font, cocok sama rice yang udah lo pakai di Quickshell/Hyprlock.

## Fitur

- 4 tombol bulat: Lock, Sleep, Reboot, Shutdown
- Reboot & Shutdown minta konfirmasi dulu (pake `AlertDialog`) biar gak kepencet gak sengaja
- `Esc` buat nutup window tanpa aksi apa-apa
- Window auto-nutup abis aksi non-destruktif (lock/sleep) dijalankan
- Cari binary `yt-power` otomatis: PATH dulu → `~/.local/bin` → `/usr/local/bin` → `/usr/bin`

## Instalasi

1. Install script `yt-power` (udah disertakan di folder ini) ke PATH:

   ```bash
   install -Dm755 yt-power ~/.local/bin/yt-power
   ```

   Pastikan `~/.local/bin` ada di `$PATH`.

2. Build & install GUI-nya:

   ```bash
   cargo build --release
   install -Dm755 target/release/yt-powermenu ~/.local/bin/yt-powermenu
   ```

## Dependency sistem (Arch)

```bash
sudo pacman -S gtk4
```

`yt-power` sendiri butuh `hyprlock` (buat lock) dan opsional `hyprshutdown` (buat animasi shutdown/reboot yang lebih rapi, auto ke-detect kalau ada).

## Integrasi ke Niri

```kdl
binds {
    Mod+Escape { spawn "yt-powermenu"; }
}

window-rule {
    match app-id="com.ytpower.menu"
    open-floating true
}
```

## Integrasi ke Hyprland

```
bind = $mainMod, Escape, exec, yt-powermenu
windowrulev2 = float, class:^(com.ytpower.menu)$
windowrulev2 = center, class:^(com.ytpower.menu)$
```

## Catatan

- App ini cuma manggil `yt-power -l/-s/-r/-p`, jadi logic power management tetap sepenuhnya di script bash lo — GUI ini murni front-end tombol.
- Kalau mau ganti warna aksen tiap tombol, edit konstanta `CSS` di `src/main.rs` (udah pake variabel warna Catppuccin Mocha: blue, lavender, peach, red).
