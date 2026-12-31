// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 dinler03

//! Pure (I/O-free) protocol layer: builds and parses 64-byte request/response packets.
//!
//! Packet layout (ASUS vendor interface, no report ID):
//!   request  : [cmd_lo, cmd_hi, params...]    (params start at byte 2)
//!   response : [code_lo, code_hi, results...] (0xAAFF = error / asleep)

use std::fmt;

pub const PACKET: usize = 64;
pub type Packet = [u8; PACKET];

pub const CMD_GET_PROFILE: u16 = 0x0012;
pub const CMD_GET_LED: u16 = 0x0312;
pub const CMD_GET_SETTINGS: u16 = 0x0412;
pub const CMD_GET_BUTTONS: u16 = 0x0512;
pub const CMD_SET_LED: u16 = 0x2851;
pub const CMD_SET_SETTING: u16 = 0x3151;
pub const CMD_SET_BUTTON: u16 = 0x2151;
pub const CMD_SET_PROFILE: u16 = 0x0250;
pub const CMD_SAVE: u16 = 0x0350;

pub const STATUS_ERROR: u16 = 0xAAFF;

pub const DPI_SLOTS: usize = 4;
pub const NUM_BUTTONS: usize = 8;
pub const NUM_PROFILES: u8 = 3;
pub const POLLING_RATES: [u32; 4] = [125, 250, 500, 1000];
pub const DEBOUNCE_MS: [u32; 8] = [4, 8, 12, 16, 20, 24, 28, 32];
pub const DPI_MIN: u32 = 100;
pub const DPI_MAX: u32 = 8000;
pub const DPI_STEP: u32 = 50;

// SET_SETTING field indices: DPI slots come first (0..4), then these.
const FIELD_RATE: u8 = DPI_SLOTS as u8;
const FIELD_DEBOUNCE: u8 = DPI_SLOTS as u8 + 1;
const FIELD_SNAPPING: u8 = DPI_SLOTS as u8 + 2;

#[derive(Debug, PartialEq, Eq)]
pub enum ProtoError {
    DeviceError,
    OutOfRange(&'static str),
    Malformed(&'static str),
}

impl fmt::Display for ProtoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DeviceError => write!(
                f,
                "the mouse returned an error (it may be asleep or disconnected)"
            ),
            Self::OutOfRange(w) => write!(f, "value out of range: {w}"),
            Self::Malformed(w) => write!(f, "invalid response: {w}"),
        }
    }
}
impl std::error::Error for ProtoError {}

/// Builds a request packet. `params` are placed starting at byte 2.
pub fn request(cmd: u16, params: &[u8]) -> Packet {
    let mut p = [0u8; PACKET];
    p[0..2].copy_from_slice(&cmd.to_le_bytes());
    p[2..2 + params.len()].copy_from_slice(params);
    p
}

/// Checks whether the response carries the error status code.
pub fn check(resp: &Packet) -> Result<(), ProtoError> {
    if u16::from_le_bytes([resp[0], resp[1]]) == STATUS_ERROR {
        Err(ProtoError::DeviceError)
    } else {
        Ok(())
    }
}

fn u16_at(p: &Packet, off: usize) -> u16 {
    u16::from_le_bytes([p[off], p[off + 1]])
}

// ---------------------------------------------------------------- profile

#[derive(Debug, PartialEq, Eq)]
pub struct ProfileInfo {
    pub profile: u8,
    /// Active DPI slot (0-based); None if the hardware does not report one.
    pub dpi_slot: Option<u8>,
    pub fw_primary: (u8, u8, u8),
    pub fw_secondary: (u8, u8, u8),
}

pub fn req_get_profile() -> Packet {
    request(CMD_GET_PROFILE, &[])
}

pub fn parse_profile(r: &Packet) -> Result<ProfileInfo, ProtoError> {
    check(r)?;
    // results[n] == r[n + 2]
    Ok(ProfileInfo {
        profile: r[10],
        dpi_slot: if r[11] != 0 { Some(r[11] - 1) } else { None },
        fw_primary: (r[15], r[14], r[13]),
        fw_secondary: (r[6], r[5], r[4]),
    })
}

pub fn req_set_profile(index: u8) -> Result<Packet, ProtoError> {
    if index >= NUM_PROFILES {
        return Err(ProtoError::OutOfRange("profile 0..=2"));
    }
    Ok(request(CMD_SET_PROFILE, &[index]))
}

pub fn req_save() -> Packet {
    request(CMD_SAVE, &[])
}

// --------------------------------------------------------------- settings

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Settings {
    pub dpi: [u32; DPI_SLOTS],
    pub rate_hz: u32,
    pub debounce_ms: u32,
    pub snapping: bool,
}

