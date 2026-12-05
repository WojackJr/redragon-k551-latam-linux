use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Supported USB VID/PID pairs verified in `FUN_00436070`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeviceSpec {
    pub vid: u16,
    pub pid: u16,
    pub name: &'static str,
    pub keymap_bytes: usize,
    pub led_count: usize,
}

pub const SUPPORTED_DEVICES: &[DeviceSpec] = &[
    DeviceSpec {
        vid: 0x320f,
        pid: 0x5000,
        name: "Redragon K551RGB-1 V2 (Evision)",
        keymap_bytes: 0x200,
        led_count: 0x80,
    },
    DeviceSpec {
        vid: 0x0c45,
        pid: 0x5004,
        name: "Redragon K551RGB-1 V2 (Sonix)",
        keymap_bytes: 0x17a,
        led_count: 0x7e,
    },
];

pub const VENDOR_USAGE_PAGE: u16 = 0xff1c;
pub const VENDOR_USAGE: u16 = 0x0092;
pub const REPORT_ID: u8 = 0x04;
pub const PACKET_SIZE: usize = 64;
pub const CHUNK_DATA_SIZE: usize = 56; // 0x38
pub const RGB_CHUNK_SIZE: usize = 54; // 0x36 (18 keys * 3 bytes)
pub const PROFILE_COUNT: usize = 3;
pub const PROFILE_STRIDE: usize = 0x2a; // 42 bytes
pub const GLOBAL_CONFIG_LEN: usize = 0x2c; // 44 bytes
pub const LED_PROFILE_STRIDE: usize = 0x200;

/// Embedded default preset file (`FPS`, `MMO`, `MOBA`, `RTS`, `CUSTOMIZE1..6`).
pub const DEFAULT_USERD: &str = include_str!("../assets/UserDengColor_0.userd");

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    pub fn from_hex(s: &str) -> Result<Self> {
        let hex = s.trim().trim_start_matches('#');
        if hex.len() != 6 {
            bail!("Expected 6-digit hex color (e.g. ff00aa), got {s:?}");
        }
        let r = u8::from_str_radix(&hex[0..2], 16).context("Invalid red hex")?;
        let g = u8::from_str_radix(&hex[2..4], 16).context("Invalid green hex")?;
        let b = u8::from_str_radix(&hex[4..6], 16).context("Invalid blue hex")?;
        Ok(Self { r, g, b })
    }

    pub fn to_hex(self) -> String {
        format!("#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
    }
}

pub const PRESET_COLORS: &[(&str, Rgb)] = &[
    ("Rojo Coral", Rgb::new(235, 99, 30)),
    ("Rojo Puro", Rgb::new(255, 0, 0)),
    ("Naranja", Rgb::new(255, 128, 0)),
    ("Amarillo", Rgb::new(255, 255, 0)),
    ("Verde", Rgb::new(0, 255, 0)),
    ("Cian", Rgb::new(0, 255, 255)),
    ("Azul", Rgb::new(0, 0, 255)),
    ("Violeta", Rgb::new(180, 0, 255)),
    ("Blanco", Rgb::new(255, 255, 255)),
];

/// Supported RGB lighting modes (`language.ini` `[MODE]` and `FUN_0041dee0`, excluding 14..=17).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum LightMode {
    GoWithTheStream = 1,
    CloudsFly = 2,
    WindingPaths = 3,
    TheTrialOfLight = 4,
    Breathing = 5,
    NormallyOn = 6,
    PassWithoutTrace = 7,
    RippleGraff = 8,
    FastRunWithoutTrace = 9,
    SnowWinterJasmine = 10,
    FlowersBlooming = 11,
    SwiftAction = 12,
    Hurricane = 13,
    FastAndTheFurious = 18,
    CoastalCustom = 20,
}

