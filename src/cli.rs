use crate::hid::KeyboardClient;
use crate::keymap::{KEYS, find_key};
use crate::protocol::{DEFAULT_USERD, LightMode, PollingRate, ProfileConfig, Rgb, parse_userd};
use anyhow::{Context, Result, bail};
use clap::{Parser, Subcommand};
use std::fs;
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(
    name = "redragon-k551",
    about = "Controlador y configurador Linux para Redragon K551RGB-1 V2 (Español LatAm — GUI + CLI)"
)]
pub struct Cli {
    /// Usar teclado simulado en memoria si no hay hardware conectado o faltan permisos
    #[arg(long, global = true)]
    pub mock: bool,

    #[command(subcommand)]
    pub command: Option<Commands>,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Abrir la interfaz gráfica de escritorio (por defecto sin subcomandos)
    Gui,

    /// Leer y mostrar el perfil activo, iluminación y datos del teclado
    Status,

    /// Listar los 15 modos RGB, teclas LatAm (105) y preajustes integrados
    List,

    /// Cambiar el perfil activo en el teclado (1..3)
    Profile {
        #[arg(value_parser = clap::value_parser!(u8).range(1..=3))]
        profile: u8,
    },

    /// Configurar modo RGB, brillo, velocidad, dirección, color o arcoíris
    Light {
        /// Perfil 1..3 (por defecto el perfil activo)
        #[arg(long, value_parser = clap::value_parser!(u8).range(1..=3))]
        profile: Option<u8>,
        /// Número de modo (1..13, 18, 20) o nombre (ej. "respiracion", "coastal", "breathing")
        #[arg(long)]
        mode: Option<String>,
        /// Brillo (0..5)
        #[arg(long, value_parser = clap::value_parser!(u8).range(0..=5))]
        brightness: Option<u8>,
        /// Velocidad de animación (0..5, 5 = más rápida)
        #[arg(long, value_parser = clap::value_parser!(u8).range(0..=5))]
        speed: Option<u8>,
        /// Invertir dirección de la animación
        #[arg(long)]
        reverse: Option<bool>,
        /// Color RGB estático hexadecimal (ej. ff0055); desactiva arcoíris automáticamente
        #[arg(long)]
        color: Option<String>,
        /// Activar o desactivar modo arcoíris / multicolor
        #[arg(long)]
        rainbow: Option<bool>,
        /// Bloquear tecla Windows
        #[arg(long)]
        win_lock: Option<bool>,
    },

    /// Ajustar tasa de sondeo USB (125, 250, 500, 1000 Hz)
    Rate {
        #[arg(long, value_parser = clap::value_parser!(u8).range(1..=3))]
        profile: Option<u8>,
        hz: u16,
    },

    /// Definir colores RGB por tecla (cambia al modo 20 / Coastal salvo que pases --keep-mode)
    Keys {
        #[arg(long, value_parser = clap::value_parser!(u8).range(1..=3))]
        profile: Option<u8>,
        /// Rellenar todas las teclas con este color hex antes de aplicar pares individuales
        #[arg(long)]
        fill: Option<String>,
        /// Mantener el modo actual en lugar de cambiar al modo 20 (Coastal)
        #[arg(long)]
        keep_mode: bool,
        /// Pares TECLA=RRGGBB, ej. W=00ff00 Ñ=ff0000 "<>=00ffff" Espacio=ffffff
        #[arg(value_name = "TECLA=RRGGBB")]
        pairs: Vec<String>,
    },

    /// Aplicar un preajuste integrado (fps, mmo, moba, rts) o archivo .userd
    Preset {
        #[arg(long, value_parser = clap::value_parser!(u8).range(1..=3))]
        profile: Option<u8>,
        /// Nombre del preajuste (fps, mmo, moba, rts, customize1..6) o ruta a un .userd
        name_or_path: String,
    },

    /// Exportar configuración de perfiles a JSON
    Dump {
        #[arg(long)]
        output: Option<PathBuf>,
    },

    /// Restaurar configuración de perfiles desde JSON
    Restore {
        input: PathBuf,
    },

