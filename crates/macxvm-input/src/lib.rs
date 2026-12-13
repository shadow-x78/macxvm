// MacXVM - input translation (Apache-2.0)
// https://github.com/shadow-x78/macxvm

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ModifierPolicy {
    pub super_is_command: bool,
}

impl Default for ModifierPolicy {
    fn default() -> Self {
        Self {
            super_is_command: true,
        }
    }
}

pub fn evdev_to_qcode(code: u16) -> Option<&'static str> {
    let qcode = match code {
        1 => "esc",
        2 => "1",
        3 => "2",
        4 => "3",
        5 => "4",
        6 => "5",
        7 => "6",
        8 => "7",
        9 => "8",
        10 => "9",
        11 => "0",
        12 => "minus",
        13 => "equal",
        14 => "backspace",
        15 => "tab",
        16 => "q",
        17 => "w",
        18 => "e",
        19 => "r",
        20 => "t",
        21 => "y",
        22 => "u",
        23 => "i",
        24 => "o",
        25 => "p",
        26 => "bracket_left",
        27 => "bracket_right",
        28 => "ret",
        29 => "ctrl",
        30 => "a",
        31 => "s",
        32 => "d",
        33 => "f",
        34 => "g",
        35 => "h",
        36 => "j",
        37 => "k",
        38 => "l",
        39 => "semicolon",
        40 => "apostrophe",
        41 => "grave_accent",
        42 => "shift",
        43 => "backslash",
        44 => "z",
        45 => "x",
        46 => "c",
        47 => "v",
        48 => "b",
        49 => "n",
        50 => "m",
        51 => "comma",
        52 => "dot",
        53 => "slash",
        54 => "shift_r",
        55 => "kp_multiply",
        56 => "alt",
        57 => "spc",
        58 => "caps_lock",
        59..=68 => return Some(function_key(code - 58)),
        69 => "num_lock",
        70 => "scroll_lock",
        71 => "kp_7",
        72 => "kp_8",
        73 => "kp_9",
        74 => "kp_subtract",
        75 => "kp_4",
        76 => "kp_5",
        77 => "kp_6",
        78 => "kp_add",
        79 => "kp_1",
        80 => "kp_2",
        81 => "kp_3",
        82 => "kp_0",
        83 => "kp_decimal",
        86 => "less",
        87 => "f11",
        88 => "f12",
        96 => "kp_enter",
        97 => "ctrl_r",
        98 => "kp_divide",
        99 => "sysrq",
        100 => "alt_r",
        102 => "home",
        103 => "up",
        104 => "pgup",
        105 => "left",
        106 => "right",
        107 => "end",
        108 => "down",
        109 => "pgdn",
        110 => "insert",
        111 => "delete",
        119 => "pause",
        125 => "meta_l",
        126 => "meta_r",
        127 => "menu",
        _ => return None,
    };
    Some(qcode)
}

fn function_key(n: u16) -> &'static str {
    match n {
        1 => "f1",
        2 => "f2",
        3 => "f3",
        4 => "f4",
        5 => "f5",
        6 => "f6",
        7 => "f7",
        8 => "f8",
        9 => "f9",
        10 => "f10",
        _ => "f1",
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PointerButton {
    Left,
    Middle,
    Right,
    WheelUp,
    WheelDown,
    WheelLeft,
    WheelRight,
}

impl PointerButton {
    pub fn qcode(self) -> &'static str {
        match self {
            PointerButton::Left => "left",
            PointerButton::Middle => "middle",
            PointerButton::Right => "right",
            PointerButton::WheelUp => "wheel-up",
            PointerButton::WheelDown => "wheel-down",
            PointerButton::WheelLeft => "wheel-left",
            PointerButton::WheelRight => "wheel-right",
        }
    }
}

pub fn qcode_for(code: u16, policy: ModifierPolicy) -> Option<&'static str> {
    let qcode = evdev_to_qcode(code)?;
    if policy.super_is_command {
        return Some(qcode);
    }
    Some(match code {
        29 => "meta_l",
        97 => "meta_r",
        125 => "ctrl",
        126 => "ctrl_r",
        _ => qcode,
    })
}

pub fn keyval_to_evdev(keyval: u32) -> Option<u16> {
    let control = match keyval {
        0xff0d => 28,
        0xff1b => 1,
        0xff08 => 14,
        0xff09 => 15,
        0xffff => 111,
        0xff50 => 102,
        0xff51 => 105,
        0xff52 => 103,
        0xff53 => 106,
        0xff54 => 108,
        0xff55 => 104,
        0xff56 => 109,
        0xff57 => 107,
        0xffe1 => 42,
        0xffe2 => 54,
        0xffe3 => 29,
        0xffe4 => 97,
        0xffe7 => 125,
        0xffe8 => 126,
        0xffe9 => 56,
        0xffea => 100,
        0xffeb => 125,
        0xffec => 126,
        0xffe5 => 58,
        0xff13 => 119,
        0xff61 => 99,
        0xff67 => 127,
        0xffc8 => 87,
        0xffc9 => 88,
        _ => {
            if (0xffbe..=0xffc7).contains(&keyval) {
                return Some(59 + (keyval - 0xffbe) as u16);
            }
            return char_to_evdev(char::from_u32(keyval)?);
        }
    };
    Some(control)
}