impl LightMode {
    pub const ALL: &'static [LightMode] = &[
        Self::GoWithTheStream,
        Self::CloudsFly,
        Self::WindingPaths,
        Self::TheTrialOfLight,
        Self::Breathing,
        Self::NormallyOn,
        Self::PassWithoutTrace,
        Self::RippleGraff,
        Self::FastRunWithoutTrace,
        Self::SnowWinterJasmine,
        Self::FlowersBlooming,
        Self::SwiftAction,
        Self::Hurricane,
        Self::FastAndTheFurious,
        Self::CoastalCustom,
    ];

    pub fn from_u8(v: u8) -> Option<Self> {
        Self::ALL.iter().copied().find(|m| *m as u8 == v)
    }

    pub fn from_str_or_id(s: &str) -> Result<Self> {
        let q = s.trim();
        if let Ok(n) = q.parse::<u8>() {
            return Self::from_u8(n)
                .with_context(|| format!("Modo de iluminación desconocido: {n} (válidos: 1..13, 18, 20)"));
        }
        let low = q.to_lowercase().replace(['_', '-'], " ");
        Self::ALL
            .iter()
            .copied()
            .find(|m| {
                let en = m.name_en().to_lowercase();
                let es = m.name().to_lowercase();
                es == low || es.contains(&low) || en == low || en.contains(&low)
            })
            .with_context(|| format!("Modo de iluminación desconocido: {s:?}"))
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::GoWithTheStream => "Seguir la corriente (Go with the stream)",
            Self::CloudsFly => "Nubes volando (Clouds fly)",
            Self::WindingPaths => "Caminos sinuosos (Winding paths)",
            Self::TheTrialOfLight => "Prueba de luz (The trial of light)",
            Self::Breathing => "Respiración (Breathing)",
            Self::NormallyOn => "Encendido fijo (Normally on)",
            Self::PassWithoutTrace => "Pasar sin rastro (Pass without trace)",
            Self::RippleGraff => "Ondas al pulsar (Ripple graff)",
            Self::FastRunWithoutTrace => "Carrera sin rastro (Fast run)",
            Self::SnowWinterJasmine => "Nieve de jazmín (Snow winter jasmine)",
            Self::FlowersBlooming => "Flores abriéndose (Flowers blooming)",
            Self::SwiftAction => "Acción rápida (Swift action)",
            Self::Hurricane => "Huracán (Hurricane)",
            Self::FastAndTheFurious => "Rápido y furioso (Fast & Furious)",
            Self::CoastalCustom => "Coastal (Personalizado por tecla)",
        }
    }

    pub fn name_en(self) -> &'static str {
        match self {
            Self::GoWithTheStream => "Go with the stream",
            Self::CloudsFly => "Clouds fly",
            Self::WindingPaths => "Winding paths",
            Self::TheTrialOfLight => "The trial of light",
            Self::Breathing => "Breathing",
            Self::NormallyOn => "Normally on",
            Self::PassWithoutTrace => "Pass without trace",
            Self::RippleGraff => "Ripple graff",
            Self::FastRunWithoutTrace => "Fast run without trace",
            Self::SnowWinterJasmine => "Snow winter jasmine",
            Self::FlowersBlooming => "Flowers blooming",
            Self::SwiftAction => "Swift action",
            Self::Hurricane => "Hurricane",
            Self::FastAndTheFurious => "Fast and the Furious",
            Self::CoastalCustom => "Coastal (Custom Per-Key)",
        }
    }

    /// Modes that allow choosing a custom color / toggling rainbow (`FUN_004225e0`).
    pub fn supports_color(self) -> bool {
        matches!(
            self,
            Self::GoWithTheStream
                | Self::CloudsFly
                | Self::WindingPaths
                | Self::Breathing
                | Self::NormallyOn
                | Self::PassWithoutTrace
                | Self::RippleGraff
                | Self::FastRunWithoutTrace
                | Self::SnowWinterJasmine
                | Self::Hurricane
        )
    }

    pub fn supports_rainbow(self) -> bool {
        self.supports_color()
    }

    /// Modes that support direction left/right or inward/outward (`FUN_004225e0`).
    pub fn supports_direction(self) -> bool {
        matches!(
            self,
            Self::GoWithTheStream
                | Self::CloudsFly
                | Self::WindingPaths
                | Self::SwiftAction
                | Self::FastAndTheFurious
        )
    }

    /// Modes whose LEDs stay off until a key is pressed (`FUN_004199a0`).
    pub fn is_reactive(self) -> bool {
        matches!(
            self,
            Self::PassWithoutTrace | Self::RippleGraff | Self::FastRunWithoutTrace
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum PollingRate {
    Hz125 = 0,
    Hz250 = 1,
    Hz500 = 2,
    Hz1000 = 3,
}

impl PollingRate {
    pub const ALL: &'static [PollingRate] = &[
        Self::Hz125,
        Self::Hz250,
        Self::Hz500,
        Self::Hz1000,
    ];

    pub fn from_u8(v: u8) -> Self {
        match v {
            0 => Self::Hz125,
            1 => Self::Hz250,
            2 => Self::Hz500,
            _ => Self::Hz1000,
        }
    }

    pub fn from_hz(hz: u16) -> Result<Self> {
        match hz {
            125 => Ok(Self::Hz125),
            250 => Ok(Self::Hz250),
            500 => Ok(Self::Hz500),
            1000 => Ok(Self::Hz1000),
            _ => bail!("Invalid polling rate {hz} Hz (valid: 125, 250, 500, 1000)"),
        }
    }

    pub fn hz(self) -> u16 {
        match self {
            Self::Hz125 => 125,
            Self::Hz250 => 250,
            Self::Hz500 => 500,
            Self::Hz1000 => 1000,
        }
    }
}

/// 42-byte (`0x2a`) per-profile configuration block (`FUN_00424470`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProfileConfig {
    #[serde(with = "serde_profile_bytes")]
    pub raw: [u8; PROFILE_STRIDE],
}

