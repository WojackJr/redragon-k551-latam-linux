# K551RGB-1 V2 — Controlador Linux (Español Latinoamérica)

Aplicación nativa en Rust (GUI + CLI) para teclados mecánicos **Redragon K551RGB-1 V2** (`320f:5000` / `0c45:5004`) con distribución **Español Latinoamericano (ISO 105)**.

## Instalación rápida (recomendada, incluye ícono en Wayland/X11)
```bash
chmod +x install.sh redragon-k551
./install.sh
```

## Permisos USB HID (una sola vez en cada PC)
Para usar sin `sudo`, instalá la regla udev y reconectá el teclado (o recargá udev):
```bash
sudo cp 99-redragon-k551.rules /etc/udev/rules.d/
sudo udevadm control --reload-rules && sudo udevadm trigger
```

## Uso directo sin instalar
- Interfaz gráfica: `./redragon-k551`
- Consola (CLI): `./redragon-k551 --help`
- Ver estado: `./redragon-k551 status`
- Modo 20 (Coastal / RGB por tecla): `./redragon-k551 preset fps` o `./redragon-k551 keys W=00ff00 Ñ=ff0000`
