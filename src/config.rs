// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 dinler03

//! The whole editable state of a profile: read it, change it, write back only what changed.

use crate::device::Mouse;
use crate::proto::*;
use std::error::Error;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub settings: Settings,
    pub led: Led,
    pub buttons: [Binding; NUM_BUTTONS],
}

/// Refuses configurations that would leave no way to left-click.
pub fn validate(c: &Config) -> Result<(), ProtoError> {
    let left = Binding {
        code: 0xf0,
        kind: ActionKind::Button,
    };
    if c.buttons.contains(&left) {
        Ok(())
    } else {
        Err(ProtoError::OutOfRange(
            "at least one button must remain a left click",
        ))
    }
}

/// Packets needed to turn `old` into `new`. Everything is validated before anything is sent.
pub fn changes(old: &Config, new: &Config) -> Result<Vec<Packet>, ProtoError> {
    validate(new)?;
    let mut out = Vec::new();
    let (a, b) = (&old.settings, &new.settings);
    for (slot, (x, y)) in a.dpi.iter().zip(&b.dpi).enumerate() {
        if x != y {
            out.push(req_set_dpi(slot, *y)?);
        }
    }
    if a.rate_hz != b.rate_hz {
        out.push(req_set_rate(b.rate_hz)?);
    }
    if a.debounce_ms != b.debounce_ms {
        out.push(req_set_debounce(b.debounce_ms)?);
    }
    if a.snapping != b.snapping {
        out.push(req_set_snapping(b.snapping));
    }
    if old.led != new.led {
        out.push(req_set_led(&new.led)?);
    }
    for (i, (_, code)) in BUTTONS.iter().enumerate() {
        if old.buttons[i] != new.buttons[i] {
            out.push(req_set_button(*code, new.buttons[i]));
        }
    }
    Ok(out)
}

/// Reads the active profile from the mouse.
pub fn read(m: &mut Mouse) -> Result<(ProfileInfo, Config), Box<dyn Error>> {
    let profile = parse_profile(&m.xfer(&req_get_profile())?)?;
    let settings = parse_settings(&m.xfer(&req_get_settings())?)?;
    let led = parse_led(&m.xfer(&req_get_led())?)?;
    let buttons = parse_buttons(&m.xfer(&req_get_buttons())?)?;
    Ok((
        profile,
        Config {
            settings,
            led,
            buttons,
        },
    ))
}

/// Writes the differences; with `save`, also persists them in the mouse's memory.
pub fn apply(m: &mut Mouse, old: &Config, new: &Config, save: bool) -> Result<(), Box<dyn Error>> {
    for packet in changes(old, new)? {
        m.xfer(&packet)?;
    }
    if save {
        m.xfer(&req_save())?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Config {
        let mut buttons = [DISABLED; NUM_BUTTONS];
        for (i, (_, code)) in BUTTONS.iter().enumerate() {
            buttons[i] = Binding {
                code: *code,
                kind: ActionKind::Button,
            };
        }
        Config {
            settings: Settings {
                dpi: [400, 800, 1600, 3200],
                rate_hz: 1000,
                debounce_ms: 4,
                snapping: false,
            },
            led: Led {
                mode: LedMode::Static,
                brightness: 100,
                rgb: [255, 0, 255],
            },
            buttons,
        }
    }

    #[test]
    fn unchanged_sends_nothing() {
        assert!(changes(&sample(), &sample()).unwrap().is_empty());
    }

    #[test]
    fn only_changed_fields_are_sent() {
        let mut new = sample();
        new.settings.dpi[1] = 900;
        new.led.brightness = 40;
        new.buttons[3] = parse_target("key:a").unwrap();
        let p = changes(&sample(), &new).unwrap();
        assert_eq!(p.len(), 3);
        assert_eq!(p[0], req_set_dpi(1, 900).unwrap());
        assert_eq!(p[1], req_set_led(&new.led).unwrap());
        assert_eq!(p[2], req_set_button(0xe4, new.buttons[3]));
    }

    #[test]
    fn losing_left_click_is_refused() {
        let mut new = sample();
        new.buttons[0] = DISABLED;
        assert!(changes(&sample(), &new).is_err());
        // Swapping left and right keeps a left click available.
        new.buttons[0] = Binding {
            code: 0xf1,
            kind: ActionKind::Button,
        };
        new.buttons[1] = Binding {
            code: 0xf0,
            kind: ActionKind::Button,
        };
        assert!(changes(&sample(), &new).is_ok());
    }

    #[test]
    fn invalid_value_sends_nothing() {
        let mut new = sample();
        new.settings.dpi[0] = 500;
        new.settings.rate_hz = 300;
        assert!(changes(&sample(), &new).is_err());
    }
}