pub fn char_to_evdev(ch: char) -> Option<u16> {
    let lower = ch.to_ascii_lowercase();
    if let Some(index) = "qwertyuiop".find(lower) {
        return Some(16 + index as u16);
    }
    if let Some(index) = "asdfghjkl".find(lower) {
        return Some(30 + index as u16);
    }
    if let Some(index) = "zxcvbnm".find(lower) {
        return Some(44 + index as u16);
    }
    let code = match lower {
        '0' => 11,
        '1'..='9' => 2 + (lower as u8 - b'1') as u16,
        ' ' => 57,
        '-' | '_' => 12,
        '=' | '+' => 13,
        '[' | '{' => 26,
        ']' | '}' => 27,
        ';' | ':' => 39,
        '\\' | '|' => 43,
        ',' | '<' => 51,
        '.' | '>' => 52,
        '/' | '?' => 53,
        '`' | '~' => 41,
        '\n' => 28,
        '\t' => 15,
        '!' => 2,
        '@' => 3,
        '#' => 4,
        '$' => 5,
        '%' => 6,
        '^' => 7,
        '&' => 8,
        '*' => 9,
        '(' => 10,
        ')' => 11,
        '\'' | '"' => 40,
        _ => return None,
    };
    Some(code)
}

#[cfg(test)]
mod keyval_tests {
    use super::*;

    #[test]
    fn gtk_letters_and_digits_map_to_positions() {
        assert_eq!(keyval_to_evdev(u32::from('a')), Some(30));
        assert_eq!(keyval_to_evdev(u32::from('z')), Some(44));
        assert_eq!(keyval_to_evdev(u32::from('0')), Some(11));
        assert_eq!(keyval_to_evdev(u32::from('9')), Some(10));
        assert_eq!(keyval_to_evdev(u32::from(' ')), Some(57));
    }

    #[test]
    fn gtk_control_keys_map_to_positions() {
        assert_eq!(keyval_to_evdev(0xff0d), Some(28));
        assert_eq!(keyval_to_evdev(0xff1b), Some(1));
        assert_eq!(keyval_to_evdev(0xff08), Some(14));
        assert_eq!(keyval_to_evdev(0xffe1), Some(42));
        assert_eq!(keyval_to_evdev(0xffeb), Some(125));
        assert_eq!(keyval_to_evdev(0xffbe), Some(59));
        assert_eq!(keyval_to_evdev(0xffc8), Some(87));
        assert_eq!(keyval_to_evdev(0xffc9), Some(88));
    }

    #[test]
    fn shifted_symbols_use_the_unshifted_key() {
        assert_eq!(keyval_to_evdev(u32::from('!')), Some(2));
        assert_eq!(keyval_to_evdev(u32::from('?')), Some(53));
        assert_eq!(keyval_to_evdev(u32::from('_')), Some(12));
        assert_eq!(keyval_to_evdev(u32::from('"')), Some(40));
    }

    #[test]
    fn an_unknown_keyval_is_dropped() {
        assert_eq!(keyval_to_evdev(0x123456), None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letters_and_punctuation_map_to_positions() {
        assert_eq!(evdev_to_qcode(30), Some("a"));
        assert_eq!(evdev_to_qcode(44), Some("z"));
        assert_eq!(evdev_to_qcode(28), Some("ret"));
        assert_eq!(evdev_to_qcode(57), Some("spc"));
    }

    #[test]
    fn function_keys_map_in_order() {
        for (code, name) in [(59, "f1"), (60, "f2"), (68, "f10")] {
            assert_eq!(evdev_to_qcode(code), Some(name));
        }
    }

    #[test]
    fn unknown_keys_are_dropped() {
        assert!(evdev_to_qcode(0).is_none());
        assert!(evdev_to_qcode(500).is_none());
    }

    #[test]
    fn the_windows_policy_swaps_ctrl_and_super() {
        let policy = ModifierPolicy {
            super_is_command: false,
        };
        assert_eq!(qcode_for(29, policy), Some("meta_l"));
        assert_eq!(qcode_for(125, policy), Some("ctrl"));
        assert_eq!(qcode_for(30, policy), Some("a"));
        assert_eq!(qcode_for(42, policy), Some("shift"));
    }
}
