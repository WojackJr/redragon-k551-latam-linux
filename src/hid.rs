use crate::protocol::{
    CHUNK_DATA_SIZE, Command, DeviceSpec, GLOBAL_CONFIG_LEN, LED_PROFILE_STRIDE, LightMode,
    PACKET_SIZE, PROFILE_COUNT, PROFILE_STRIDE, PollingRate, ProfileConfig, RGB_CHUNK_SIZE, Rgb,
    SUPPORTED_DEVICES, VENDOR_USAGE, VENDOR_USAGE_PAGE, build_packet, response_ok,
};
use anyhow::{Context, Result, bail};
use hidapi::{HidApi, HidDevice};
use std::thread;
use std::time::Duration;

/// Transport abstraction so both real Linux `hidraw` hardware and offline/mock mode share one codebase.
pub trait HidTransport {
    fn spec(&self) -> DeviceSpec;
    fn is_mock(&self) -> bool;
    fn xfer(&mut self, tx: &[u8; PACKET_SIZE]) -> Result<[u8; PACKET_SIZE]>;
}

pub struct RealHidTransport {
    dev: HidDevice,
    spec: DeviceSpec,
}

impl RealHidTransport {
    pub fn open() -> Result<Self> {
        let api = HidApi::new().context("Failed to initialize hidapi")?;
        let mut found_any_matching_vid_pid = false;

        for info in api.device_list() {
            let Some(&spec) = SUPPORTED_DEVICES
                .iter()
                .find(|s| s.vid == info.vendor_id() && s.pid == info.product_id())
            else {
                continue;
            };
            found_any_matching_vid_pid = true;

            if info.usage_page() == VENDOR_USAGE_PAGE && info.usage() == VENDOR_USAGE {
                let dev = info.open_device(&api).with_context(|| {
                    format!(
                        "Found {} ({:04x}:{:04x}) at {:?}, but failed to open it. \
                         Install 99-redragon-k551.rules to /etc/udev/rules.d/ and reload udev.",
                        spec.name,
                        spec.vid,
                        spec.pid,
                        info.path()
                    )
                })?;
                return Ok(Self { dev, spec });
            }
        }

        if found_any_matching_vid_pid {
            bail!(
                "Detected Redragon USB device, but vendor HID interface (usage_page=0x{VENDOR_USAGE_PAGE:04x}, usage=0x{VENDOR_USAGE:04x}) was not exposed or accessible."
            );
        }

        bail!(
            "No Redragon K551RGB-1 V2 keyboard detected (expected VID:PID 320f:5000 or 0c45:5004)."
        );
    }
}

impl HidTransport for RealHidTransport {
    fn spec(&self) -> DeviceSpec {
        self.spec
    }

    fn is_mock(&self) -> bool {
        false
    }

    fn xfer(&mut self, tx: &[u8; PACKET_SIZE]) -> Result<[u8; PACKET_SIZE]> {
        let mut rx = [0u8; PACKET_SIZE];
        for attempt in 0..4 {
            let written = self
                .dev
                .write(tx)
                .context("Failed writing 64-byte HID report")?;
            if written == 0 {
                bail!("HID write returned 0 bytes");
            }
            let n = self
                .dev
                .read_timeout(&mut rx, 300)
                .context("Failed reading HID response")?;
            if n > 0 {
                if n == PACKET_SIZE - 1 {
                    // Shift if kernel omitted report ID prefix
                    rx.copy_within(0..PACKET_SIZE - 1, 1);
                    rx[0] = tx[0];
                }
                if response_ok(&rx) || attempt == 3 {
                    return Ok(rx);
                }
            }
            thread::sleep(Duration::from_millis(10));
        }
        Ok(rx)
    }
}

