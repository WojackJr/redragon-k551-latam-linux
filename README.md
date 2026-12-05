> 🌐 **Idioma / Language:** **Español** | [English](README.en.md)

# K551RGB-1 V2 — Controlador Linux (Rust GUI + CLI)

Controlador nativo para Linux (interfaz gráfica y CLI) del teclado mecánico **Redragon K551RGB-1 V2 (Mitra)** (`320f:5000` / `0c45:5004`), con distribución **Español Latinoamericano (ISO 105 teclas)** e interfaz en español.

## Capturas

![Vista principal conectada — Modo 1: Seguir la corriente](docs/screenshots/main-live.png)

*Vista principal con teclado conectado vía USB HID (`320f:5000`), distribución ISO LatAm de 105 teclas y vista previa animada en tiempo real.*

![Pintor RGB por tecla — Modo 20: Coastal](docs/screenshots/coastal-per-key.png)

*Pintor RGB por tecla (**Modo 20 — Coastal**) con preajuste `FPS` cargado y modo simulación (`--mock`) sin hardware.*

## Características
- **Protocolo USB HID nativo** sobre `hidraw` (`usage_page = 0xFF1C`, `usage = 0x0092`, paquetes de 64 bytes Report ID `0x04` con checksum de 16 bits).
- **Interfaz gráfica (`eframe` / `egui`)**:
  - Estética oscura inspirada en el software original (sin logos de marca), con ícono integrado y soporte `app_id` para Wayland/X11.
  - Teclado interactivo **Español Latinoamericano (ISO 105 teclas)** con `Ñ`, `< >`, `} ]`, `¿ ¡`, `Enter` ISO en forma de L y selector opcional **US ANSI (104)**.
  - Vista previa animada en tiempo real de los **15 modos activos** (`1..13`, `18`, `20`).
  - Pintor RGB por tecla (**Modo 20 — Coastal**) + preajustes integrados (`FPS`, `MMO`, `MOBA`, `RTS`).
  - Selector de perfiles `1..3`, brillo, velocidad, dirección, color/arcoíris, bloqueo de tecla Windows y tasa de sondeo USB (`125..1000 Hz`).
- **CLI completo**: `status`, `list`, `profile`, `light`, `rate`, `keys`, `preset`, `dump`, `restore`, `udev-rule` y modo `--mock` para pruebas sin hardware.

## Requisitos de compilación
- Rust (`cargo` / `rustc` 1.85+ recomendado, edición 2024)
- En Linux: cabeceras de desarrollo de `libudev` y dependencias gráficas estándar (`libudev-dev` / `systemd-libs`, OpenGL/Wayland/X11 en tiempo de ejecución).

## Compilar e instalar desde el código fuente
```bash
git clone <url-del-repositorio>
cd redragon-k551-rs
cargo build --release
```

### Permisos USB HID (`udev`, una sola vez)
Para acceder al teclado sin `sudo`:
```bash
sudo cp 99-redragon-k551.rules /etc/udev/rules.d/
sudo udevadm control --reload-rules && sudo udevadm trigger
```

## Uso rápido
```bash
# Abrir interfaz gráfica
./target/release/redragon-k551

# Ejemplos por consola (CLI)
./target/release/redragon-k551 status
./target/release/redragon-k551 list
./target/release/redragon-k551 profile 1
./target/release/redragon-k551 light --mode respiracion --brightness 5 --speed 3 --color ff0055
./target/release/redragon-k551 rate 1000
./target/release/redragon-k551 preset fps
./target/release/redragon-k551 keys --fill 101010 W=00ff00 A=00ff00 S=00ff00 D=00ff00 Ñ=ff0088 Espacio=ffffff
```

## Licencia
[MIT](LICENSE)
