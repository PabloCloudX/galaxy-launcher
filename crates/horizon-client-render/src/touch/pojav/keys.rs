//! PojavLauncher keycode <-> Horizon input token mapping.
//!
//! Pojav stores control bindings as GLFW keycodes (see `LwjglGlfwKeycode.java`)
//! plus the negative special-button codes from `ControlData.java`
//! (`SPECIALBTN_*`, -1..-9). Horizon stores input bindings as the InputConstants
//! tokens used by `horizon_client_input::keybinds` (e.g. `key.keyboard.w`,
//! `key.mouse.left`, `mouse.scroll.up`, `action:...`).
//!
//! This module is the single translation table between the two. Every token
//! emitted here is validated against the Horizon key tables (and
//! `CustomButton::valid_token`), except the two Pojav-only action tokens
//! `action:pojav.keyboard` and `action:pojav.toggle_controls`, which the touch
//! layer handles itself.
//!
//! Keys with no equivalent Horizon token:
//! * GLFW_KEY_WORLD_2 (162): Horizon has `key.keyboard.world.1` (IntlBackslash)
//!   but no `world.2` token, so it maps to `key.keyboard.unknown`.
//! * GLFW_KEY_F25 (314): Horizon lists F1..F24 only, so it maps to
//!   `key.keyboard.unknown`.
//! All other GLFW printable, function, navigation, keypad and modifier keys map
//! 1:1. Left/Right Super use Horizon's `key.keyboard.left.win` /
//! `key.keyboard.right.win` names, and keypad keys use
//! `key.keyboard.keypad.*`.

pub const KEYBOARD_TOKEN: &str = "action:pojav.keyboard";
pub const TOGGLE_CONTROLS_TOKEN: &str = "action:pojav.toggle_controls";

pub const UNKNOWN_TOKEN: &str = "key.keyboard.unknown";

/// Pojav special negative keycodes (-1..-9) to Horizon token.
pub fn special_token(code: i32) -> Option<&'static str> {
    Some(match code {
        -1 => KEYBOARD_TOKEN,
        -2 => TOGGLE_CONTROLS_TOKEN,
        -3 => "key.mouse.left",
        -4 => "key.mouse.right",
        -5 => "mouse.virtual.toggle",
        -6 => "key.mouse.middle",
        -7 => "mouse.scroll.up",
        -8 => "mouse.scroll.down",
        -9 => "key.keyboard.escape",
        _ => return None,
    })
}