pub fn req_get_settings() -> Packet {
    request(CMD_GET_SETTINGS, &[0])
}

pub fn parse_settings(r: &Packet) -> Result<Settings, ProtoError> {
    check(r)?;
    let mut dpi = [0u32; DPI_SLOTS];
    for (i, d) in dpi.iter_mut().enumerate() {
        *d = u16_at(r, 4 + i * 2) as u32 * DPI_STEP + DPI_STEP;
    }
    let rate = *POLLING_RATES
        .get(u16_at(r, 12) as usize)
        .ok_or(ProtoError::Malformed("polling indeksi"))?;
    let deb = *DEBOUNCE_MS
        .get(u16_at(r, 14) as usize)
        .ok_or(ProtoError::Malformed("debounce indeksi"))?;
    Ok(Settings {
        dpi,
        rate_hz: rate,
        debounce_ms: deb,
        snapping: u16_at(r, 16) != 0,
    })
}

fn set_field(field: u8, value: u16) -> Packet {
    let v = value.to_le_bytes();
    // params[0]=field, params[1]=0, params[2..4]=value
    request(CMD_SET_SETTING, &[field, 0, v[0], v[1]])
}

pub fn req_set_dpi(slot: usize, dpi: u32) -> Result<Packet, ProtoError> {
    if slot >= DPI_SLOTS {
        return Err(ProtoError::OutOfRange("DPI slot 1..=4"));
    }
    if !(DPI_MIN..=DPI_MAX).contains(&dpi) || !dpi.is_multiple_of(DPI_STEP) {
        return Err(ProtoError::OutOfRange("DPI 100..=8000, multiple of 50"));
    }
    Ok(set_field(slot as u8, ((dpi - DPI_STEP) / DPI_STEP) as u16))
}

pub fn req_set_rate(hz: u32) -> Result<Packet, ProtoError> {
    let i = POLLING_RATES
        .iter()
        .position(|&r| r == hz)
        .ok_or(ProtoError::OutOfRange("polling 125/250/500/1000"))?;
    Ok(set_field(FIELD_RATE, i as u16))
}

pub fn req_set_debounce(ms: u32) -> Result<Packet, ProtoError> {
    let i = DEBOUNCE_MS
        .iter()
        .position(|&r| r == ms)
        .ok_or(ProtoError::OutOfRange("debounce 4..=32, multiple of 4"))?;
    Ok(set_field(FIELD_DEBOUNCE, i as u16))
}

pub fn req_set_snapping(on: bool) -> Packet {
    set_field(FIELD_SNAPPING, on as u16)
}

// ------------------------------------------------------------------- LED

/// Effects this mouse accepts. The protocol also has rainbow (3), custom (5) and
/// battery (6), but the M3 Gen II does not answer to them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LedMode {
    Static = 0,
    Breathing = 1,
    Cycle = 2,
    Reactive = 4,
}

impl LedMode {
    pub const ALL: [LedMode; 4] = [Self::Static, Self::Breathing, Self::Cycle, Self::Reactive];
    pub fn from_u8(v: u8) -> Option<Self> {
        Self::ALL.into_iter().find(|m| *m as u8 == v)
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Static => "static",
            Self::Breathing => "breathing",
            Self::Cycle => "cycle",
            Self::Reactive => "reactive",
        }
    }
    pub fn from_name(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|m| m.name() == s)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Led {
    pub mode: LedMode,
    /// 0..=100 (percent; this model does not use 0-4)
    pub brightness: u8,
    pub rgb: [u8; 3],
}

pub fn req_get_led() -> Packet {
    request(CMD_GET_LED, &[0])
}

pub fn parse_led(r: &Packet) -> Result<Led, ProtoError> {
    check(r)?;
    Ok(Led {
        mode: LedMode::from_u8(r[4]).ok_or(ProtoError::Malformed("LED modu"))?,
        brightness: r[5],
        rgb: [r[6], r[7], r[8]],
    })
}

pub fn req_set_led(led: &Led) -> Result<Packet, ProtoError> {
    if led.brightness > 100 {
        return Err(ProtoError::OutOfRange("brightness 0..=100"));
    }
    Ok(request(
        CMD_SET_LED,
        &[
            0,
            0,
            led.mode as u8,
            led.brightness,
            led.rgb[0],
            led.rgb[1],
            led.rgb[2],
        ],
    ))
}

// ------------------------------------------------------------- buttons

