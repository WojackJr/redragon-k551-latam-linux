/// Physical key definition for the Redragon K551RGB-1 V2 (ISO 105-key LatAm & ANSI 104-key).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyDef {
    /// Short human-readable label displayed on the keycap.
    pub label: &'static str,
    /// Lookup aliases (case-insensitive) for CLI/scripting.
    pub aliases: &'static [&'static str],
    /// Hardware LED index inside the per-key RGB buffer (0..127, 3 bytes RGB each).
    pub led_index: usize,
    /// Internal scancode from the Windows binary table (`0x654638`).
    pub scancode: u16,
    /// Primary visual bounding box in the original coordinate space.
    pub rect: [u16; 4],
    /// Optional upper wing for L-shaped ISO Enter key.
    pub extra_rect: Option<[u16; 4]>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyboardLayout {
    LatAmIso,
    UsAnsi,
}

impl KeyboardLayout {
    pub const ALL: &'static [KeyboardLayout] = &[Self::LatAmIso, Self::UsAnsi];

    pub fn name(self) -> &'static str {
        match self {
            Self::LatAmIso => "Español Latino (ISO 105)",
            Self::UsAnsi => "Inglés EE. UU. (ANSI 104)",
        }
    }

    pub fn keys(self) -> &'static [KeyDef] {
        match self {
            Self::LatAmIso => KEYS_LATAM,
            Self::UsAnsi => KEYS_ANSI,
        }
    }
}