/// (Pojav GLFW keycode, Horizon token, friendly display label).
///
/// GLFW keycodes come from `LwjglGlfwKeycode.java`. Keys without a Horizon
/// token (World2, F25) are intentionally omitted and fall back to
/// `key.keyboard.unknown`; see the module comment.
const KEYS: &[(i32, &str, &str)] = &[
    // Printable keys.
    (32, "key.keyboard.space", "Space"),
    (39, "key.keyboard.apostrophe", "Apostrophe"),
    (44, "key.keyboard.comma", "Comma"),
    (45, "key.keyboard.minus", "Minus"),
    (46, "key.keyboard.period", "Period"),
    (47, "key.keyboard.slash", "Slash"),
    (48, "key.keyboard.0", "0"),
    (49, "key.keyboard.1", "1"),
    (50, "key.keyboard.2", "2"),
    (51, "key.keyboard.3", "3"),
    (52, "key.keyboard.4", "4"),
    (53, "key.keyboard.5", "5"),
    (54, "key.keyboard.6", "6"),
    (55, "key.keyboard.7", "7"),
    (56, "key.keyboard.8", "8"),
    (57, "key.keyboard.9", "9"),
    (59, "key.keyboard.semicolon", "Semicolon"),
    (61, "key.keyboard.equal", "Equal"),
    (65, "key.keyboard.a", "A"),
    (66, "key.keyboard.b", "B"),
    (67, "key.keyboard.c", "C"),
    (68, "key.keyboard.d", "D"),
    (69, "key.keyboard.e", "E"),
    (70, "key.keyboard.f", "F"),
    (71, "key.keyboard.g", "G"),
    (72, "key.keyboard.h", "H"),
    (73, "key.keyboard.i", "I"),
    (74, "key.keyboard.j", "J"),
    (75, "key.keyboard.k", "K"),
    (76, "key.keyboard.l", "L"),
    (77, "key.keyboard.m", "M"),
    (78, "key.keyboard.n", "N"),
    (79, "key.keyboard.o", "O"),
    (80, "key.keyboard.p", "P"),
    (81, "key.keyboard.q", "Q"),
    (82, "key.keyboard.r", "R"),
    (83, "key.keyboard.s", "S"),
    (84, "key.keyboard.t", "T"),
    (85, "key.keyboard.u", "U"),
    (86, "key.keyboard.v", "V"),
    (87, "key.keyboard.w", "W"),
    (88, "key.keyboard.x", "X"),
    (89, "key.keyboard.y", "Y"),
    (90, "key.keyboard.z", "Z"),
    (91, "key.keyboard.left.bracket", "Left Bracket"),
    (92, "key.keyboard.backslash", "Backslash"),
    (93, "key.keyboard.right.bracket", "Right Bracket"),
    (96, "key.keyboard.grave.accent", "Grave Accent"),
    (161, "key.keyboard.world.1", "World 1"),
    // 162 (GLFW_KEY_WORLD_2) has no Horizon token -> unknown.
    // Function and navigation keys.
    (256, "key.keyboard.escape", "Escape"),
    (257, "key.keyboard.enter", "Enter"),
    (258, "key.keyboard.tab", "Tab"),
    (259, "key.keyboard.backspace", "Backspace"),
    (260, "key.keyboard.insert", "Insert"),
    (261, "key.keyboard.delete", "Delete"),
    (262, "key.keyboard.right", "Right"),
    (263, "key.keyboard.left", "Left"),
    (264, "key.keyboard.down", "Down"),
    (265, "key.keyboard.up", "Up"),
    (266, "key.keyboard.page.up", "Page Up"),
    (267, "key.keyboard.page.down", "Page Down"),
    (268, "key.keyboard.home", "Home"),
    (269, "key.keyboard.end", "End"),
    (280, "key.keyboard.caps.lock", "Caps Lock"),
    (281, "key.keyboard.scroll.lock", "Scroll Lock"),
    (282, "key.keyboard.num.lock", "Num Lock"),
    (283, "key.keyboard.print.screen", "Print Screen"),
    (284, "key.keyboard.pause", "Pause"),
    (290, "key.keyboard.f1", "F1"),
    (291, "key.keyboard.f2", "F2"),
    (292, "key.keyboard.f3", "F3"),
    (293, "key.keyboard.f4", "F4"),
    (294, "key.keyboard.f5", "F5"),
    (295, "key.keyboard.f6", "F6"),
    (296, "key.keyboard.f7", "F7"),
    (297, "key.keyboard.f8", "F8"),
    (298, "key.keyboard.f9", "F9"),
    (299, "key.keyboard.f10", "F10"),
    (300, "key.keyboard.f11", "F11"),
    (301, "key.keyboard.f12", "F12"),
    (302, "key.keyboard.f13", "F13"),
    (303, "key.keyboard.f14", "F14"),
    (304, "key.keyboard.f15", "F15"),
    (305, "key.keyboard.f16", "F16"),
    (306, "key.keyboard.f17", "F17"),
    (307, "key.keyboard.f18", "F18"),
    (308, "key.keyboard.f19", "F19"),
    (309, "key.keyboard.f20", "F20"),
    (310, "key.keyboard.f21", "F21"),
    (311, "key.keyboard.f22", "F22"),
    (312, "key.keyboard.f23", "F23"),
    (313, "key.keyboard.f24", "F24"),
    // 314 (GLFW_KEY_F25) has no Horizon token -> unknown.
    // Keypad.
    (320, "key.keyboard.keypad.0", "KP 0"),
    (321, "key.keyboard.keypad.1", "KP 1"),
    (322, "key.keyboard.keypad.2", "KP 2"),
    (323, "key.keyboard.keypad.3", "KP 3"),
    (324, "key.keyboard.keypad.4", "KP 4"),
    (325, "key.keyboard.keypad.5", "KP 5"),
    (326, "key.keyboard.keypad.6", "KP 6"),
    (327, "key.keyboard.keypad.7", "KP 7"),
    (328, "key.keyboard.keypad.8", "KP 8"),
    (329, "key.keyboard.keypad.9", "KP 9"),
    (330, "key.keyboard.keypad.period", "KP Decimal"),
    (331, "key.keyboard.keypad.divide", "KP Divide"),
    (332, "key.keyboard.keypad.multiply", "KP Multiply"),
    (333, "key.keyboard.keypad.subtract", "KP Subtract"),
    (334, "key.keyboard.keypad.add", "KP Add"),
    (335, "key.keyboard.keypad.enter", "KP Enter"),
    (336, "key.keyboard.keypad.equal", "KP Equal"),
    // Modifiers and menu.
    (340, "key.keyboard.left.shift", "LShift"),
    (341, "key.keyboard.left.control", "LCtrl"),
    (342, "key.keyboard.left.alt", "LAlt"),
    (343, "key.keyboard.left.win", "LSuper"),
    (344, "key.keyboard.right.shift", "RShift"),
    (345, "key.keyboard.right.control", "RCtrl"),
    (346, "key.keyboard.right.alt", "RAlt"),
    (347, "key.keyboard.right.win", "RSuper"),
    (348, "key.keyboard.menu", "Menu"),
];