/// In-memory simulated keyboard for UI preview, dry-runs, and unit tests.
#[allow(dead_code)]
pub struct MockHidTransport {
    pub spec: DeviceSpec,
    pub global: [u8; GLOBAL_CONFIG_LEN],
    pub profiles: [ProfileConfig; PROFILE_COUNT],
    pub leds: Vec<[u8; LED_PROFILE_STRIDE]>,
    pub keymaps: Vec<Vec<u8>>,
    pub macros: Vec<u8>,
}

impl MockHidTransport {
    pub fn new() -> Self {
        let spec = SUPPORTED_DEVICES[0];
        let mut global = [0u8; GLOBAL_CONFIG_LEN];
        global[10] = 0; // active profile 0
        global[11] = 16; // macro capacity pages (* 128 bytes)
        Self {
            spec,
            global,
            profiles: [
                ProfileConfig::default(),
                ProfileConfig::default(),
                ProfileConfig::default(),
            ],
            leds: vec![[0u8; LED_PROFILE_STRIDE]; PROFILE_COUNT],
            keymaps: vec![vec![0u8; spec.keymap_bytes]; PROFILE_COUNT],
            macros: vec![0u8; 16],
        }
    }
}

impl Default for MockHidTransport {
    fn default() -> Self {
        Self::new()
    }
}

impl HidTransport for MockHidTransport {
    fn spec(&self) -> DeviceSpec {
        self.spec
    }

    fn is_mock(&self) -> bool {
        true
    }

    fn xfer(&mut self, tx: &[u8; PACKET_SIZE]) -> Result<[u8; PACKET_SIZE]> {
        let mut rx = [0u8; PACKET_SIZE];
        rx[0] = tx[0];
        rx[3] = tx[3];
        rx[4] = tx[4];
        rx[5] = tx[5];
        rx[6] = tx[6];
        rx[7] = 0;
        let cmd = tx[3];
        let len = tx[4] as usize;
        let offset = u16::from_le_bytes([tx[5], tx[6]]) as usize;

        match cmd {
            0x01 | 0x02 => {}
            0x03 => {
                let n = len.min(GLOBAL_CONFIG_LEN);
                rx[8..8 + n].copy_from_slice(&self.global[..n]);
            }
            0x04 => {
                let n = len.min(GLOBAL_CONFIG_LEN);
                self.global[..n].copy_from_slice(&tx[8..8 + n]);
            }
            0x05 => {
                let mut flat = [0u8; PROFILE_COUNT * PROFILE_STRIDE];
                for (i, p) in self.profiles.iter().enumerate() {
                    flat[i * PROFILE_STRIDE..(i + 1) * PROFILE_STRIDE].copy_from_slice(&p.raw);
                }
                if offset < flat.len() {
                    let n = len.min(flat.len() - offset).min(CHUNK_DATA_SIZE);
                    rx[8..8 + n].copy_from_slice(&flat[offset..offset + n]);
                }
            }
            0x06 => {
                let mut flat = [0u8; PROFILE_COUNT * PROFILE_STRIDE];
                for (i, p) in self.profiles.iter().enumerate() {
                    flat[i * PROFILE_STRIDE..(i + 1) * PROFILE_STRIDE].copy_from_slice(&p.raw);
                }
                if offset < flat.len() {
                    let n = len.min(flat.len() - offset).min(CHUNK_DATA_SIZE);
                    flat[offset..offset + n].copy_from_slice(&tx[8..8 + n]);
                    for (i, p) in self.profiles.iter_mut().enumerate() {
                        p.raw
                            .copy_from_slice(&flat[i * PROFILE_STRIDE..(i + 1) * PROFILE_STRIDE]);
                    }
                }
            }
            0x07 => {
                let p = (offset / self.spec.keymap_bytes).min(PROFILE_COUNT - 1);
                let rel = offset % self.spec.keymap_bytes;
                let n = len.min(self.spec.keymap_bytes - rel).min(CHUNK_DATA_SIZE);
                rx[8..8 + n].copy_from_slice(&self.keymaps[p][rel..rel + n]);
            }
            0x08 => {
                let p = (offset / self.spec.keymap_bytes).min(PROFILE_COUNT - 1);
                let rel = offset % self.spec.keymap_bytes;
                let n = len.min(self.spec.keymap_bytes - rel).min(CHUNK_DATA_SIZE);
                self.keymaps[p][rel..rel + n].copy_from_slice(&tx[8..8 + n]);
            }
            0x10 => {
                let p = (offset / LED_PROFILE_STRIDE).min(PROFILE_COUNT - 1);
                let rel = offset % LED_PROFILE_STRIDE;
                let n = len.min(LED_PROFILE_STRIDE - rel).min(CHUNK_DATA_SIZE);
                rx[8..8 + n].copy_from_slice(&self.leds[p][rel..rel + n]);
            }
            0x11 => {
                let p = (offset / LED_PROFILE_STRIDE).min(PROFILE_COUNT - 1);
                let rel = offset % LED_PROFILE_STRIDE;
                let n = len.min(LED_PROFILE_STRIDE - rel).min(CHUNK_DATA_SIZE);
                self.leds[p][rel..rel + n].copy_from_slice(&tx[8..8 + n]);
            }
            _ => {}
        }
        Ok(rx)
    }
}