mod serde_profile_bytes {
    use super::PROFILE_STRIDE;
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    pub fn serialize<S: Serializer>(bytes: &[u8; PROFILE_STRIDE], s: S) -> Result<S::Ok, S::Error> {
        bytes.as_slice().serialize(s)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<[u8; PROFILE_STRIDE], D::Error> {
        let vec = Vec::<u8>::deserialize(d)?;
        vec.try_into().map_err(|v: Vec<u8>| {
            serde::de::Error::invalid_length(v.len(), &"42 bytes")
        })
    }
}

impl Default for ProfileConfig {
    fn default() -> Self {
        let mut raw = [0u8; PROFILE_STRIDE];
        raw[0] = LightMode::GoWithTheStream as u8;
        raw[1] = 4; // brightness 4/5
        raw[2] = 2; // speed 2 (middle)
        raw[3] = 0; // direction
        raw[4] = 1; // rainbow on
        raw[5] = 0;
        raw[6] = 255;
        raw[7] = 0;
        raw[8] = 8;
        Self { raw }
    }
}

impl ProfileConfig {
    pub fn from_bytes(bytes: &[u8]) -> Result<Self> {
        if bytes.len() < PROFILE_STRIDE {
            bail!(
                "ProfileConfig requires {PROFILE_STRIDE} bytes, got {}",
                bytes.len()
            );
        }
        let mut raw = [0u8; PROFILE_STRIDE];
        raw.copy_from_slice(&bytes[..PROFILE_STRIDE]);
        Ok(Self { raw })
    }

    pub fn mode(&self) -> LightMode {
        LightMode::from_u8(self.raw[0]).unwrap_or(LightMode::GoWithTheStream)
    }

    pub fn set_mode(&mut self, mode: LightMode) {
        self.raw[0] = mode as u8;
    }

    /// Brightness `0..=5`.
    pub fn brightness(&self) -> u8 {
        self.raw[1].min(5)
    }

    pub fn set_brightness(&mut self, b: u8) {
        self.raw[1] = b.min(5);
    }