/// Map Pojav `ControlData.keycode` int to a Horizon token.
///
/// Negative codes are the Pojav special buttons (`special_token`). 0
/// (`GLFW_KEY_UNKNOWN`), mouse button codes 0..2 (Pojav uses -3/-4/-6 for
/// those), and any unmapped/unsupported code become `key.keyboard.unknown`.
pub fn glfw_to_token(code: i32) -> String {
    if code < 0 {
        return special_token(code).unwrap_or(UNKNOWN_TOKEN).to_owned();
    }
    KEYS.iter()
        .find(|(k, _, _)| *k == code)
        .map(|(_, token, _)| (*token).to_owned())
        .unwrap_or_else(|| UNKNOWN_TOKEN.to_owned())
}

/// Inverse: Horizon token -> Pojav keycode (special -1..-9 or GLFW code).
///
/// `key.keyboard.unknown` returns `None` (the caller writes 0). Note that the
/// escape token maps to the special MENU code -9 on export, matching Pojav's
/// `SPECIALBTN_MENU`; on import both -9 and GLFW 256 produce the escape token.
pub fn token_to_glfw(token: &str) -> Option<i32> {
    match token {
        KEYBOARD_TOKEN => return Some(-1),
        TOGGLE_CONTROLS_TOKEN => return Some(-2),
        "key.mouse.left" => return Some(-3),
        "key.mouse.right" => return Some(-4),
        "mouse.virtual.toggle" => return Some(-5),
        "key.mouse.middle" => return Some(-6),
        "mouse.scroll.up" => return Some(-7),
        "mouse.scroll.down" => return Some(-8),
        "key.keyboard.escape" => return Some(-9),
        UNKNOWN_TOKEN | "" => return None,
        _ => {}
    }
    KEYS.iter()
        .find(|(_, candidate, _)| *candidate == token)
        .map(|(code, _, _)| *code)
}