/// Complete snapshot read from or written to the keyboard.
#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct KeyboardState {
    pub active_profile: usize,
    pub global_raw: [u8; GLOBAL_CONFIG_LEN],
    pub profiles: [ProfileConfig; PROFILE_COUNT],
    pub per_key_leds: Vec<Vec<Rgb>>,
}

pub struct KeyboardClient {
    transport: Box<dyn HidTransport>,
}

#[allow(dead_code)]
impl KeyboardClient {
    pub fn connect_or_mock(allow_mock: bool) -> Result<Self> {
        match RealHidTransport::open() {
            Ok(t) => Ok(Self {
                transport: Box::new(t),
            }),
            Err(err) if allow_mock => {
                eprintln!("[offline demo mode] {err}");
                Ok(Self {
                    transport: Box::new(MockHidTransport::new()),
                })
            }
            Err(err) => Err(err),
        }
    }

    pub fn open_real() -> Result<Self> {
        Ok(Self {
            transport: Box::new(RealHidTransport::open()?),
        })
    }

    pub fn open_mock() -> Self {
        Self {
            transport: Box::new(MockHidTransport::new()),
        }
    }

    pub fn spec(&self) -> DeviceSpec {
        self.transport.spec()
    }

    pub fn is_mock(&self) -> bool {
        self.transport.is_mock()
    }

    fn send(&mut self, cmd: Command, len: u8, offset: u16, payload: &[u8]) -> Result<[u8; PACKET_SIZE]> {
        let tx = build_packet(cmd, len, offset, payload)?;
        let rx = self.transport.xfer(&tx)?;
        if !response_ok(&rx) {
            bail!(
                "Keyboard returned firmware error status 0x{:02x} for command {:?}",
                rx[7],
                cmd
            );
        }
        Ok(rx)
    }

    fn transaction<F, T>(&mut self, f: F) -> Result<T>
    where
        F: FnOnce(&mut Self) -> Result<T>,
    {
        self.send(Command::BeginTx, 0, 0, &[])?;
        let res = f(self);
        thread::sleep(Duration::from_millis(10));
        let end_res = self.send(Command::EndTx, 0, 0, &[]);
        let val = res?;
        end_res?;
        Ok(val)
    }

    pub fn read_global_config(&mut self) -> Result<[u8; GLOBAL_CONFIG_LEN]> {
        let rx = self.send(Command::ReadGlobalConfig, GLOBAL_CONFIG_LEN as u8, 0, &[])?;
        let mut out = [0u8; GLOBAL_CONFIG_LEN];
        out.copy_from_slice(&rx[8..8 + GLOBAL_CONFIG_LEN]);
        Ok(out)
    }