    /// Imprimir la regla udev necesaria para acceso USB HID sin root
    UdevRule,
}

pub fn run_cli(cli: Cli) -> Result<()> {
    let cmd = cli.command.expect("checked by main");
    if matches!(cmd, Commands::UdevRule) {
        print!("{}", include_str!("../99-redragon-k551.rules"));
        return Ok(());
    }
    if matches!(cmd, Commands::List) {
        println!("=== Modos de Iluminación ===");
        for m in LightMode::ALL {
            println!("  {:2} : {}", *m as u8, m.name());
        }
        println!("\n=== Preajustes por Tecla Integrados ===");
        for p in parse_userd(DEFAULT_USERD) {
            let active = p.leds.values().filter(|c| **c != Rgb::new(0, 0, 0)).count();
            println!("  {} ({active} teclas encendidas)", p.name);
        }
        println!("\n=== Nombres de Teclas LatAm ({} teclas ISO) ===", KEYS.len());
        let labels: Vec<&str> = KEYS.iter().map(|k| k.label).collect();
        println!("  {}", labels.join(", "));
        return Ok(());
    }

    let mut client = if cli.mock {
        KeyboardClient::open_mock()
    } else {
        KeyboardClient::open_real()?
    };

    match cmd {
        Commands::Status => {
            let state = client.read_state()?;
            println!(
                "Dispositivo: {} ({:04x}:{:04x}){}",
                client.spec().name,
                client.spec().vid,
                client.spec().pid,
                if client.is_mock() { " [SIMULADO]" } else { "" }
            );
            println!("Perfil activo: {}", state.active_profile + 1);
            for (i, p) in state.profiles.iter().enumerate() {
                println!(
                    "Perfil {}: modo={} ({}), brillo={}/5, velocidad={}/5, dir={}, arcoíris={}, color={}, sondeo={}Hz",
                    i + 1,
                    p.mode() as u8,
                    p.mode().name(),
                    p.brightness(),
                    p.speed_ui(),
                    if p.direction_reversed() { "inv" } else { "norm" },
                    p.rainbow(),
                    p.color().to_hex(),
                    p.polling_rate().hz()
                );
            }
        }
        Commands::Profile { profile } => {
            client.set_active_profile((profile - 1) as usize)?;
            println!("Cambiado al Perfil {profile}");
        }
        Commands::Light {
            profile,
            mode,
            brightness,
            speed,
            reverse,
            color,
            rainbow,
            win_lock,
        } => {
            let state = client.read_state()?;
            let idx = profile.map(|p| (p - 1) as usize).unwrap_or(state.active_profile);
            let mut cfg = state.profiles[idx].clone();
            if let Some(m) = mode {
                cfg.set_mode(LightMode::from_str_or_id(&m)?);
            }
            if let Some(b) = brightness {
                cfg.set_brightness(b);
            }
            if let Some(s) = speed {
                cfg.set_speed_ui(s);
            }
            if let Some(rev) = reverse {
                cfg.set_direction_reversed(rev);
            }
            if let Some(c) = color {
                cfg.set_color(Rgb::from_hex(&c)?);
                if rainbow.is_none() {
                    cfg.set_rainbow(false);
                }
            }
            if let Some(rb) = rainbow {
                cfg.set_rainbow(rb);
            }
            if let Some(wl) = win_lock {
                cfg.set_win_lock(wl);
            }
            client.write_profile(idx, &cfg)?;
            println!(
                "Perfil {} actualizado: modo={} ({}), brillo={}/5, velocidad={}/5, arcoíris={}, color={}",
                idx + 1,
                cfg.mode() as u8,
                cfg.mode().name(),
                cfg.brightness(),
                cfg.speed_ui(),
                cfg.rainbow(),
                cfg.color().to_hex()
            );
            if cfg.mode() == LightMode::CoastalCustom {
                let lit = state.per_key_leds[idx]
                    .iter()
                    .filter(|c| **c != Rgb::new(0, 0, 0))
                    .count();
                if lit == 0 {
                    println!(
                        "Nota: el mapa RGB por tecla del Perfil {} está todo apagado (#000000); usá `preset` o `keys` para asignar colores.",
                        idx + 1
                    );
                } else {
                    println!("El mapa RGB por tecla del Perfil {} tiene {lit} teclas encendidas.", idx + 1);
                }
            }
        }
        Commands::Rate { profile, hz } => {
            let state = client.read_state()?;
            let idx = profile.map(|p| (p - 1) as usize).unwrap_or(state.active_profile);
            let rate = PollingRate::from_hz(hz)?;
            client.set_polling_rate(idx, rate)?;
            println!("Tasa de sondeo del Perfil {} ajustada a {} Hz", idx + 1, rate.hz());
        }
        Commands::Keys {
            profile,
            fill,
            keep_mode,
            pairs,
        } => {
            let state = client.read_state()?;
            let idx = profile.map(|p| (p - 1) as usize).unwrap_or(state.active_profile);
            let mut leds = state.per_key_leds[idx].clone();
            if let Some(fill_hex) = fill {
                let c = Rgb::from_hex(&fill_hex)?;
                leds.fill(c);
            }
            for pair in pairs {
                let Some((kname, hex)) = pair.split_once('=') else {
                    bail!("Se esperaba TECLA=RRGGBB, se recibió {pair:?}");
                };
                let key = find_key(kname).with_context(|| format!("Tecla desconocida {kname:?}"))?;
                let c = Rgb::from_hex(hex)?;
                if key.led_index < leds.len() {
                    leds[key.led_index] = c;
                }
            }
            client.write_per_key_leds(idx, &leds)?;
            if !keep_mode {
                client.set_mode(idx, LightMode::CoastalCustom)?;
            }
            println!("RGB por tecla aplicado al Perfil {}", idx + 1);
        }
        Commands::Preset {
            profile,
            name_or_path,
        } => {
            let state = client.read_state()?;
            let idx = profile.map(|p| (p - 1) as usize).unwrap_or(state.active_profile);
            let path = PathBuf::from(&name_or_path);
            let (presets, wanted_name) = if path.is_file() {
                let txt = fs::read_to_string(&path)
                    .with_context(|| format!("No se pudo leer {}", path.display()))?;
                (parse_userd(&txt), None)
            } else {
                (parse_userd(DEFAULT_USERD), Some(name_or_path.clone()))
            };

            let preset = if let Some(name) = wanted_name {
                presets
                    .into_iter()
                    .find(|p| p.name.trim().eq_ignore_ascii_case(name.trim()))
                    .with_context(|| format!("Preajuste {name:?} no encontrado"))?
            } else {
                presets.into_iter().next().context("No hay preajustes en el archivo")?
            };

            let mut leds = vec![Rgb::new(0, 0, 0); client.spec().led_count];
            for (led_idx, color) in &preset.leds {
                if *led_idx < leds.len() {
                    leds[*led_idx] = *color;
                }
            }
            client.write_per_key_leds(idx, &leds)?;
            client.set_mode(idx, LightMode::CoastalCustom)?;
            println!(
                "Preajuste '{}' aplicado al Perfil {} (modo 20 Coastal)",
                preset.name,
                idx + 1
            );
        }
        Commands::Dump { output } => {
            let state = client.read_state()?;
            let json = serde_json::to_string_pretty(&state.profiles)?;
            if let Some(out) = output {
                fs::write(&out, json)?;
                println!("Perfiles guardados en {}", out.display());
            } else {
                println!("{json}");
            }
        }
        Commands::Restore { input } => {
            let txt = fs::read_to_string(&input)?;
            let profiles: Vec<ProfileConfig> = serde_json::from_str(&txt)?;
            for (i, p) in profiles.iter().take(3).enumerate() {
                client.write_profile(i, p)?;
            }
            println!(
                "Se restauraron {} perfiles desde {}",
                profiles.len().min(3),
                input.display()
            );
        }
        Commands::Gui | Commands::List | Commands::UdevRule => unreachable!(),
    }
    Ok(())
}
