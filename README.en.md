> 🌐 **Language / Idioma:** [Español](README.md) | **English**

# K551RGB-1 V2 — Linux Controller (Rust GUI + CLI)

Native Linux controller (GUI and CLI) for the **Redragon K551RGB-1 V2 (Mitra)** mechanical keyboard (`320f:5000` / `0c45:5004`), featuring a **Latin American Spanish (ISO 105-key)** layout and a Spanish-language UI.

## Screenshots

![Main live view — Mode 1: Go with the stream](docs/screenshots/main-live.png)

*Main window connected via USB HID (`320f:5000`), showing the Latin American ISO 105-key layout and real-time animated preview.*

![Per-key RGB painter — Mode 20: Coastal](docs/screenshots/coastal-per-key.png)

*Per-key RGB painter (**Mode 20 — Coastal**) with the `FPS` preset loaded in hardware-free simulation mode (`--mock`).*

## Features
- **Native USB HID protocol** over `hidraw` (`usage_page = 0xFF1C`, `usage = 0x0092`, 64-byte Report ID `0x04` packets with 16-bit checksum).
- **Graphical User Interface (`eframe` / `egui`)**:
  - Dark theme inspired by the original software (without brand logos), with an embedded application icon and `app_id` support for Wayland/X11.
  - Interactive **Latin American Spanish (ISO 105-key)** keyboard view with `Ñ`, `< >`, `} ]`, `¿ ¡`, L-shaped ISO `Enter`, and an optional **US ANSI (104-key)** layout switcher.
  - Real-time animated preview of the **15 active lighting modes** (`1..13`, `18`, `20`).
  - Per-key RGB painter (**Mode 20 — Coastal**) + built-in presets (`FPS`, `MMO`, `MOBA`, `RTS`).
  - Profile selector (`1..3`), brightness, speed, direction, color/rainbow mode, Windows key lock, and USB polling rate (`125..1000 Hz`).
- **Full CLI**: `status`, `list`, `profile`, `light`, `rate`, `keys`, `preset`, `dump`, `restore`, `udev-rule`, plus `--mock` mode for hardware-free testing.

## Build Requirements
- Rust (`cargo` / `rustc` 1.85+ recommended, 2024 edition)
- On Linux: `libudev` development headers and standard graphics runtime dependencies (`libudev-dev` / `systemd-libs`, OpenGL/Wayland/X11 at runtime).

## Build and Install from Source
```bash
git clone <repository-url>
cd redragon-k551-rs
cargo build --release
```

### USB HID Permissions (`udev`, one-time setup)
To access the keyboard without `sudo`:
```bash
sudo cp 99-redragon-k551.rules /etc/udev/rules.d/
sudo udevadm control --reload-rules && sudo udevadm trigger
```

## Quick Usage
```bash
# Launch graphical interface
./target/release/redragon-k551

# CLI examples
./target/release/redragon-k551 status
./target/release/redragon-k551 list
./target/release/redragon-k551 profile 1
./target/release/redragon-k551 light --mode breathing --brightness 5 --speed 3 --color ff0055
./target/release/redragon-k551 rate 1000
./target/release/redragon-k551 preset fps
./target/release/redragon-k551 keys --fill 101010 W=00ff00 A=00ff00 S=00ff00 D=00ff00 Ñ=ff0088 Space=ffffff
```

## License
[MIT](LICENSE)