    pub fn set_active_profile(&mut self, profile: usize) -> Result<()> {
        if profile >= PROFILE_COUNT {
            bail!("Profile must be 0..2 (1..3 in UI), got {profile}");
        }
        let mut global = self.read_global_config()?;
        global[10] = profile as u8;
        self.send(Command::WriteGlobalConfig, GLOBAL_CONFIG_LEN as u8, 0, &global)?;
        Ok(())
    }

    pub fn read_all_profiles(&mut self) -> Result<[ProfileConfig; PROFILE_COUNT]> {
        let total = PROFILE_COUNT * PROFILE_STRIDE; // 126 bytes
        let mut flat = vec![0u8; total];
        self.transaction(|client| {
            let mut offset = 0usize;
            while offset < total {
                let chunk = (total - offset).min(CHUNK_DATA_SIZE);
                let rx = client.send(Command::ReadMemory, chunk as u8, offset as u16, &[])?;
                flat[offset..offset + chunk].copy_from_slice(&rx[8..8 + chunk]);
                offset += chunk;
            }
            Ok(())
        })?;
        Ok([
            ProfileConfig::from_bytes(&flat[0..PROFILE_STRIDE])?,
            ProfileConfig::from_bytes(&flat[PROFILE_STRIDE..2 * PROFILE_STRIDE])?,
            ProfileConfig::from_bytes(&flat[2 * PROFILE_STRIDE..3 * PROFILE_STRIDE])?,
        ])
    }

    pub fn write_profile(&mut self, profile: usize, cfg: &ProfileConfig) -> Result<()> {
        if profile >= PROFILE_COUNT {
            bail!("Profile must be 0..2, got {profile}");
        }
        let base = profile * PROFILE_STRIDE;
        self.transaction(|client| {
            client.send(Command::WriteMemory, PROFILE_STRIDE as u8, base as u16, &cfg.raw)?;
            Ok(())
        })
    }

    pub fn write_profile_field(&mut self, profile: usize, field_offset: usize, bytes: &[u8]) -> Result<()> {
        if profile >= PROFILE_COUNT {
            bail!("Profile must be 0..2, got {profile}");
        }
        let addr = profile * PROFILE_STRIDE + field_offset;
        self.transaction(|client| {
            client.send(Command::WriteMemory, bytes.len() as u8, addr as u16, bytes)?;
            Ok(())
        })
    }

    pub fn set_mode(&mut self, profile: usize, mode: LightMode) -> Result<()> {
        self.write_profile_field(profile, 0, &[mode as u8])
    }

    pub fn set_brightness(&mut self, profile: usize, brightness: u8) -> Result<()> {
        self.write_profile_field(profile, 1, &[brightness.min(5)])
    }

    pub fn set_speed_ui(&mut self, profile: usize, speed_ui: u8) -> Result<()> {
        self.write_profile_field(profile, 2, &[5u8.saturating_sub(speed_ui.min(5))])
    }

    pub fn set_direction_reversed(&mut self, profile: usize, reversed: bool) -> Result<()> {
        self.write_profile_field(profile, 3, &[if reversed { 0xff } else { 0x00 }])
    }

    pub fn set_color(&mut self, profile: usize, rainbow: bool, color: Rgb) -> Result<()> {
        let mut buf = [0u8; 4];
        buf[0] = u8::from(rainbow);
        buf[1] = color.r;
        buf[2] = color.g;
        buf[3] = color.b;
        self.write_profile_field(profile, 4, &buf)
    }

    pub fn set_polling_rate(&mut self, profile: usize, rate: PollingRate) -> Result<()> {
        self.write_profile_field(profile, 0x0f, &[rate as u8])
    }