/// Friendly display label for a Pojav keycode (GLFW code or negative special).
pub fn glfw_key_name(code: i32) -> Option<&'static str> {
    if code < 0 {
        return Some(match code {
            -1 => "Keyboard",
            -2 => "GUI",
            -3 => "LMB",
            -4 => "RMB",
            -5 => "Mouse",
            -6 => "MMB",
            -7 => "Scroll Up",
            -8 => "Scroll Down",
            -9 => "Menu",
            _ => return None,
        });
    }
    // Keys without a Horizon token still have a display label for Pojav UIs.
    match code {
        162 => return Some("World 2"),
        314 => return Some("F25"),
        _ => {}
    }
    KEYS.iter()
        .find(|(k, _, _)| *k == code)
        .map(|(_, _, label)| *label)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::touch::CustomButton;

    #[test]
    fn special_negative_keycodes_map_to_real_tokens_and_back() {
        let expected = [
            (-1, KEYBOARD_TOKEN),
            (-2, TOGGLE_CONTROLS_TOKEN),
            (-3, "key.mouse.left"),
            (-4, "key.mouse.right"),
            (-5, "mouse.virtual.toggle"),
            (-6, "key.mouse.middle"),
            (-7, "mouse.scroll.up"),
            (-8, "mouse.scroll.down"),
            (-9, "key.keyboard.escape"),
        ];
        for (code, token) in expected {
            assert_eq!(special_token(code), Some(token));
            assert_eq!(glfw_to_token(code), token);
            assert_eq!(token_to_glfw(token), Some(code));
            assert!(!token.is_empty());
            if token != KEYBOARD_TOKEN && token != TOGGLE_CONTROLS_TOKEN {
                assert!(CustomButton::valid_token(token), "{token} invalid");
            }
        }
        assert_eq!(special_token(0), None);
        assert_eq!(special_token(-10), None);
        assert_eq!(special_token(32), None);
    }

    #[test]
    fn unknown_and_invalid_codes_become_unknown() {
        for code in [0, 1, 2, 3, 31, 64, 123, 200, 255, 285, 289, 315, 319, 337, 339, 349, 500, -10, -100] {
            assert_eq!(glfw_to_token(code), UNKNOWN_TOKEN, "code {code}");
        }
        assert_eq!(token_to_glfw(UNKNOWN_TOKEN), None);
        assert_eq!(token_to_glfw(""), None);
        assert_eq!(token_to_glfw("bogus"), None);
        // Mouse button GLFW numbers 0..2 are not keycodes.
        assert_eq!(glfw_to_token(0), UNKNOWN_TOKEN);
        assert_eq!(glfw_to_token(1), UNKNOWN_TOKEN);
        assert_eq!(glfw_to_token(2), UNKNOWN_TOKEN);
    }

    #[test]
    fn representative_keys_map_to_expected_horizon_tokens() {
        assert_eq!(glfw_to_token(32), "key.keyboard.space");
        assert_eq!(glfw_to_token(65), "key.keyboard.a");
        assert_eq!(glfw_to_token(90), "key.keyboard.z");
        assert_eq!(glfw_to_token(48), "key.keyboard.0");
        assert_eq!(glfw_to_token(57), "key.keyboard.9");
        assert_eq!(glfw_to_token(39), "key.keyboard.apostrophe");
        assert_eq!(glfw_to_token(44), "key.keyboard.comma");
        assert_eq!(glfw_to_token(45), "key.keyboard.minus");
        assert_eq!(glfw_to_token(46), "key.keyboard.period");
        assert_eq!(glfw_to_token(47), "key.keyboard.slash");
        assert_eq!(glfw_to_token(59), "key.keyboard.semicolon");
        assert_eq!(glfw_to_token(61), "key.keyboard.equal");
        assert_eq!(glfw_to_token(91), "key.keyboard.left.bracket");
        assert_eq!(glfw_to_token(92), "key.keyboard.backslash");
        assert_eq!(glfw_to_token(93), "key.keyboard.right.bracket");
        assert_eq!(glfw_to_token(96), "key.keyboard.grave.accent");
        assert_eq!(glfw_to_token(161), "key.keyboard.world.1");
        assert_eq!(glfw_to_token(162), UNKNOWN_TOKEN);

        assert_eq!(glfw_to_token(256), "key.keyboard.escape");
        assert_eq!(glfw_to_token(257), "key.keyboard.enter");
        assert_eq!(glfw_to_token(258), "key.keyboard.tab");
        assert_eq!(glfw_to_token(259), "key.keyboard.backspace");
        assert_eq!(glfw_to_token(260), "key.keyboard.insert");
        assert_eq!(glfw_to_token(261), "key.keyboard.delete");
        assert_eq!(glfw_to_token(262), "key.keyboard.right");
        assert_eq!(glfw_to_token(263), "key.keyboard.left");
        assert_eq!(glfw_to_token(264), "key.keyboard.down");
        assert_eq!(glfw_to_token(265), "key.keyboard.up");
        assert_eq!(glfw_to_token(266), "key.keyboard.page.up");
        assert_eq!(glfw_to_token(267), "key.keyboard.page.down");
        assert_eq!(glfw_to_token(268), "key.keyboard.home");
        assert_eq!(glfw_to_token(269), "key.keyboard.end");
        assert_eq!(glfw_to_token(280), "key.keyboard.caps.lock");
        assert_eq!(glfw_to_token(281), "key.keyboard.scroll.lock");
        assert_eq!(glfw_to_token(282), "key.keyboard.num.lock");
        assert_eq!(glfw_to_token(283), "key.keyboard.print.screen");
        assert_eq!(glfw_to_token(284), "key.keyboard.pause");

        assert_eq!(glfw_to_token(290), "key.keyboard.f1");
        assert_eq!(glfw_to_token(301), "key.keyboard.f12");
        assert_eq!(glfw_to_token(313), "key.keyboard.f24");
        assert_eq!(glfw_to_token(314), UNKNOWN_TOKEN);

        assert_eq!(glfw_to_token(320), "key.keyboard.keypad.0");
        assert_eq!(glfw_to_token(329), "key.keyboard.keypad.9");
        assert_eq!(glfw_to_token(330), "key.keyboard.keypad.period");
        assert_eq!(glfw_to_token(331), "key.keyboard.keypad.divide");
        assert_eq!(glfw_to_token(332), "key.keyboard.keypad.multiply");
        assert_eq!(glfw_to_token(333), "key.keyboard.keypad.subtract");
        assert_eq!(glfw_to_token(334), "key.keyboard.keypad.add");
        assert_eq!(glfw_to_token(335), "key.keyboard.keypad.enter");
        assert_eq!(glfw_to_token(336), "key.keyboard.keypad.equal");

        assert_eq!(glfw_to_token(340), "key.keyboard.left.shift");
        assert_eq!(glfw_to_token(341), "key.keyboard.left.control");
        assert_eq!(glfw_to_token(342), "key.keyboard.left.alt");
        assert_eq!(glfw_to_token(343), "key.keyboard.left.win");
        assert_eq!(glfw_to_token(344), "key.keyboard.right.shift");
        assert_eq!(glfw_to_token(345), "key.keyboard.right.control");
        assert_eq!(glfw_to_token(346), "key.keyboard.right.alt");
        assert_eq!(glfw_to_token(347), "key.keyboard.right.win");
        assert_eq!(glfw_to_token(348), "key.keyboard.menu");
    }

    #[test]
    fn glfw_key_names_are_friendly() {
        assert_eq!(glfw_key_name(32), Some("Space"));
        assert_eq!(glfw_key_name(340), Some("LShift"));
        assert_eq!(glfw_key_name(256), Some("Escape"));
        assert_eq!(glfw_key_name(290), Some("F1"));
        assert_eq!(glfw_key_name(0), None);
        assert_eq!(glfw_key_name(500), None);
    }

    #[test]
    fn all_mapped_tokens_round_trip_and_are_valid() {
        for &(code, token, _label) in KEYS {
            assert!(!token.is_empty(), "empty token for {code}");
            assert_eq!(glfw_to_token(code), token, "forward map for {code}");
            assert!(CustomButton::valid_token(token), "invalid token {token} for {code}");
            let back = token_to_glfw(token).expect("mapped token must have inverse");
            if code == 256 {
                // Escape is imported from GLFW 256 but exported as special MENU -9.
                assert_eq!(back, -9);
                assert_eq!(glfw_to_token(back), "key.keyboard.escape");
            } else {
                assert_eq!(back, code, "round trip for {code} ({token})");
                assert_eq!(glfw_to_token(back), token);
            }
        }
        for code in -9..=-1 {
            let token = glfw_to_token(code);
            assert!(!token.is_empty());
            let back = token_to_glfw(&token).expect("special token must have inverse");
            assert_eq!(back, code, "special round trip for {code}");
        }
    }

    #[test]
    fn keypad_and_modifier_coverage_is_complete() {
        for code in 320..=336 {
            assert_ne!(glfw_to_token(code), UNKNOWN_TOKEN, "keypad {code} missing");
        }
        for code in [340, 341, 342, 343, 344, 345, 346, 347, 348] {
            assert_ne!(glfw_to_token(code), UNKNOWN_TOKEN, "modifier {code} missing");
        }
        for code in 290..=313 {
            assert_ne!(glfw_to_token(code), UNKNOWN_TOKEN, "function {code} missing");
        }
        for code in 65..=90 {
            assert_ne!(glfw_to_token(code), UNKNOWN_TOKEN, "letter {code} missing");
        }
        for code in 48..=57 {
            assert_ne!(glfw_to_token(code), UNKNOWN_TOKEN, "digit {code} missing");
        }
    }
}