    /// UI speed `0..=5` (hardware byte at `+0x02` is inverted `5 - ui_speed` per `FUN_004190f0`).
    pub fn speed_ui(&self) -> u8 {
        5u8.saturating_sub(self.raw[2].min(5))
    }

    pub fn set_speed_ui(&mut self, speed: u8) {
        self.raw[2] = 5u8.saturating_sub(speed.min(5));
    }

    /// Raw direction byte: `0x00` or `0xff` (`FUN_0041ff50` / `FUN_00420050`).
    pub fn direction_reversed(&self) -> bool {
        self.raw[3] != 0
    }

    pub fn set_direction_reversed(&mut self, rev: bool) {
        self.raw[3] = if rev { 0xff } else { 0x00 };
    }

    pub fn rainbow(&self) -> bool {
        self.raw[4] != 0
    }

    pub fn set_rainbow(&mut self, rainbow: bool) {
        self.raw[4] = u8::from(rainbow);
    }

    pub fn color(&self) -> Rgb {
        Rgb::new(self.raw[5], self.raw[6], self.raw[7])
    }

    pub fn set_color(&mut self, c: Rgb) {
        self.raw[5] = c.r;
        self.raw[6] = c.g;
        self.raw[7] = c.b;
    }

    pub fn polling_rate(&self) -> PollingRate {
        PollingRate::from_u8(self.raw[0x0f])
    }

    pub fn set_polling_rate(&mut self, rate: PollingRate) {
        self.raw[0x0f] = rate as u8;
    }

    pub fn win_lock(&self) -> bool {
        self.raw[0x13] != 0
    }

    pub fn set_win_lock(&mut self, locked: bool) {
        self.raw[0x13] = u8::from(locked);
    }
}

/// Wire commands (`pkt[3]`) from `FUN_00441100`..`FUN_00442290`.
#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Command {
    BeginTx = 0x01,
    EndTx = 0x02,
    ReadGlobalConfig = 0x03,
    WriteGlobalConfig = 0x04,
    ReadMemory = 0x05,
    WriteMemory = 0x06,
    ReadKeymap = 0x07,
    WriteKeymap = 0x08,
    ReadMacros = 0x09,
    WriteMacros = 0x0a,
    ReadFactoryMatrix = 0x0f,
    ReadPerKeyRgb = 0x10,
    WritePerKeyRgb = 0x11,
}

/// Build a 64-byte HID output report with Report ID `0x04` and 16-bit LE byte-sum checksum.
pub fn build_packet(cmd: Command, len: u8, offset: u16, payload: &[u8]) -> Result<[u8; PACKET_SIZE]> {
    if payload.len() > CHUNK_DATA_SIZE {
        bail!(
            "Payload too large ({} > {CHUNK_DATA_SIZE})",
            payload.len()
        );
    }
    let mut pkt = [0u8; PACKET_SIZE];
    pkt[0] = REPORT_ID;
    pkt[3] = cmd as u8;
    pkt[4] = len;
    pkt[5] = (offset & 0xff) as u8;
    pkt[6] = (offset >> 8) as u8;
    pkt[7] = 0;
    pkt[8..8 + payload.len()].copy_from_slice(payload);

    let sum: u16 = pkt[3..].iter().map(|&b| b as u16).sum();
    pkt[1] = (sum & 0xff) as u8;
    pkt[2] = (sum >> 8) as u8;
    Ok(pkt)
}

/// Verify checksum of a received packet or check firmware busy/error status (`rx[7] != 0xff && != 0xfe`).
pub fn response_ok(rx: &[u8]) -> bool {
    rx.len() >= 8 && rx[7] != 0xff && rx[7] != 0xfe
}

/// Parsed `.userd` per-key preset collection (e.g. `FPS`, `MMO`, `MOBA`, `RTS`).
#[derive(Debug, Clone)]
pub struct UserdPreset {
    pub name: String,
    /// Map from `led_index` (0..127) to RGB color.
    pub leds: BTreeMap<usize, Rgb>,
}