    /// Write all per-key LEDs (`0..led_count`) for the given profile.
    ///
    /// Matches `FUN_00419f40` / `FUN_0042ad10` by always transmitting fixed 54-byte (`0x36`)
    /// zero-padded chunks (`8` chunks = `432` bytes inside the `0x200` stride for `320f:5000`).
    pub fn write_per_key_leds(&mut self, profile: usize, leds: &[Rgb]) -> Result<()> {
        if profile >= PROFILE_COUNT {
            bail!("Profile must be 0..2, got {profile}");
        }
        let led_count = self.spec().led_count;
        let padded_len = (led_count * 3).div_ceil(RGB_CHUNK_SIZE) * RGB_CHUNK_SIZE;
        if padded_len > LED_PROFILE_STRIDE {
            bail!("Per-key LED buffer ({padded_len} bytes) exceeds profile stride");
        }
        let mut raw = vec![0u8; padded_len];
        for (i, c) in leds.iter().take(led_count).enumerate() {
            raw[i * 3] = c.r;
            raw[i * 3 + 1] = c.g;
            raw[i * 3 + 2] = c.b;
        }
        self.transaction(|client| {
            for (chunk_idx, chunk) in raw.chunks(RGB_CHUNK_SIZE).enumerate() {
                let addr = profile * LED_PROFILE_STRIDE + chunk_idx * RGB_CHUNK_SIZE;
                client.send(Command::WritePerKeyRgb, chunk.len() as u8, addr as u16, chunk)?;
            }
            Ok(())
        })
    }

    pub fn read_per_key_leds(&mut self, profile: usize) -> Result<Vec<Rgb>> {
        if profile >= PROFILE_COUNT {
            bail!("Profile must be 0..2, got {profile}");
        }
        let led_bytes = self.spec().led_count * 3;
        let padded_len = led_bytes.div_ceil(RGB_CHUNK_SIZE) * RGB_CHUNK_SIZE;
        let mut raw = vec![0u8; padded_len];
        self.transaction(|client| {
            let mut byte_off = 0usize;
            while byte_off < raw.len() {
                let addr = profile * LED_PROFILE_STRIDE + byte_off;
                let rx = client.send(
                    Command::ReadPerKeyRgb,
                    RGB_CHUNK_SIZE as u8,
                    addr as u16,
                    &[],
                )?;
                raw[byte_off..byte_off + RGB_CHUNK_SIZE]
                    .copy_from_slice(&rx[8..8 + RGB_CHUNK_SIZE]);
                byte_off += RGB_CHUNK_SIZE;
            }
            Ok(())
        })?;
        raw.truncate(led_bytes);
        Ok(raw
            .chunks_exact(3)
            .map(|c| Rgb::new(c[0], c[1], c[2]))
            .collect())
    }

    pub fn read_keymap(&mut self, profile: usize) -> Result<Vec<u8>> {
        if profile >= PROFILE_COUNT {
            bail!("Profile must be 0..2, got {profile}");
        }
        let total = self.spec().keymap_bytes;
        let mut buf = vec![0u8; total];
        self.transaction(|client| {
            let mut off = 0usize;
            while off < total {
                let chunk = (total - off).min(CHUNK_DATA_SIZE);
                let addr = profile * total + off;
                let rx = client.send(Command::ReadKeymap, chunk as u8, addr as u16, &[])?;
                buf[off..off + chunk].copy_from_slice(&rx[8..8 + chunk]);
                off += chunk;
            }
            Ok(())
        })?;
        Ok(buf)
    }

    pub fn write_keymap(&mut self, profile: usize, data: &[u8]) -> Result<()> {
        if profile >= PROFILE_COUNT {
            bail!("Profile must be 0..2, got {profile}");
        }
        let total = self.spec().keymap_bytes;
        if data.len() != total {
            bail!("Keymap for {} must be {total} bytes, got {}", self.spec().name, data.len());
        }
        self.transaction(|client| {
            let mut off = 0usize;
            while off < total {
                let chunk = (total - off).min(CHUNK_DATA_SIZE);
                let addr = profile * total + off;
                client.send(
                    Command::WriteKeymap,
                    chunk as u8,
                    addr as u16,
                    &data[off..off + chunk],
                )?;
                off += chunk;
            }
            Ok(())
        })
    }

