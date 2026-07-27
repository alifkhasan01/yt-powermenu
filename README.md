# yt-powermenu

GUI power menu (Rust + GTK4) buat Hyprland/Niri: **Lock**, **Sleep**, **Logout**, **Reboot**, **Shutdown** — tinggal manggil script `yt-power` lo yang udah ada.

Styling pakai Catppuccin Mocha + JetBrains Mono Nerd Font, cocok sama rice yang udah lo pakai di Quickshell/Hyprlock.

## Fitur

- 5 tombol bulat: Lock, Sleep, Logout, Reboot, Shutdown
- Reboot & Shutdown minta konfirmasi dulu (pake `AlertDialog`) biar gak kepencet gak sengaja
- Navigasi keyboard: `Arrow Left/Right/Up/Down` buat pindah tombol
- `Esc` buat nutup window tanpa aksi apa-apa
- Window auto-nutup abis aksi non-destruktif (lock/sleep/logout) dijalankan
- Sleep otomatis lock dulu sebelum suspend
- Detek `hyprshutdown` otomatis buat logout/reboot/shutdown yang lebih mulus
- Focus-visible styling biar keyboard navigation kelihatan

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

- App ini built-in logic power management-nya langsung, gak dependen sama `yt-power` script. Tapi script `yt-power` tetap disertakan di repo ini kalau mau dipake standalone.
- Kalau mau ganti warna aksen tiap tombol, edit konstanta `CSS` di `src/main.rs` (udah pake variabel warna Catppuccin Mocha: blue, lavender, green, peach, red).