/// Latin American Spanish (ISO 105-key) layout verified against live `320f:5000` keymap
/// (`0x64` = `< >` at LED 85, `0x32` = `} ]` at LED 75, `0x33` = `Ñ` at LED 73).
pub const KEYS_LATAM: &[KeyDef] = &[
    // Fila 0: Funciones
    KeyDef { label: "Esc", aliases: &["esc", "escape"], led_index: 0, scancode: 0x0001, rect: [295, 121, 29, 34], extra_rect: None },
    KeyDef { label: "F1", aliases: &["f1"], led_index: 1, scancode: 0x003b, rect: [351, 121, 30, 34], extra_rect: None },
    KeyDef { label: "F2", aliases: &["f2"], led_index: 2, scancode: 0x003c, rect: [382, 121, 27, 34], extra_rect: None },
    KeyDef { label: "F3", aliases: &["f3"], led_index: 3, scancode: 0x003d, rect: [410, 121, 27, 34], extra_rect: None },
    KeyDef { label: "F4", aliases: &["f4"], led_index: 4, scancode: 0x003e, rect: [439, 121, 27, 34], extra_rect: None },
    KeyDef { label: "F5", aliases: &["f5"], led_index: 5, scancode: 0x003f, rect: [481, 121, 27, 34], extra_rect: None },
    KeyDef { label: "F6", aliases: &["f6"], led_index: 6, scancode: 0x0040, rect: [510, 121, 27, 34], extra_rect: None },
    KeyDef { label: "F7", aliases: &["f7"], led_index: 7, scancode: 0x0041, rect: [538, 121, 27, 34], extra_rect: None },
    KeyDef { label: "F8", aliases: &["f8"], led_index: 8, scancode: 0x0042, rect: [568, 121, 27, 34], extra_rect: None },
    KeyDef { label: "F9", aliases: &["f9"], led_index: 9, scancode: 0x0043, rect: [608, 121, 28, 34], extra_rect: None },
    KeyDef { label: "F10", aliases: &["f10"], led_index: 10, scancode: 0x0044, rect: [637, 121, 28, 34], extra_rect: None },
    KeyDef { label: "F11", aliases: &["f11"], led_index: 11, scancode: 0x0057, rect: [666, 121, 28, 34], extra_rect: None },
    KeyDef { label: "F12", aliases: &["f12"], led_index: 12, scancode: 0x0058, rect: [694, 121, 28, 34], extra_rect: None },
    KeyDef { label: "ImpP", aliases: &["impp", "imppnt", "prtsc", "printscreen", "print"], led_index: 14, scancode: 0x0137, rect: [730, 121, 28, 34], extra_rect: None },
    KeyDef { label: "BloqD", aliases: &["bloqd", "scrlk", "scrolllock"], led_index: 15, scancode: 0x0046, rect: [759, 121, 28, 34], extra_rect: None },
    KeyDef { label: "Pausa", aliases: &["pausa", "pause", "break"], led_index: 16, scancode: 0x0045, rect: [787, 121, 28, 34], extra_rect: None },

    // Fila 1: Números (LatAm)
    KeyDef { label: "| °", aliases: &["|", "°", "¬", "grado", "pipe", "`", "grave", "tilde"], led_index: 21, scancode: 0x0029, rect: [295, 154, 27, 33], extra_rect: None },
    KeyDef { label: "1", aliases: &["1"], led_index: 22, scancode: 0x0002, rect: [324, 154, 27, 33], extra_rect: None },
    KeyDef { label: "2", aliases: &["2"], led_index: 23, scancode: 0x0003, rect: [354, 154, 27, 33], extra_rect: None },
    KeyDef { label: "3", aliases: &["3"], led_index: 24, scancode: 0x0004, rect: [383, 154, 27, 33], extra_rect: None },
    KeyDef { label: "4", aliases: &["4"], led_index: 25, scancode: 0x0005, rect: [411, 154, 27, 33], extra_rect: None },
    KeyDef { label: "5", aliases: &["5"], led_index: 26, scancode: 0x0006, rect: [439, 154, 27, 33], extra_rect: None },
    KeyDef { label: "6", aliases: &["6"], led_index: 27, scancode: 0x0007, rect: [468, 154, 27, 33], extra_rect: None },
    KeyDef { label: "7", aliases: &["7"], led_index: 28, scancode: 0x0008, rect: [497, 154, 27, 33], extra_rect: None },
    KeyDef { label: "8", aliases: &["8"], led_index: 29, scancode: 0x0009, rect: [525, 154, 27, 33], extra_rect: None },
    KeyDef { label: "9", aliases: &["9"], led_index: 30, scancode: 0x000a, rect: [553, 154, 27, 33], extra_rect: None },
    KeyDef { label: "0", aliases: &["0"], led_index: 31, scancode: 0x000b, rect: [582, 154, 27, 33], extra_rect: None },
    KeyDef { label: "' ?", aliases: &["'", "?", "apostrofe", "pregunta", "minus"], led_index: 32, scancode: 0x000c, rect: [611, 154, 27, 33], extra_rect: None },
    KeyDef { label: "¿ ¡", aliases: &["¿", "¡", "abrir_pregunta", "equal"], led_index: 33, scancode: 0x000d, rect: [639, 154, 27, 33], extra_rect: None },
    KeyDef { label: "Retro", aliases: &["retro", "retroceso", "bksp", "backspace"], led_index: 34, scancode: 0x000e, rect: [668, 154, 54, 33], extra_rect: None },
    KeyDef { label: "Ins", aliases: &["ins", "insert", "insertar"], led_index: 35, scancode: 0x0152, rect: [730, 154, 28, 33], extra_rect: None },
    KeyDef { label: "Inicio", aliases: &["inicio", "home"], led_index: 36, scancode: 0x0147, rect: [759, 154, 28, 33], extra_rect: None },
    KeyDef { label: "RePág", aliases: &["repag", "repág", "pgup", "pageup"], led_index: 37, scancode: 0x0149, rect: [788, 154, 28, 33], extra_rect: None },
    KeyDef { label: "BloqN", aliases: &["bloqn", "bloqnum", "numlk", "numlock"], led_index: 38, scancode: 0x0145, rect: [823, 154, 28, 33], extra_rect: None },
    KeyDef { label: "Num/", aliases: &["num/", "kp_divide"], led_index: 39, scancode: 0x0135, rect: [853, 154, 27, 33], extra_rect: None },
    KeyDef { label: "Num*", aliases: &["num*", "kp_multiply"], led_index: 40, scancode: 0x0037, rect: [882, 154, 28, 33], extra_rect: None },
    KeyDef { label: "Num-", aliases: &["num-", "kp_minus"], led_index: 41, scancode: 0x004a, rect: [911, 154, 28, 33], extra_rect: None },

    // Fila 2: QWERTY (LatAm)
    KeyDef { label: "Tab", aliases: &["tab", "tabulador"], led_index: 42, scancode: 0x000f, rect: [294, 186, 41, 28], extra_rect: None },
    KeyDef { label: "Q", aliases: &["q"], led_index: 43, scancode: 0x0010, rect: [338, 186, 27, 28], extra_rect: None },
    KeyDef { label: "W", aliases: &["w"], led_index: 44, scancode: 0x0011, rect: [367, 186, 27, 28], extra_rect: None },
    KeyDef { label: "E", aliases: &["e"], led_index: 45, scancode: 0x0012, rect: [396, 186, 27, 28], extra_rect: None },
    KeyDef { label: "R", aliases: &["r"], led_index: 46, scancode: 0x0013, rect: [425, 186, 27, 28], extra_rect: None },
    KeyDef { label: "T", aliases: &["t"], led_index: 47, scancode: 0x0014, rect: [454, 186, 27, 28], extra_rect: None },
    KeyDef { label: "Y", aliases: &["y"], led_index: 48, scancode: 0x0015, rect: [482, 186, 27, 28], extra_rect: None },
    KeyDef { label: "U", aliases: &["u"], led_index: 49, scancode: 0x0016, rect: [511, 186, 27, 28], extra_rect: None },
    KeyDef { label: "I", aliases: &["i"], led_index: 50, scancode: 0x0017, rect: [539, 186, 27, 28], extra_rect: None },
    KeyDef { label: "O", aliases: &["o"], led_index: 51, scancode: 0x0018, rect: [567, 186, 27, 28], extra_rect: None },
    KeyDef { label: "P", aliases: &["p"], led_index: 52, scancode: 0x0019, rect: [597, 186, 27, 28], extra_rect: None },
    KeyDef { label: "´ ¨", aliases: &["´", "¨", "acento", "dieresis", "lbracket"], led_index: 53, scancode: 0x001a, rect: [625, 186, 27, 28], extra_rect: None },
    KeyDef { label: "+ *", aliases: &["+", "*", "mas", "plus", "rbracket"], led_index: 54, scancode: 0x001b, rect: [653, 186, 27, 28], extra_rect: None },
    KeyDef { label: "Supr", aliases: &["supr", "suprimir", "del", "delete"], led_index: 56, scancode: 0x0153, rect: [730, 186, 28, 28], extra_rect: None },
    KeyDef { label: "Fin", aliases: &["fin", "end"], led_index: 57, scancode: 0x014f, rect: [759, 186, 28, 28], extra_rect: None },
    KeyDef { label: "AvPág", aliases: &["avpag", "avpág", "pgdn", "pagedown"], led_index: 58, scancode: 0x0151, rect: [788, 186, 28, 28], extra_rect: None },
    KeyDef { label: "Num7", aliases: &["num7", "kp7"], led_index: 59, scancode: 0x0047, rect: [822, 186, 28, 28], extra_rect: None },
    KeyDef { label: "Num8", aliases: &["num8", "kp8"], led_index: 60, scancode: 0x0048, rect: [852, 187, 27, 27], extra_rect: None },
    KeyDef { label: "Num9", aliases: &["num9", "kp9"], led_index: 61, scancode: 0x0049, rect: [881, 187, 28, 27], extra_rect: None },
    KeyDef { label: "Num+", aliases: &["num+", "kp_plus"], led_index: 62, scancode: 0x004e, rect: [910, 187, 29, 56], extra_rect: None },

    // Fila 3: ASDF + Ñ + { [ + } ] + Enter ISO en L
    KeyDef { label: "Mayús", aliases: &["mayus", "mayús", "bloqmayus", "caps", "capslock"], led_index: 63, scancode: 0x003a, rect: [295, 214, 50, 29], extra_rect: None },
    KeyDef { label: "A", aliases: &["a"], led_index: 64, scancode: 0x001e, rect: [347, 214, 27, 29], extra_rect: None },
    KeyDef { label: "S", aliases: &["s"], led_index: 65, scancode: 0x001f, rect: [376, 214, 27, 29], extra_rect: None },
    KeyDef { label: "D", aliases: &["d"], led_index: 66, scancode: 0x0020, rect: [404, 214, 27, 29], extra_rect: None },
    KeyDef { label: "F", aliases: &["f"], led_index: 67, scancode: 0x0021, rect: [433, 214, 27, 29], extra_rect: None },
    KeyDef { label: "G", aliases: &["g"], led_index: 68, scancode: 0x0022, rect: [462, 214, 27, 29], extra_rect: None },
    KeyDef { label: "H", aliases: &["h"], led_index: 69, scancode: 0x0023, rect: [490, 214, 27, 29], extra_rect: None },
    KeyDef { label: "J", aliases: &["j"], led_index: 70, scancode: 0x0024, rect: [518, 214, 27, 29], extra_rect: None },
    KeyDef { label: "K", aliases: &["k"], led_index: 71, scancode: 0x0025, rect: [547, 214, 27, 29], extra_rect: None },
    KeyDef { label: "L", aliases: &["l"], led_index: 72, scancode: 0x0026, rect: [575, 214, 27, 29], extra_rect: None },
    KeyDef { label: "Ñ", aliases: &["ñ", "enie", ";", "semicolon"], led_index: 73, scancode: 0x0027, rect: [604, 214, 28, 29], extra_rect: None },
    KeyDef { label: "{ [", aliases: &["{", "[", "^", "llave_izq", "corchete_izq", "quote"], led_index: 74, scancode: 0x0028, rect: [633, 214, 27, 29], extra_rect: None },
    KeyDef { label: "} ]", aliases: &["}", "]", "llave_der", "corchete_der", "iso_hash", "backslash"], led_index: 75, scancode: 0x002b, rect: [661, 214, 27, 29], extra_rect: None },
    KeyDef { label: "Enter", aliases: &["enter", "intro", "entrar", "return"], led_index: 76, scancode: 0x001c, rect: [689, 214, 34, 29], extra_rect: Some([681, 186, 42, 28]) },
    KeyDef { label: "Num4", aliases: &["num4", "kp4"], led_index: 80, scancode: 0x004b, rect: [823, 214, 28, 29], extra_rect: None },
    KeyDef { label: "Num5", aliases: &["num5", "kp5"], led_index: 81, scancode: 0x004c, rect: [853, 214, 27, 29], extra_rect: None },
    KeyDef { label: "Num6", aliases: &["num6", "kp6"], led_index: 82, scancode: 0x004d, rect: [882, 214, 28, 29], extra_rect: None },

    // Fila 4: Shift corto + < > (LED 85) + ZXCV + - _
    KeyDef { label: "Shift", aliases: &["lshift", "shift", "shift_izq"], led_index: 84, scancode: 0x002a, rect: [295, 242, 35, 31], extra_rect: None },
    KeyDef { label: "< >", aliases: &["<>", "<", ">", "menor", "mayor", "iso_lt", "k45"], led_index: 85, scancode: 0x0056, rect: [331, 242, 28, 31], extra_rect: None },
    KeyDef { label: "Z", aliases: &["z"], led_index: 86, scancode: 0x002c, rect: [360, 242, 27, 31], extra_rect: None },
    KeyDef { label: "X", aliases: &["x"], led_index: 87, scancode: 0x002d, rect: [390, 242, 27, 31], extra_rect: None },
    KeyDef { label: "C", aliases: &["c"], led_index: 88, scancode: 0x002e, rect: [419, 242, 27, 31], extra_rect: None },
    KeyDef { label: "V", aliases: &["v"], led_index: 89, scancode: 0x002f, rect: [447, 242, 27, 31], extra_rect: None },
    KeyDef { label: "B", aliases: &["b"], led_index: 90, scancode: 0x0030, rect: [475, 242, 27, 31], extra_rect: None },
    KeyDef { label: "N", aliases: &["n"], led_index: 91, scancode: 0x0031, rect: [504, 242, 27, 31], extra_rect: None },
    KeyDef { label: "M", aliases: &["m"], led_index: 92, scancode: 0x0032, rect: [532, 242, 27, 31], extra_rect: None },
    KeyDef { label: ", ;", aliases: &[",", ";", "coma", "comma"], led_index: 93, scancode: 0x0033, rect: [561, 242, 27, 31], extra_rect: None },
    KeyDef { label: ". :", aliases: &[".", ":", "punto", "period"], led_index: 94, scancode: 0x0034, rect: [589, 242, 27, 31], extra_rect: None },
    KeyDef { label: "- _", aliases: &["-", "_", "guion", "slash"], led_index: 95, scancode: 0x0035, rect: [617, 242, 27, 31], extra_rect: None },
    KeyDef { label: "ShiftD", aliases: &["shiftd", "rshift", "rightshift", "shift_der"], led_index: 97, scancode: 0x0036, rect: [645, 242, 78, 31], extra_rect: None },
    KeyDef { label: "↑", aliases: &["up", "arriba", "flecha_arriba"], led_index: 99, scancode: 0x0148, rect: [758, 242, 28, 31], extra_rect: None },
    KeyDef { label: "Num1", aliases: &["num1", "kp1"], led_index: 101, scancode: 0x004f, rect: [823, 242, 28, 31], extra_rect: None },
    KeyDef { label: "Num2", aliases: &["num2", "kp2"], led_index: 102, scancode: 0x0050, rect: [853, 242, 27, 31], extra_rect: None },
    KeyDef { label: "Num3", aliases: &["num3", "kp3"], led_index: 103, scancode: 0x0051, rect: [882, 242, 28, 31], extra_rect: None },
    KeyDef { label: "Intro", aliases: &["intro_num", "nument", "numenter", "kp_enter"], led_index: 104, scancode: 0x011c, rect: [911, 242, 28, 63], extra_rect: None },

    // Fila 5: Inferior
    KeyDef { label: "Ctrl", aliases: &["lctrl", "ctrl", "ctrl_izq"], led_index: 105, scancode: 0x001d, rect: [295, 272, 35, 33], extra_rect: None },
    KeyDef { label: "Win", aliases: &["win", "lwin", "super"], led_index: 106, scancode: 0x015b, rect: [332, 272, 35, 33], extra_rect: None },
    KeyDef { label: "Alt", aliases: &["lalt", "alt"], led_index: 107, scancode: 0x0038, rect: [368, 272, 35, 33], extra_rect: None },
    KeyDef { label: "Espacio", aliases: &["espacio", "space"], led_index: 108, scancode: 0x0039, rect: [403, 272, 177, 33], extra_rect: None },
    KeyDef { label: "AltGr", aliases: &["altgr", "ralt", "rightalt"], led_index: 109, scancode: 0x0138, rect: [581, 272, 35, 33], extra_rect: None },
    KeyDef { label: "Fn", aliases: &["fn"], led_index: 110, scancode: 0x0000, rect: [616, 272, 35, 33], extra_rect: None },
    KeyDef { label: "Menú", aliases: &["menu", "menú", "app"], led_index: 111, scancode: 0x015d, rect: [652, 272, 35, 33], extra_rect: None },
    KeyDef { label: "CtrlD", aliases: &["ctrld", "rctrl", "rightctrl", "ctrl_der"], led_index: 113, scancode: 0x011d, rect: [688, 272, 35, 33], extra_rect: None },
    KeyDef { label: "←", aliases: &["left", "izq", "izquierda"], led_index: 119, scancode: 0x014b, rect: [729, 272, 28, 33], extra_rect: None },
    KeyDef { label: "↓", aliases: &["down", "abajo"], led_index: 120, scancode: 0x0150, rect: [758, 272, 28, 33], extra_rect: None },
    KeyDef { label: "→", aliases: &["right", "der", "derecha"], led_index: 121, scancode: 0x014d, rect: [788, 272, 28, 33], extra_rect: None },
    KeyDef { label: "Num0", aliases: &["num0", "kp0"], led_index: 123, scancode: 0x0052, rect: [823, 272, 56, 33], extra_rect: None },
    KeyDef { label: "Num.", aliases: &["num.", "kp_del"], led_index: 124, scancode: 0x0053, rect: [882, 272, 28, 33], extra_rect: None },
];