    pub fn read_state(&mut self) -> Result<KeyboardState> {
        let global_raw = self.read_global_config()?;
        let active_profile = (global_raw[10] as usize).min(PROFILE_COUNT - 1);
        let profiles = self.read_all_profiles()?;
        let mut per_key_leds = Vec::with_capacity(PROFILE_COUNT);
        for p in 0..PROFILE_COUNT {
            per_key_leds.push(self.read_per_key_leds(p)?);
        }
        Ok(KeyboardState {
            active_profile,
            global_raw,
            profiles,
            per_key_leds,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mock_client_roundtrips_profile_and_leds() {
        let mut client = KeyboardClient::open_mock();
        client.set_active_profile(1).unwrap();
        let mut cfg = ProfileConfig::default();
        cfg.set_mode(LightMode::Breathing);
        cfg.set_brightness(5);
        cfg.set_speed_ui(4);
        cfg.set_rainbow(false);
        cfg.set_color(Rgb::new(12, 34, 56));
        cfg.set_polling_rate(PollingRate::Hz1000);
        client.write_profile(1, &cfg).unwrap();

        let mut leds = vec![Rgb::new(0, 0, 0); client.spec().led_count];
        leds[44] = Rgb::new(255, 0, 128);
        client.write_per_key_leds(1, &leds).unwrap();

        let state = client.read_state().unwrap();
        assert_eq!(state.active_profile, 1);
        assert_eq!(state.profiles[1].mode(), LightMode::Breathing);
        assert_eq!(state.profiles[1].brightness(), 5);
        assert_eq!(state.profiles[1].speed_ui(), 4);
        assert!(!state.profiles[1].rainbow());
        assert_eq!(state.profiles[1].color(), Rgb::new(12, 34, 56));
        assert_eq!(state.profiles[1].polling_rate(), PollingRate::Hz1000);
        assert_eq!(state.per_key_leds[1][44], Rgb::new(255, 0, 128));
    }

    struct RecordingTransport {
        inner: MockHidTransport,
        packets: std::sync::Arc<std::sync::Mutex<Vec<[u8; PACKET_SIZE]>>>,
    }

    impl HidTransport for RecordingTransport {
        fn spec(&self) -> DeviceSpec {
            self.inner.spec()
        }

        fn is_mock(&self) -> bool {
            true
        }

        fn xfer(&mut self, tx: &[u8; PACKET_SIZE]) -> Result<[u8; PACKET_SIZE]> {
            self.packets.lock().unwrap().push(*tx);
            self.inner.xfer(tx)
        }
    }

    #[test]
    fn write_per_key_leds_uses_fixed_54_byte_chunks() {
        let packets = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let mut client = KeyboardClient {
            transport: Box::new(RecordingTransport {
                inner: MockHidTransport::new(),
                packets: packets.clone(),
            }),
        };
        let mut leds = vec![Rgb::new(0, 0, 0); client.spec().led_count];
        leds[126] = Rgb::new(10, 20, 30);
        client.write_per_key_leds(2, &leds).unwrap();

        let captured = packets.lock().unwrap();
        let write_pkts: Vec<&[u8; PACKET_SIZE]> =
            captured.iter().filter(|p| p[3] == 0x11).collect();
        assert_eq!(write_pkts.len(), 8);
        for (idx, pkt) in write_pkts.iter().enumerate() {
            assert_eq!(pkt[4], 54);
            let off = u16::from_le_bytes([pkt[5], pkt[6]]) as usize;
            assert_eq!(off, 2 * LED_PROFILE_STRIDE + idx * RGB_CHUNK_SIZE);
        }
    }
}