/// Parse a Windows `UserDengColor_*.userd` file into named per-key RGB presets.
pub fn parse_userd(content: &str) -> Vec<UserdPreset> {
    let mut mode_names: BTreeMap<usize, String> = BTreeMap::new();
    let mut mode_leds: BTreeMap<usize, BTreeMap<usize, Rgb>> = BTreeMap::new();
    let mut section = String::new();

    for raw_line in content.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with(';') {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            section = line[1..line.len() - 1].to_string();
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        let k = k.trim();
        let v = v.trim();
        if section.eq_ignore_ascii_case("MODENAME") {
            if let Ok(idx) = k.parse::<usize>() {
                mode_names.insert(idx, v.to_string());
            }
        } else if let Some(rest) = section.strip_prefix("Mode") {
            if let Ok(mode_idx) = rest.parse::<usize>() {
                if let Ok(led_idx) = k.parse::<usize>() {
                    let parts: Vec<&str> = v.split(',').map(|s| s.trim()).collect();
                    if parts.len() >= 4 {
                        let off = parts[3] != "0";
                        let rgb = if off {
                            Rgb::new(0, 0, 0)
                        } else {
                            Rgb::new(
                                parts[0].parse().unwrap_or(0),
                                parts[1].parse().unwrap_or(0),
                                parts[2].parse().unwrap_or(0),
                            )
                        };
                        mode_leds.entry(mode_idx).or_default().insert(led_idx, rgb);
                    }
                }
            }
        }
    }

    mode_leds
        .into_iter()
        .map(|(idx, leds)| UserdPreset {
            name: mode_names
                .get(&idx)
                .cloned()
                .unwrap_or_else(|| format!("Mode{idx}")),
            leds,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checksum_matches_ghidra_read_config() {
        // FUN_00441270: cmd=0x03, len=0x2c, offset=0, rest 0 -> sum = 0x03 + 0x2c = 0x2f
        let pkt = build_packet(Command::ReadGlobalConfig, 0x2c, 0, &[]).unwrap();
        assert_eq!(pkt[0], 0x04);
        assert_eq!(pkt[1], 0x2f);
        assert_eq!(pkt[2], 0x00);
        assert_eq!(pkt[3], 0x03);
        assert_eq!(pkt[4], 0x2c);
        assert_eq!(pkt.len(), 64);
    }

    #[test]
    fn profile_config_peizhi_roundtrip() {
        // First 42 bytes from Files1/peizhi.ini
        let mut raw = [0u8; 42];
        raw[0] = 0x01; // Go with the stream
        raw[1] = 0x04; // brightness 4
        raw[2] = 0x02; // speed hw 2 -> ui 3
        raw[3] = 0x00; // dir false
        raw[4] = 0x01; // rainbow true
        raw[5] = 0x00;
        raw[6] = 0xff;
        raw[7] = 0x00;
        raw[8] = 0x08;
        let mut cfg = ProfileConfig::from_bytes(&raw).unwrap();
        assert_eq!(cfg.mode(), LightMode::GoWithTheStream);
        assert_eq!(cfg.brightness(), 4);
        assert_eq!(cfg.speed_ui(), 3);
        assert!(cfg.rainbow());
        assert_eq!(cfg.color(), Rgb::new(0, 255, 0));

        cfg.set_speed_ui(5);
        assert_eq!(cfg.raw[2], 0);
        cfg.set_polling_rate(PollingRate::Hz1000);
        assert_eq!(cfg.polling_rate(), PollingRate::Hz1000);
    }

    #[test]
    fn embedded_userd_parses_presets() {
        let presets = parse_userd(DEFAULT_USERD);
        assert!(!presets.is_empty());
        assert_eq!(presets[0].name, "FPS");
        assert_eq!(presets[0].leds.get(&44), Some(&Rgb::new(0, 255, 0))); // W key
    }
}