/// US ANSI (104-key) layout kept as optional secondary view.
pub const KEYS_ANSI: &[KeyDef] = &[
    // Row 0: Function row
    KeyDef { label: "Esc", aliases: &["esc", "escape"], led_index: 0, scancode: 0x0001, rect: [295, 121, 29, 34], extra_rect: None },
    KeyDef { label: "F1", aliases: &["f1"], led_index: 1, scancode: 0x003b, rect: [351, 121, 30, 34], extra_rect: None },
    KeyDef { label: "F2", aliases: &["f2"], led_index: 2, scancode: 0x003c, rect: [382, 121, 27, 34], extra_rect: None },
    KeyDef { label: "F3", aliases: &["f3"], led_index: 3, scancode: 0x003d, rect: [410, 121, 27, 34], extra_rect: None },
    KeyDef { label: "F4", aliases: &["f4"], led_index: 4, scancode: 0x003e, rect: [439, 121, 27, 34], extra_rect: None },
    KeyDef { label: "F5", aliases: &["f5"], led_index: 5, scancode: 0x003f, rect: [481, 121, 27, 34], extra_rect: None },
    KeyDef { label: "F6", aliases: &["f6"], led_index: 6, scancode: 0x0040, rect: [510, 121, 27, 34], extra_rect: None },
    KeyDef { label: "F7", aliases: &["f7"], led_index: 7, scancode: 0x0041, rect: [538, 121, 27, 34], extra_rect: None },
    KeyDef { label: "F8", aliases: &["f8"], led_index: 8, scancode: 0x0042, rect: [568, 121, 27, 34], extra_rect: None },
    KeyDef { label: "F9", aliases: &["f9"], led_index: 9, scancode: 0x0043, rect: [608, 121, 28, 34], extra_rect: None },
    KeyDef { label: "F10", aliases: &["f10"], led_index: 10, scancode: 0x0044, rect: [637, 121, 28, 34], extra_rect: None },
    KeyDef { label: "F11", aliases: &["f11"], led_index: 11, scancode: 0x0057, rect: [666, 121, 28, 34], extra_rect: None },
    KeyDef { label: "F12", aliases: &["f12"], led_index: 12, scancode: 0x0058, rect: [694, 121, 28, 34], extra_rect: None },
    KeyDef { label: "PrtSc", aliases: &["prtsc", "printscreen", "print"], led_index: 14, scancode: 0x0137, rect: [730, 121, 28, 34], extra_rect: None },
    KeyDef { label: "ScrLk", aliases: &["scrlk", "scrolllock"], led_index: 15, scancode: 0x0046, rect: [759, 121, 28, 34], extra_rect: None },
    KeyDef { label: "Pause", aliases: &["pause", "break"], led_index: 16, scancode: 0x0045, rect: [787, 121, 28, 34], extra_rect: None },

    // Row 1: Number row
    KeyDef { label: "`", aliases: &["`", "grave", "tilde"], led_index: 21, scancode: 0x0029, rect: [295, 154, 27, 33], extra_rect: None },
    KeyDef { label: "1", aliases: &["1"], led_index: 22, scancode: 0x0002, rect: [324, 154, 27, 33], extra_rect: None },
    KeyDef { label: "2", aliases: &["2"], led_index: 23, scancode: 0x0003, rect: [354, 154, 27, 33], extra_rect: None },
    KeyDef { label: "3", aliases: &["3"], led_index: 24, scancode: 0x0004, rect: [383, 154, 27, 33], extra_rect: None },
    KeyDef { label: "4", aliases: &["4"], led_index: 25, scancode: 0x0005, rect: [411, 154, 27, 33], extra_rect: None },
    KeyDef { label: "5", aliases: &["5"], led_index: 26, scancode: 0x0006, rect: [439, 154, 27, 33], extra_rect: None },
    KeyDef { label: "6", aliases: &["6"], led_index: 27, scancode: 0x0007, rect: [468, 154, 27, 33], extra_rect: None },
    KeyDef { label: "7", aliases: &["7"], led_index: 28, scancode: 0x0008, rect: [497, 154, 27, 33], extra_rect: None },
    KeyDef { label: "8", aliases: &["8"], led_index: 29, scancode: 0x0009, rect: [525, 154, 27, 33], extra_rect: None },
    KeyDef { label: "9", aliases: &["9"], led_index: 30, scancode: 0x000a, rect: [553, 154, 27, 33], extra_rect: None },
    KeyDef { label: "0", aliases: &["0"], led_index: 31, scancode: 0x000b, rect: [582, 154, 27, 33], extra_rect: None },
    KeyDef { label: "-", aliases: &["-", "minus"], led_index: 32, scancode: 0x000c, rect: [611, 154, 27, 33], extra_rect: None },
    KeyDef { label: "=", aliases: &["=", "+", "equal", "plus"], led_index: 33, scancode: 0x000d, rect: [639, 154, 27, 33], extra_rect: None },
    KeyDef { label: "BkSp", aliases: &["bksp", "backspace"], led_index: 34, scancode: 0x000e, rect: [668, 154, 54, 33], extra_rect: None },
    KeyDef { label: "Ins", aliases: &["ins", "insert"], led_index: 35, scancode: 0x0152, rect: [730, 154, 28, 33], extra_rect: None },
    KeyDef { label: "Home", aliases: &["home"], led_index: 36, scancode: 0x0147, rect: [759, 154, 28, 33], extra_rect: None },
    KeyDef { label: "PgUp", aliases: &["pgup", "pageup"], led_index: 37, scancode: 0x0149, rect: [788, 154, 28, 33], extra_rect: None },
    KeyDef { label: "NumLk", aliases: &["numlk", "numlock"], led_index: 38, scancode: 0x0145, rect: [823, 154, 28, 33], extra_rect: None },
    KeyDef { label: "Num/", aliases: &["num/", "kp_divide"], led_index: 39, scancode: 0x0135, rect: [853, 154, 27, 33], extra_rect: None },
    KeyDef { label: "Num*", aliases: &["num*", "kp_multiply"], led_index: 40, scancode: 0x0037, rect: [882, 154, 28, 33], extra_rect: None },
    KeyDef { label: "Num-", aliases: &["num-", "kp_minus"], led_index: 41, scancode: 0x004a, rect: [911, 154, 28, 33], extra_rect: None },

    // Row 2: QWERTY
    KeyDef { label: "Tab", aliases: &["tab"], led_index: 42, scancode: 0x000f, rect: [294, 186, 41, 28], extra_rect: None },
    KeyDef { label: "Q", aliases: &["q"], led_index: 43, scancode: 0x0010, rect: [338, 186, 27, 28], extra_rect: None },
    KeyDef { label: "W", aliases: &["w"], led_index: 44, scancode: 0x0011, rect: [367, 186, 27, 28], extra_rect: None },
    KeyDef { label: "E", aliases: &["e"], led_index: 45, scancode: 0x0012, rect: [396, 186, 27, 28], extra_rect: None },
    KeyDef { label: "R", aliases: &["r"], led_index: 46, scancode: 0x0013, rect: [425, 186, 27, 28], extra_rect: None },
    KeyDef { label: "T", aliases: &["t"], led_index: 47, scancode: 0x0014, rect: [454, 186, 27, 28], extra_rect: None },
    KeyDef { label: "Y", aliases: &["y"], led_index: 48, scancode: 0x0015, rect: [482, 186, 27, 28], extra_rect: None },
    KeyDef { label: "U", aliases: &["u"], led_index: 49, scancode: 0x0016, rect: [511, 186, 27, 28], extra_rect: None },
    KeyDef { label: "I", aliases: &["i"], led_index: 50, scancode: 0x0017, rect: [539, 186, 27, 28], extra_rect: None },
    KeyDef { label: "O", aliases: &["o"], led_index: 51, scancode: 0x0018, rect: [567, 186, 27, 28], extra_rect: None },
    KeyDef { label: "P", aliases: &["p"], led_index: 52, scancode: 0x0019, rect: [597, 186, 27, 28], extra_rect: None },
    KeyDef { label: "[", aliases: &["[", "lbracket"], led_index: 53, scancode: 0x001a, rect: [625, 186, 27, 28], extra_rect: None },
    KeyDef { label: "]", aliases: &["]", "rbracket"], led_index: 54, scancode: 0x001b, rect: [653, 186, 27, 28], extra_rect: None },
    KeyDef { label: "\\", aliases: &["\\", "backslash"], led_index: 55, scancode: 0x002b, rect: [681, 186, 42, 28], extra_rect: None },
    KeyDef { label: "Del", aliases: &["del", "delete"], led_index: 56, scancode: 0x0153, rect: [730, 186, 28, 28], extra_rect: None },
    KeyDef { label: "End", aliases: &["end"], led_index: 57, scancode: 0x014f, rect: [759, 186, 28, 28], extra_rect: None },
    KeyDef { label: "PgDn", aliases: &["pgdn", "pagedown"], led_index: 58, scancode: 0x0151, rect: [788, 186, 28, 28], extra_rect: None },
    KeyDef { label: "Num7", aliases: &["num7", "kp7"], led_index: 59, scancode: 0x0047, rect: [822, 186, 28, 28], extra_rect: None },
    KeyDef { label: "Num8", aliases: &["num8", "kp8"], led_index: 60, scancode: 0x0048, rect: [852, 187, 27, 27], extra_rect: None },
    KeyDef { label: "Num9", aliases: &["num9", "kp9"], led_index: 61, scancode: 0x0049, rect: [881, 187, 28, 27], extra_rect: None },
    KeyDef { label: "Num+", aliases: &["num+", "kp_plus"], led_index: 62, scancode: 0x004e, rect: [910, 187, 29, 56], extra_rect: None },

    // Row 3: ASDF
    KeyDef { label: "Caps", aliases: &["caps", "capslock"], led_index: 63, scancode: 0x003a, rect: [295, 214, 50, 29], extra_rect: None },
    KeyDef { label: "A", aliases: &["a"], led_index: 64, scancode: 0x001e, rect: [347, 214, 27, 29], extra_rect: None },
    KeyDef { label: "S", aliases: &["s"], led_index: 65, scancode: 0x001f, rect: [376, 214, 27, 29], extra_rect: None },
    KeyDef { label: "D", aliases: &["d"], led_index: 66, scancode: 0x0020, rect: [404, 214, 27, 29], extra_rect: None },
    KeyDef { label: "F", aliases: &["f"], led_index: 67, scancode: 0x0021, rect: [433, 214, 27, 29], extra_rect: None },
    KeyDef { label: "G", aliases: &["g"], led_index: 68, scancode: 0x0022, rect: [462, 214, 27, 29], extra_rect: None },
    KeyDef { label: "H", aliases: &["h"], led_index: 69, scancode: 0x0023, rect: [490, 214, 27, 29], extra_rect: None },
    KeyDef { label: "J", aliases: &["j"], led_index: 70, scancode: 0x0024, rect: [518, 214, 27, 29], extra_rect: None },
    KeyDef { label: "K", aliases: &["k"], led_index: 71, scancode: 0x0025, rect: [547, 214, 27, 29], extra_rect: None },
    KeyDef { label: "L", aliases: &["l"], led_index: 72, scancode: 0x0026, rect: [575, 214, 27, 29], extra_rect: None },
    KeyDef { label: ";", aliases: &[";", "semicolon"], led_index: 73, scancode: 0x0027, rect: [604, 214, 28, 29], extra_rect: None },
    KeyDef { label: "'", aliases: &["'", "quote"], led_index: 74, scancode: 0x0028, rect: [633, 214, 27, 29], extra_rect: None },
    KeyDef { label: "Enter", aliases: &["enter", "return"], led_index: 76, scancode: 0x001c, rect: [661, 214, 62, 29], extra_rect: None },
    KeyDef { label: "Num4", aliases: &["num4", "kp4"], led_index: 80, scancode: 0x004b, rect: [823, 214, 28, 29], extra_rect: None },
    KeyDef { label: "Num5", aliases: &["num5", "kp5"], led_index: 81, scancode: 0x004c, rect: [853, 214, 27, 29], extra_rect: None },
    KeyDef { label: "Num6", aliases: &["num6", "kp6"], led_index: 82, scancode: 0x004d, rect: [882, 214, 28, 29], extra_rect: None },

    // Row 4: ZXCV
    KeyDef { label: "LShift", aliases: &["lshift", "shift"], led_index: 84, scancode: 0x002a, rect: [295, 242, 63, 31], extra_rect: None },
    KeyDef { label: "Z", aliases: &["z"], led_index: 86, scancode: 0x002c, rect: [360, 242, 27, 31], extra_rect: None },
    KeyDef { label: "X", aliases: &["x"], led_index: 87, scancode: 0x002d, rect: [390, 242, 27, 31], extra_rect: None },
    KeyDef { label: "C", aliases: &["c"], led_index: 88, scancode: 0x002e, rect: [419, 242, 27, 31], extra_rect: None },
    KeyDef { label: "V", aliases: &["v"], led_index: 89, scancode: 0x002f, rect: [447, 242, 27, 31], extra_rect: None },
    KeyDef { label: "B", aliases: &["b"], led_index: 90, scancode: 0x0030, rect: [475, 242, 27, 31], extra_rect: None },
    KeyDef { label: "N", aliases: &["n"], led_index: 91, scancode: 0x0031, rect: [504, 242, 27, 31], extra_rect: None },
    KeyDef { label: "M", aliases: &["m"], led_index: 92, scancode: 0x0032, rect: [532, 242, 27, 31], extra_rect: None },
    KeyDef { label: ",", aliases: &[",", "comma"], led_index: 93, scancode: 0x0033, rect: [561, 242, 27, 31], extra_rect: None },
    KeyDef { label: ".", aliases: &[".", "period"], led_index: 94, scancode: 0x0034, rect: [589, 242, 27, 31], extra_rect: None },
    KeyDef { label: "/", aliases: &["/", "slash"], led_index: 95, scancode: 0x0035, rect: [617, 242, 27, 31], extra_rect: None },
    KeyDef { label: "RShift", aliases: &["rshift", "rightshift"], led_index: 97, scancode: 0x0036, rect: [645, 242, 79, 31], extra_rect: None },
    KeyDef { label: "Up", aliases: &["up"], led_index: 99, scancode: 0x0148, rect: [758, 242, 28, 31], extra_rect: None },
    KeyDef { label: "Num1", aliases: &["num1", "kp1"], led_index: 101, scancode: 0x004f, rect: [823, 242, 28, 31], extra_rect: None },
    KeyDef { label: "Num2", aliases: &["num2", "kp2"], led_index: 102, scancode: 0x0050, rect: [853, 242, 27, 31], extra_rect: None },
    KeyDef { label: "Num3", aliases: &["num3", "kp3"], led_index: 103, scancode: 0x0051, rect: [882, 242, 28, 31], extra_rect: None },
    KeyDef { label: "NumEnt", aliases: &["nument", "numenter", "kp_enter"], led_index: 104, scancode: 0x011c, rect: [911, 242, 28, 63], extra_rect: None },

    // Row 5: Bottom row
    KeyDef { label: "LCtrl", aliases: &["lctrl", "ctrl"], led_index: 105, scancode: 0x001d, rect: [295, 272, 35, 33], extra_rect: None },
    KeyDef { label: "Win", aliases: &["win", "lwin", "super"], led_index: 106, scancode: 0x015b, rect: [332, 272, 35, 33], extra_rect: None },
    KeyDef { label: "LAlt", aliases: &["lalt", "alt"], led_index: 107, scancode: 0x0038, rect: [368, 272, 35, 33], extra_rect: None },
    KeyDef { label: "Space", aliases: &["space"], led_index: 108, scancode: 0x0039, rect: [403, 272, 177, 33], extra_rect: None },
    KeyDef { label: "RAlt", aliases: &["ralt", "rightalt"], led_index: 109, scancode: 0x0138, rect: [581, 272, 35, 33], extra_rect: None },
    KeyDef { label: "Fn", aliases: &["fn"], led_index: 110, scancode: 0x0000, rect: [616, 272, 35, 33], extra_rect: None },
    KeyDef { label: "App", aliases: &["app", "menu"], led_index: 111, scancode: 0x015d, rect: [652, 272, 35, 33], extra_rect: None },
    KeyDef { label: "RCtrl", aliases: &["rctrl", "rightctrl"], led_index: 113, scancode: 0x011d, rect: [688, 272, 35, 33], extra_rect: None },
    KeyDef { label: "Left", aliases: &["left"], led_index: 119, scancode: 0x014b, rect: [729, 272, 28, 33], extra_rect: None },
    KeyDef { label: "Down", aliases: &["down"], led_index: 120, scancode: 0x0150, rect: [758, 272, 28, 33], extra_rect: None },
    KeyDef { label: "Right", aliases: &["right"], led_index: 121, scancode: 0x014d, rect: [788, 272, 28, 33], extra_rect: None },
    KeyDef { label: "Num0", aliases: &["num0", "kp0"], led_index: 123, scancode: 0x0052, rect: [823, 272, 56, 33], extra_rect: None },
    KeyDef { label: "Num.", aliases: &["num.", "kp_del"], led_index: 124, scancode: 0x0053, rect: [882, 272, 28, 33], extra_rect: None },
];