/// Physical buttons: (name, ASUS code). The order matches the GET_BUTTONS response index.
pub const BUTTONS: [(&str, u8); NUM_BUTTONS] = [
    ("left", 0xf0),
    ("right", 0xf1),
    ("middle", 0xf2),
    ("back", 0xe4),
    ("forward", 0xe5),
    ("dpi", 0xe6),
    ("wheel-up", 0xe8),
    ("wheel-down", 0xe9),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionKind {
    Key = 0,
    Button = 1,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Binding {
    pub code: u8,
    pub kind: ActionKind,
}

pub const DISABLED: Binding = Binding {
    code: 0xff,
    kind: ActionKind::Button,
};

/// Mouse/special action targets (kind = Button). The right-side back/forward codes
/// (0xe1, 0xe2) are left out: the M3 Gen II stores them as "disabled".
pub const BUTTON_TARGETS: [(&str, u8); 9] = [
    ("left", 0xf0),
    ("right", 0xf1),
    ("middle", 0xf2),
    ("back", 0xe4),
    ("forward", 0xe5),
    ("dpi-cycle", 0xe6),
    ("dpi-target", 0xe7),
    ("wheel-up", 0xe8),
    ("wheel-down", 0xe9),
];

pub fn req_get_buttons() -> Packet {
    request(CMD_GET_BUTTONS, &[0])
}

pub fn parse_buttons(r: &Packet) -> Result<[Binding; NUM_BUTTONS], ProtoError> {
    check(r)?;
    let mut out = [DISABLED; NUM_BUTTONS];
    for (i, b) in out.iter_mut().enumerate() {
        let (code, kind) = (r[4 + i * 2], r[5 + i * 2]);
        *b = Binding {
            code,
            kind: if kind == 0 {
                ActionKind::Key
            } else {
                ActionKind::Button
            },
        };
    }
    Ok(out)
}

/// `src_code`: ASUS code of the physical button, `dst`: the new action.
pub fn req_set_button(src_code: u8, dst: Binding) -> Packet {
    // params[2]=source, [3]=1 (physical button), [4]=target code, [5]=target kind
    request(
        CMD_SET_BUTTON,
        &[0, 0, src_code, 1, dst.code, dst.kind as u8],
    )
}

/// Keyboard keys: (name, ASUS code == HID usage), limited to codes known to be valid.
pub fn key_code(name: &str) -> Option<u8> {
    let n = name.to_ascii_lowercase();
    if n.len() == 1 {
        let c = n.as_bytes()[0];
        return match c {
            b'a'..=b'z' => Some(0x04 + (c - b'a')),
            b'1'..=b'9' => Some(0x1e + (c - b'1')),
            b'0' => Some(0x27),
            _ => None,
        };
    }
    if let Some(f) = n.strip_prefix('f').and_then(|x| x.parse::<u8>().ok())
        && (1..=12).contains(&f)
    {
        return Some(0x3a + f - 1);
    }
    Some(match n.as_str() {
        "enter" => 0x28,
        "esc" => 0x29,
        "backspace" => 0x2a,
        "tab" => 0x2b,
        "space" => 0x2c,
        "minus" => 0x2d,
        "grave" => 0x35,
        "home" => 0x4a,
        "pageup" => 0x4b,
        "delete" => 0x4c,
        "pagedown" => 0x4e,
        "right" => 0x4f,
        "left" => 0x50,
        "down" => 0x51,
        "up" => 0x52,
        _ => return None,
    })
}

pub fn key_name(code: u8) -> Option<String> {
    const NAMED: [&str; 15] = [
        "enter",
        "esc",
        "backspace",
        "tab",
        "space",
        "minus",
        "grave",
        "home",
        "pageup",
        "delete",
        "pagedown",
        "right",
        "left",
        "down",
        "up",
    ];
    match code {
        0x04..=0x1d => Some(((b'a' + code - 0x04) as char).to_string()),
        0x1e..=0x26 => Some(((b'1' + code - 0x1e) as char).to_string()),
        0x27 => Some("0".into()),
        0x3a..=0x45 => Some(format!("f{}", code - 0x3a + 1)),
        _ => NAMED
            .iter()
            .find(|n| key_code(n) == Some(code))
            .map(|s| s.to_string()),
    }
}

pub fn describe(b: Binding) -> String {
    if b.code == 0xff {
        return "disabled".into();
    }
    match b.kind {
        ActionKind::Button => BUTTON_TARGETS
            .iter()
            .find(|(_, c)| *c == b.code)
            .map(|(n, _)| n.to_string())
            .unwrap_or_else(|| format!("button:0x{:02x}", b.code)),
        ActionKind::Key => key_name(b.code)
            .map(|n| format!("key:{n}"))
            .unwrap_or_else(|| format!("key:0x{:02x}", b.code)),
    }
}

/// Parses "left", "disabled", "key:a" and "key:0x2b".
pub fn parse_target(s: &str) -> Option<Binding> {
    if s == "disabled" || s == "none" {
        return Some(DISABLED);
    }
    if let Some(k) = s.strip_prefix("key:") {
        let code = match k.strip_prefix("0x") {
            Some(h) => u8::from_str_radix(h, 16).ok()?,
            None => key_code(k)?,
        };
        return Some(Binding {
            code,
            kind: ActionKind::Key,
        });
    }
    BUTTON_TARGETS
        .iter()
        .find(|(n, _)| *n == s)
        .map(|(_, c)| Binding {
            code: *c,
            kind: ActionKind::Button,
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn resp(bytes: &[(usize, u8)]) -> Packet {
        let mut p = [0u8; PACKET];
        for &(i, v) in bytes {
            p[i] = v;
        }
        p
    }

    #[test]
    fn request_layout_matches_reference() {
        // SET_LED = 0x2851 -> bytes 0x51,0x28; params[0]=index, [2]=mode ...
        let p = req_set_led(&Led {
            mode: LedMode::Breathing,
            brightness: 60,
            rgb: [1, 2, 3],
        })
        .unwrap();
        assert_eq!(&p[..9], &[0x51, 0x28, 0, 0, 1, 60, 1, 2, 3]);
    }

    #[test]
    fn dpi_roundtrip() {
        let p = req_set_dpi(2, 800).unwrap();
        assert_eq!(&p[..6], &[0x51, 0x31, 2, 0, 15, 0]);
        let r = resp(&[
            (4, 7),
            (6, 15),
            (8, 31),
            (10, 63),
            (12, 3),
            (14, 2),
            (16, 1),
        ]);
        let s = parse_settings(&r).unwrap();
        assert_eq!(s.dpi, [400, 800, 1600, 3200]);
        assert_eq!((s.rate_hz, s.debounce_ms, s.snapping), (1000, 12, true));
    }

    #[test]
    fn dpi_validation() {
        assert!(req_set_dpi(4, 800).is_err());
        assert!(req_set_dpi(0, 90).is_err());
        assert!(req_set_dpi(0, 8050).is_err());
        assert!(req_set_dpi(0, 825).is_err());
        assert!(req_set_dpi(0, 8000).is_ok());
    }

    #[test]
    fn rate_debounce_fields() {
        assert_eq!(&req_set_rate(500).unwrap()[2..6], &[4, 0, 2, 0]);
        assert_eq!(&req_set_debounce(32).unwrap()[2..6], &[5, 0, 7, 0]);
        assert_eq!(&req_set_snapping(true)[2..6], &[6, 0, 1, 0]);
        assert!(req_set_rate(300).is_err());
    }

    #[test]
    fn button_encode_decode() {
        let p = req_set_button(0xe4, parse_target("key:a").unwrap());
        assert_eq!(&p[..8], &[0x51, 0x21, 0, 0, 0xe4, 1, 0x04, 0]);
        let mut r = [0u8; PACKET];
        for (i, (_, c)) in BUTTONS.iter().enumerate() {
            r[4 + i * 2] = *c;
            r[5 + i * 2] = 1;
        }
        let b = parse_buttons(&r).unwrap();
        assert_eq!(describe(b[0]), "left");
        assert_eq!(describe(b[5]), "dpi-cycle");
    }

    #[test]
    fn error_status() {
        let r = resp(&[(0, 0xff), (1, 0xaa)]);
        assert_eq!(parse_led(&r), Err(ProtoError::DeviceError));
    }

    #[test]
    fn keys() {
        assert_eq!(key_code("a"), Some(0x04));
        assert_eq!(key_code("0"), Some(0x27));
        assert_eq!(key_code("F12"), Some(0x45));
        assert_eq!(key_name(0x04).as_deref(), Some("a"));
        assert_eq!(key_name(0x28).as_deref(), Some("enter"));
    }

    #[test]
    fn profile_parse() {
        let r = resp(&[(10, 1), (11, 3), (15, 1), (14, 2), (13, 3)]);
        let p = parse_profile(&r).unwrap();
        assert_eq!(
            (p.profile, p.dpi_slot, p.fw_primary),
            (1, Some(2), (1, 2, 3))
        );
    }

    #[test]
    fn options_the_mouse_ignores_are_not_offered() {
        for name in ["rainbow", "custom", "battery"] {
            assert!(LedMode::from_name(name).is_none(), "{name}");
        }
        for name in ["back-r", "forward-r"] {
            assert!(parse_target(name).is_none(), "{name}");
        }
        assert_eq!(LedMode::from_u8(4), Some(LedMode::Reactive));
    }
}