/// Default physical key layout (Español Latinoamericano ISO-105).
pub const KEYS: &[KeyDef] = KEYS_LATAM;

/// Find a key definition by label, alias, or numeric LED index (Unicode case-insensitive).
pub fn find_key(query: &str) -> Option<&'static KeyDef> {
    let q = query.trim().to_lowercase();
    if let Ok(idx) = q.parse::<usize>() {
        if let Some(k) = KEYS_LATAM.iter().find(|k| k.led_index == idx) {
            return Some(k);
        }
        if let Some(k) = KEYS_ANSI.iter().find(|k| k.led_index == idx) {
            return Some(k);
        }
    }
    KEYS_LATAM
        .iter()
        .chain(KEYS_ANSI.iter())
        .find(|k| k.label.to_lowercase() == q || k.aliases.iter().any(|a| *a == q))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn latam_iso_has_105_keys_and_iso_extras() {
        assert_eq!(KEYS_LATAM.len(), 105);
        assert_eq!(KEYS_ANSI.len(), 104);
        assert_eq!(find_key("Ñ").unwrap().led_index, 73);
        assert_eq!(find_key("ñ").unwrap().led_index, 73);
        assert_eq!(find_key("<>").unwrap().led_index, 85);
        assert_eq!(find_key("<").unwrap().scancode, 0x0056);
        assert_eq!(find_key("}").unwrap().led_index, 75);
        assert_eq!(find_key("espacio").unwrap().led_index, 108);
        let enter = find_key("enter").unwrap();
        assert_eq!(enter.led_index, 76);
        assert!(enter.extra_rect.is_some());
    }
}
