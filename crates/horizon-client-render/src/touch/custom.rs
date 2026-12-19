//! User-added keys share drawing/hit geometry and retain per-finger ownership.
use super::*;
use layout::Placement;
use serde::{Deserialize, Serialize};
/// PojavControl `SPECIALBTN_KEYBOARD`: opens the platform on-screen keyboard.
pub const POJAV_KEYBOARD_TOKEN: &str = "action:pojav.keyboard";
/// PojavControl `SPECIALBTN_TOGGLECTRL`: hides/shows the touch controls.
pub const POJAV_TOGGLE_CONTROLS_TOKEN: &str = "action:pojav.toggle_controls";
/// PojavControl `SPECIALBTN_MENU`: opens the in-game app menu.
pub const POJAV_APP_MENU_TOKEN: &str = "action:pojav.app_menu";
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CustomButton {
    pub key: String,
    #[serde(default)]
    pub second_key: String,
    #[serde(default)]
    pub third_key: String,
    #[serde(default)]
    pub fourth_key: String,
    #[serde(default)]
    pub custom_label: String,
    #[serde(default)]
    pub always_visible: bool,
    pub layouts: [Placement; 3],
    /// Native PojavControl drawer membership (main toggle button or aligned child).
    #[serde(default)]
    pub drawer: Option<layout::DrawerLink>,
    /// Raw Pojav control properties for lossless round-trip export.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pojav: Option<layout::PojavButtonMeta>,
}
impl CustomButton {
    pub fn new(key: String, index: usize) -> Self {
        Self {
            key,
            second_key: String::new(),
            third_key: String::new(),
            fourth_key: String::new(),
            custom_label: String::new(),
            always_visible: false,
            layouts: [Placement::new(
                0.68 + (index % 3) as f32 * 0.1,
                0.35 + (index / 3 % 3) as f32 * 0.12,
                0.105,
            ); 3],
            drawer: None,
            pojav: None,
        }
    }
    pub fn drawer_role(&self) -> layout::DrawerRole {
        self.drawer
            .as_ref()
            .map_or(layout::DrawerRole::None, |link| link.role)
    }
    pub fn is_drawer_main(&self) -> bool {
        self.drawer_role() == layout::DrawerRole::Main
    }
    pub fn is_drawer_child(&self) -> bool {
        self.drawer_role() == layout::DrawerRole::Child
    }
    pub fn valid_token(token: &str) -> bool {
        token == "key.keyboard.unknown"
            || crate::keybinds::key_code(token).is_some()
            || crate::keybinds::mouse_button(token).is_some()
            || matches!(
                token,
                "mouse.scroll.up" | "mouse.scroll.down" | "mouse.virtual.toggle" | "mouse.look"
            )
            || matches!(
                token,
                "action:pojav.keyboard"
                    | "action:pojav.toggle_controls"
                    | "action:pojav.app_menu"
            )
            || token
                .strip_prefix("action:")
                .is_some_and(|name| crate::keybinds::MAPPINGS.iter().any(|m| m.0 == name))
    }
    pub fn is_keyboard_binding(token: &str) -> bool {
        !token.is_empty()
            && token != "key.keyboard.unknown"
            && crate::keybinds::key_code(token).is_some()
    }
    pub fn is_mouse_binding(token: &str) -> bool {
        !token.is_empty()
            && token != "key.keyboard.unknown"
            && !Self::is_keyboard_binding(token)
            && Self::valid_token(token)
    }
    /// Sets a single exclusive binding (Keyboard OR Mouse), clearing any secondary/tertiary slots.
    pub fn set_exclusive_binding(&mut self, token: String) {
        self.key = token;
        self.second_key.clear();
        self.third_key.clear();
        self.fourth_key.clear();
    }
    pub fn event_slot(&self, slot: usize) -> &str {
        match slot {
            0 => &self.key,
            1 => &self.second_key,
            2 => &self.third_key,
            3 => &self.fourth_key,
            _ => "",
        }
    }
    pub fn set_event_slot(&mut self, slot: usize, token: String) {
        let normalized = if token.is_empty() || token == "key.keyboard.unknown" {
            String::new()
        } else {
            token
        };
        match slot {
            0 => {
                self.key = if normalized.is_empty() {
                    "key.keyboard.unknown".into()
                } else {
                    normalized
                };
            }
            1 => self.second_key = normalized,
            2 => self.third_key = normalized,
            3 => self.fourth_key = normalized,
            _ => {}
        }
    }
    pub fn token_dispatch_priority(token: &str) -> u8 {
        match token {
            "key.keyboard.1"
            | "key.keyboard.2"
            | "key.keyboard.3"
            | "key.keyboard.4"
            | "key.keyboard.5"
            | "key.keyboard.6"
            | "key.keyboard.7"
            | "key.keyboard.8"
            | "key.keyboard.9"
            | "action:key.hotbar.1"
            | "action:key.hotbar.2"
            | "action:key.hotbar.3"
            | "action:key.hotbar.4"
            | "action:key.hotbar.5"
            | "action:key.hotbar.6"
            | "action:key.hotbar.7"
            | "action:key.hotbar.8"
            | "action:key.hotbar.9"
            | "action:key.swapOffhand"
            | "key.keyboard.f"
            | "mouse.scroll.up"
            | "mouse.scroll.down" => 0,
            "key.keyboard.space"
            | "action:key.jump"
            | "key.keyboard.left.shift"
            | "key.keyboard.right.shift"
            | "action:key.sneak"
            | "key.keyboard.left.control"
            | "key.keyboard.right.control"
            | "action:key.sprint"
            | "key.keyboard.w"
            | "key.keyboard.a"
            | "key.keyboard.s"
            | "key.keyboard.d"
            | "action:key.forward"
            | "action:key.left"
            | "action:key.back"
            | "action:key.right" => 1,
            _ => 2,
        }
    }
    pub fn active_token_slices(&self) -> impl Iterator<Item = &str> + '_ {
        [
            self.key.as_str(),
            self.second_key.as_str(),
            self.third_key.as_str(),
            self.fourth_key.as_str(),
        ]
        .into_iter()
        .filter(|t| !t.is_empty() && *t != "key.keyboard.unknown" && Self::valid_token(t))
    }
    pub fn active_tokens(&self) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for t in [
            &self.key,
            &self.second_key,
            &self.third_key,
            &self.fourth_key,
        ] {
            if !t.is_empty()
                && t != "key.keyboard.unknown"
                && Self::valid_token(t)
                && !out.iter().any(|existing| existing == t)
            {
                out.push(t.clone());
            }
        }
        out.sort_by_key(|t| Self::token_dispatch_priority(t));
        out
    }
    pub fn label_cow(&self) -> std::borrow::Cow<'_, str> {
        let custom = self.custom_label.trim();
        if !custom.is_empty() {
            return std::borrow::Cow::Borrowed(custom);
        }
        let mut toks: [&str; 4] = [""; 4];
        let mut count = 0usize;
        for t in [
            self.key.as_str(),
            self.second_key.as_str(),
            self.third_key.as_str(),
            self.fourth_key.as_str(),
        ] {
            if !t.is_empty()
                && t != "key.keyboard.unknown"
                && Self::valid_token(t)
                && !toks[..count].contains(&t)
            {
                toks[count] = t;
                count += 1;
            }
        }
        if count == 0 {
            return std::borrow::Cow::Borrowed("Button");
        }
        if count == 1 {
            return match friendly_token_name_cow(toks[0]) {
                std::borrow::Cow::Borrowed(s) => std::borrow::Cow::Borrowed(s),
                std::borrow::Cow::Owned(s) => std::borrow::Cow::Owned(s),
            };
        }
        toks[..count].sort_by_key(|t| Self::token_dispatch_priority(t));
        let mut out = String::new();
        for (i, tok) in toks[..count].iter().enumerate() {
            if i > 0 {
                out.push('+');
            }
            out.push_str(&friendly_token_name_cow(tok));
        }
        std::borrow::Cow::Owned(out)
    }
    pub fn label(&self) -> String {
        self.label_cow().into_owned()
    }
}

pub fn friendly_token_name_cow(token: &str) -> std::borrow::Cow<'static, str> {
    use std::borrow::Cow;
    match token {
        "" | "key.keyboard.unknown" => Cow::Borrowed("Unassigned"),
        "key.mouse.left" => Cow::Borrowed("LMB (Attack)"),
        "key.mouse.right" => Cow::Borrowed("RMB (Use)"),
        "key.mouse.middle" => Cow::Borrowed("MMB (Pick)"),
        "key.mouse.4" => Cow::Borrowed("Mouse 4"),
        "key.mouse.5" => Cow::Borrowed("Mouse 5"),
        "mouse.scroll.up" => Cow::Borrowed("Wheel Up"),
        "mouse.scroll.down" => Cow::Borrowed("Wheel Down"),
        "mouse.virtual.toggle" => Cow::Borrowed("Virtual Mouse"),
        "mouse.look" => Cow::Borrowed("Mouse Look"),
        _ => {
            if let Some(name) = token.strip_prefix("action:") {
                let tr = crate::text::Text::translate(name, &[]).plain();
                if tr == name || tr.starts_with("key.") {
                    match name {
                        "key.attack" => Cow::Borrowed("Attack / Mine"),
                        "key.use" => Cow::Borrowed("Use / Place"),
                        "key.forward" => Cow::Borrowed("Walk Forward"),
                        "key.left" => Cow::Borrowed("Strafe Left"),
                        "key.back" => Cow::Borrowed("Walk Back"),
                        "key.right" => Cow::Borrowed("Strafe Right"),
                        "key.jump" => Cow::Borrowed("Jump"),
                        "key.sneak" => Cow::Borrowed("Sneak"),
                        "key.sprint" => Cow::Borrowed("Sprint"),
                        "key.drop" => Cow::Borrowed("Drop Item"),
                        "key.inventory" => Cow::Borrowed("Inventory"),
                        "key.chat" => Cow::Borrowed("Open Chat"),
                        "key.playerlist" => Cow::Borrowed("Player List"),
                        "key.pickItem" => Cow::Borrowed("Pick Block"),
                        "key.command" => Cow::Borrowed("Command /"),
                        "key.toggleGui" => Cow::Borrowed("Hide HUD (F1)"),
                        "key.screenshot" => Cow::Borrowed("Screenshot (F2)"),
                        "key.togglePerspective" => Cow::Borrowed("Perspective (F5)"),
                        "key.swapOffhand" => Cow::Borrowed("Swap Hands (F)"),
                        "key.advancements" => Cow::Borrowed("Advancements (L)"),
                        "key.debug.overlay" => Cow::Borrowed("Debug Info (F3)"),
                        "pojav.keyboard" => Cow::Borrowed("Keyboard"),
                        "pojav.toggle_controls" => Cow::Borrowed("Toggle Controls"),
                        "pojav.app_menu" => Cow::Borrowed("App Menu"),
                        other => Cow::Owned(other.trim_start_matches("key.").to_owned()),
                    }
                } else {
                    Cow::Owned(tr)
                }
            } else {
                let d = crate::keybinds::display_name(token).plain();
                if d.starts_with("key.keyboard.") {
                    Cow::Owned(token.trim_start_matches("key.keyboard.").to_uppercase())
                } else {
                    Cow::Owned(d)
                }
            }
        }
    }
}

pub fn friendly_token_name(token: &str) -> String {
    friendly_token_name_cow(token).into_owned()
}

pub fn choices(raw_keys: bool) -> Vec<(String, String)> {
    if raw_keys {
        crate::keybinds::available_keys()
            .iter()
            .map(|(name, _)| ((*name).into(), friendly_token_name(name)))
            .collect()
    } else {
        crate::keybinds::MAPPINGS
            .iter()
            .filter(|m| m.1 != "key.keyboard.unknown")
            .map(|(name, _, _)| {
                let tok = format!("action:{name}");
                let lbl = friendly_token_name(&tok);
                (tok, lbl)
            })
            .chain(
                [POJAV_KEYBOARD_TOKEN, POJAV_TOGGLE_CONTROLS_TOKEN, POJAV_APP_MENU_TOKEN]
                    .into_iter()
                    .map(|tok| (tok.to_owned(), friendly_token_name(tok))),
            )
            .collect()
    }
}
impl TouchControls {
    pub(super) fn inventory_token(control: Control) -> Option<&'static str> {
        match control {
            Control::Sneak => Some("key.keyboard.left.shift"),
            Control::Attack => Some("action:key.attack"),
            Control::Use => Some("action:key.use"),
            _ => None,
        }
    }
    pub fn inventory_update(
        &mut self,
        id: u64,
        point: [f32; 2],
        started: bool,
        ended: bool,
    ) -> bool {
        if self.pojav_joystick_update(id, point, started, ended) {
            return true;
        }
        let has_swipeable = !started
            && !ended
            && self
                .custom_at(point)
                .is_some_and(|i| self.custom_placement(i).swipeable);
        if self.custom_fingers.contains_key(&id)
            || self.custom_swipe_btn.contains_key(&id)
            || (started && self.custom_at(point).is_some())
            || has_swipeable
        {
            return self.custom_update(id, point, started, ended);
        }
        if ended {
            self.custom_last_pos.remove(&id);
        }
        if started
            && self.custom_at(point).is_none()
            && let Some(token) = self.control_at(point).and_then(Self::inventory_token)
        {
            let pressed = !self.is_token_held_anywhere(token);
            self.custom_fingers.insert(id, vec![token.into()]);
            self.fingers.insert(id, (Role::Ignore, point));
            if pressed {
                self.custom_events.push((token.into(), true));
            }
            return true;
        }
        false
    }
    /// Handles touch input for `visible_in_menu` GoyControl buttons & auxiliary controls while any
    /// menu (Main Title Menu, Inventory, Container, Pause, Options) is open.
    pub fn menu_update(&mut self, id: u64, point: [f32; 2], started: bool, ended: bool) -> bool {
        if self.pojav_joystick_update(id, point, started, ended) {
            return true;
        }
        let has_swipeable = !started
            && !ended
            && self
                .custom_at(point)
                .is_some_and(|i| self.custom_placement(i).swipeable);
        let handled = if self.custom_fingers.contains_key(&id)
            || self.custom_swipe_btn.contains_key(&id)
            || (started && self.custom_at(point).is_some())
            || has_swipeable
        {
            self.custom_update(id, point, started, ended)
        } else {
            self.inventory_update(id, point, started, ended)
        };
        handled
    }
    pub fn fit_placement(&self, mut p: Placement) -> Placement {
        if p.pojav.enabled {
            // Pojav matches its saved geometry verbatim (no edge clamping or button scaling).
            return p;
        }
        let aspect = self.aspect().max(0.1);
        let wr = if p.width_ratio.is_finite() && p.width_ratio > 0.05 {
            p.width_ratio
        } else {
            1.0
        };
        let hr = if p.height_ratio.is_finite() && p.height_ratio > 0.05 {
            p.height_ratio
        } else {
            1.0
        };
        p.size = (p.size * self.settings.button_scale)
            .min(aspect / wr)
            .min(1.0 / hr)
            .min(aspect)
            .min(1.0);
        let half = [
            ((p.size * wr) / aspect / 2.0).min(0.5),
            ((p.size * hr) / 2.0).min(0.5),
        ];
        for (i, half) in half.into_iter().enumerate() {
            p.center[i] = p.center[i].clamp(half, 1.0 - half);
        }
        p
    }
    pub fn custom_placement(&self, index: usize) -> Placement {
        let Some(btn) = self.settings.custom_buttons.get(index) else {
            return Placement::new(0.5, 0.5, 0.105);
        };
        let mode_idx = self.settings.mode.index();
        let mut p = btn.layouts[mode_idx];
        if let Some(link) = &btn.drawer
            && link.role == layout::DrawerRole::Child
            && link.orientation != layout::DrawerOrientation::Free
            && let Some(parent) = self.settings.custom_buttons.iter().find_map(|b| {
                (b.is_drawer_main()
                    && b.drawer
                        .as_ref()
                        .is_some_and(|main| main.group == link.group))
                .then(|| b.layouts[mode_idx])
            })
        {
            p.center = [
                parent.center[0] + link.offset[0],
                parent.center[1] + link.offset[1],
            ];
            p.size = parent.size;
            p.width_ratio = parent.width_ratio;
            p.height_ratio = parent.height_ratio;
        }
        if self.settings.left_handed {
            p.center[0] = 1.0 - p.center[0];
        }
        self.fit_placement(p)
    }
    /// True when `index` is a drawer child whose parent drawer is currently closed.
    fn drawer_child_closed(&self, index: usize) -> bool {
        self.settings.custom_buttons.get(index).is_some_and(|b| {
            b.drawer.as_ref().is_some_and(|link| {
                link.role == layout::DrawerRole::Child
                    && !self.open_drawers.contains(&link.group)
            })
        })
    }
    pub fn drawer_is_open(&self, group: &str) -> bool {
        self.open_drawers.contains(group)
    }
    pub fn drawer_open_for_button(&self, index: usize) -> bool {
        self.settings.custom_buttons.get(index).is_some_and(|b| {
            b.drawer.as_ref().is_some_and(|link| {
                link.role == layout::DrawerRole::Main
                    && self.open_drawers.contains(&link.group)
            })
        })
    }
    pub fn close_drawers(&mut self) {
        self.open_drawers.clear();
    }
    /// Removes a custom button and detaches any drawer children orphaned by deleting its main button.
    pub fn remove_custom_button(&mut self, index: usize) {
        if index >= self.settings.custom_buttons.len() {
            return;
        }
        let removed = self.settings.custom_buttons.remove(index);
        if let Some(group) = removed
            .drawer
            .as_ref()
            .filter(|link| link.role == layout::DrawerRole::Main)
            .map(|link| link.group.clone())
        {
            for b in &mut self.settings.custom_buttons {
                if b.drawer.as_ref().is_some_and(|link| {
                    link.role == layout::DrawerRole::Child && link.group == group
                }) {
                    b.drawer = None;
                }
            }
            self.open_drawers.remove(&group);
        }
    }
    /// Pojav keeps the toggle-controls and virtual-mouse buttons reachable while controls are hidden.
    pub(super) fn custom_survives_hidden_controls(&self, index: usize) -> bool {
        self.settings.custom_buttons.get(index).is_some_and(|b| {
            b.active_token_slices()
                .any(|t| t == POJAV_TOGGLE_CONTROLS_TOKEN || t == "mouse.virtual.toggle")
        })
    }
    pub fn custom_visible_for_state(&self, index: usize, in_menu: bool) -> bool {
        if index >= self.settings.custom_buttons.len() {
            return false;
        }
        let p = self.custom_placement(index);
        let is_goy =
            self.settings.control_style == layout::ControlStyle::GoyControl || p.use_goy_style;
        // In GoyControl, 0% opacity buttons are invisible active hitboxes (supported 0-100%).
        if p.opacity <= 0.0 && !is_goy {
            return false;
        }
        if self.editor.is_some() {
            return true;
        }
        if self.controls_hidden && !self.custom_survives_hidden_controls(index) {
            return false;
        }
        if in_menu {
            if !p.visible_in_menu {
                return false;
            }
        } else if !p.visible_in_game {
            return false;
        }
        !self.drawer_child_closed(index)
    }
    pub fn custom_at(&self, point: [f32; 2]) -> Option<usize> {
        let aspect = self.aspect();
        let in_editor = self.editor.is_some();
        let is_goy_global = self.settings.control_style == layout::ControlStyle::GoyControl;
        (0..self.settings.custom_buttons.len()).rev().find(|&i| {
            let p = self.custom_placement(i);
            let is_goy = is_goy_global || p.use_goy_style;
            if p.opacity <= 0.0 && !is_goy {
                return false;
            }
            if !in_editor {
                if self.controls_hidden && !self.custom_survives_hidden_controls(i) {
                    return false;
                }
                let vis = if self.in_menu {
                    p.visible_in_menu
                } else {
                    p.visible_in_game
                };
                if !vis {
                    return false;
                }
                if self.drawer_child_closed(i) {
                    return false;
                }
            }
            layout::contains(p.rect(aspect), point)
        })
    }
    fn is_token_held_anywhere(&self, tok: &str) -> bool {
        self.custom_fingers
            .values()
            .any(|other| other.iter().any(|t| t == tok))
            || self.latched_custom_buttons.iter().any(|&idx| {
                self.settings
                    .custom_buttons
                    .get(idx)
                    .is_some_and(|b| b.active_token_slices().any(|t| t == tok))
            })
    }
    fn release_custom_finger_key(&mut self, id: u64) {
        self.passthrough_fingers.remove(&id);
        self.custom_swipe_btn.remove(&id);
        let Some(tokens) = self.custom_fingers.remove(&id) else {
            return;
        };
        for tok in tokens.into_iter().rev() {
            if !self.is_token_held_anywhere(&tok) {
                self.custom_events.push((tok, false));
            }
        }
    }
    fn activate_custom_button_at(
        &mut self,
        id: u64,
        index: usize,
        point: [f32; 2],
        is_swipe: bool,
    ) -> bool {
        let Some(btn) = self.settings.custom_buttons.get(index) else {
            return false;
        };
        if let Some(group) = btn
            .drawer
            .as_ref()
            .filter(|link| link.role == layout::DrawerRole::Main)
            .map(|link| link.group.clone())
        {
            // Drawer main buttons only toggle their children; they emit no key events.
            if !self.open_drawers.remove(&group) {
                self.open_drawers.insert(group);
            }
            self.clicked = true;
            self.custom_swipe_btn.insert(id, index);
            self.custom_fingers.insert(id, Vec::new());
            self.fingers.insert(id, (Role::Ignore, point));
            return true;
        }
        let active = btn.active_tokens();
        if active.is_empty() {
            return false;
        }
        let mut emitted: Vec<String> = Vec::with_capacity(active.len());
        let mut pojav_keyboard = false;
        let mut pojav_toggle_controls = false;
        for tok in active {
            if tok == POJAV_TOGGLE_CONTROLS_TOKEN {
                pojav_toggle_controls = true;
            } else if tok == POJAV_KEYBOARD_TOKEN {
                pojav_keyboard = true;
            } else {
                emitted.push(tok);
            }
        }
        if pojav_toggle_controls {
            self.controls_hidden = !self.controls_hidden;
        }
        if pojav_keyboard {
            self.keyboard_requested = true;
        }
        let placement = self.custom_placement(index);
        self.clicked = true;
        self.custom_swipe_btn.insert(id, index);

        let first_emitted = emitted.first().cloned();
        if let Some(key) = &first_emitted
            && placement.toggleable
            && key.as_str() != "mouse.virtual.toggle"
        {
            // Track toggle latch strictly by button index so toggling Button A never
            // toggles or lights up Button B even if both bind the same key/action.
            let was_latched = self.latched_custom_buttons.contains(&index);
            if !was_latched {
                for tok in &emitted {
                    if !self.is_token_held_anywhere(tok) {
                        self.custom_events.push((tok.clone(), true));
                    }
                }
                self.latched_custom_buttons.insert(index);
            } else {
                self.latched_custom_buttons.remove(&index);
                for tok in emitted.into_iter().rev() {
                    if !self.is_token_held_anywhere(&tok) {
                        self.custom_events.push((tok, false));
                    }
                }
            }
            if !placement.passthrough || self.in_menu {
                if !is_swipe || !self.fingers.contains_key(&id) {
                    self.fingers.insert(id, (Role::Ignore, point));
                }
                return true;
            }
            self.passthrough_fingers.insert(id);
            if !self
                .fingers
                .get(&id)
                .is_some_and(|(r, _)| matches!(r, Role::Look { .. }))
            {
                self.fingers.insert(
                    id,
                    (
                        Role::Look {
                            start: point,
                            since: Instant::now(),
                            dragged: false,
                            held_use: false,
                            committed: false,
                        },
                        point,
                    ),
                );
            }
            return true;
        }

        // Ref-counted hold activation: emit press only when a token transitions 0 -> 1
        // so pressing Button B while Button A already holds the same key never fires a
        // duplicate press event or breaks Button A's ownership.
        for tok in &emitted {
            if !self.is_token_held_anywhere(tok) {
                self.custom_events.push((tok.clone(), true));
            }
        }
        if !emitted.is_empty() {
            self.custom_fingers.insert(id, emitted);
        }

        if placement.passthrough && !self.in_menu {
            self.passthrough_fingers.insert(id);
            if !self
                .fingers
                .get(&id)
                .is_some_and(|(r, _)| matches!(r, Role::Look { .. }))
            {
                self.fingers.insert(
                    id,
                    (
                        Role::Look {
                            start: point,
                            since: Instant::now(),
                            dragged: false,
                            held_use: false,
                            committed: false,
                        },
                        point,
                    ),
                );
            }
        } else if !self.fingers.contains_key(&id)
            || !self
                .fingers
                .get(&id)
                .is_some_and(|(r, _)| matches!(r, Role::Look { .. }))
        {
            self.fingers.insert(id, (Role::Ignore, point));
        }
        true
    }
    pub fn pojav_button_pressed(&self, index: usize) -> bool {
        self.pojav_fingers.values().any(|f| {
            (f.index == index && f.pressed) || f.slide_target == Some(index)
        })
    }

    fn pojav_send_presses(&mut self, id: Option<u64>, index: usize, is_down: bool) {
        let Some(btn) = self.settings.custom_buttons.get(index) else {
            return;
        };
        let tokens = btn.active_tokens();
        if is_down {
            self.clicked = true;
            let mut held = Vec::new();
            for tok in &tokens {
                match tok.as_str() {
                    "mouse.scroll.up" | "mouse.scroll.down" => {}
                    POJAV_KEYBOARD_TOKEN => self.keyboard_requested = true,
                    POJAV_TOGGLE_CONTROLS_TOKEN => {
                        self.controls_hidden = !self.controls_hidden;
                    }
                    POJAV_APP_MENU_TOKEN | "mouse.virtual.toggle" => {
                        self.custom_events.push((tok.clone(), true));
                    }
                    _ => {
                        if !self.is_token_held_anywhere(tok) {
                            self.custom_events.push((tok.clone(), true));
                        }
                        held.push(tok.clone());
                    }
                }
            }
            if let Some(id) = id {
                self.custom_fingers.insert(id, held);
            }
        } else {
            if let Some(id) = id {
                let stored = self.custom_fingers.remove(&id).unwrap_or_default();
                for tok in stored.iter().rev() {
                    if !self.is_token_held_anywhere(tok) {
                        self.custom_events.push((tok.clone(), false));
                    }
                }
            } else {
                for tok in tokens.iter().rev() {
                    let special = matches!(
                        tok.as_str(),
                        POJAV_KEYBOARD_TOKEN
                            | POJAV_TOGGLE_CONTROLS_TOKEN
                            | POJAV_APP_MENU_TOKEN
                            | "mouse.scroll.up"
                            | "mouse.scroll.down"
                            | "mouse.virtual.toggle"
                    );
                    if !special && !self.is_token_held_anywhere(tok) {
                        self.custom_events.push((tok.clone(), false));
                    }
                }
            }
            // Pojav sends scroll wheel events from sendKeyPresses(false).
            for tok in &tokens {
                if tok == "mouse.scroll.up" || tok == "mouse.scroll.down" {
                    self.custom_events.push((tok.clone(), true));
                }
            }
        }
    }

    fn pojav_toggle_button(&mut self, index: usize) {
        let turning_on = !self.latched_custom_buttons.contains(&index);
        if turning_on {
            self.pojav_send_presses(None, index, true);
            self.latched_custom_buttons.insert(index);
        } else {
            self.latched_custom_buttons.remove(&index);
            self.pojav_send_presses(None, index, false);
        }
        self.clicked = true;
    }

    fn pojav_start_button(&mut self, id: u64, index: usize, point: [f32; 2]) -> bool {
        let Some(btn) = self.settings.custom_buttons.get(index) else {
            return false;
        };
        let placement = self.custom_placement(index);
        let is_drawer_main = btn.is_drawer_main();
        let toggleable = placement.toggleable;
        self.custom_fingers.entry(id).or_default();
        self.custom_last_pos.insert(id, point);
        self.pojav_fingers.insert(
            id,
            PojavFinger {
                index,
                out_of_bounds: false,
                pressed: false,
                slide_target: None,
                slide_key: None,
            },
        );
        if is_drawer_main {
            self.fingers.insert(id, (Role::Ignore, point));
            return true;
        }
        if placement.passthrough && !self.in_menu {
            self.passthrough_fingers.insert(id);
            self.fingers.insert(
                id,
                (
                    Role::Look {
                        start: point,
                        since: Instant::now(),
                        dragged: false,
                        held_use: false,
                        committed: false,
                    },
                    point,
                ),
            );
        } else {
            self.fingers.insert(id, (Role::Ignore, point));
        }
        if !toggleable {
            self.pojav_send_presses(Some(id), index, true);
            if let Some(f) = self.pojav_fingers.get_mut(&id) {
                f.pressed = true;
            }
        }
        true
    }

    fn pojav_slide_key(id: u64) -> u64 {
        id ^ (1u64 << 63)
    }

    fn pojav_release_slide(&mut self, id: u64) {
        let Some(finger) = self.pojav_fingers.get(&id).copied() else {
            return;
        };
        let Some(target) = finger.slide_target else {
            return;
        };
        let key = finger.slide_key.unwrap_or_else(|| Self::pojav_slide_key(id));
        self.pojav_send_presses(Some(key), target, false);
        if let Some(pf) = self.pojav_fingers.get_mut(&id) {
            pf.slide_target = None;
            pf.slide_key = None;
        }
    }

    /// Pojav `ControlLayout.onTouch` slide-through: find the first swipeable Pojav
    /// button under the finger (in add order, like `getButtonChildren()`).
    fn pojav_swipe_target_at(&self, point: [f32; 2], own: usize) -> Option<usize> {
        let aspect = self.aspect();
        for i in 0..self.settings.custom_buttons.len() {
            if i == own {
                continue;
            }
            let Some(btn) = self.settings.custom_buttons.get(i) else {
                continue;
            };
            if btn.is_drawer_main() {
                continue;
            }
            let p = self.custom_placement(i);
            if !p.pojav.enabled || !p.swipeable {
                continue;
            }
            if !self.custom_visible_for_state(i, self.in_menu) {
                continue;
            }
            if layout::contains(p.rect(aspect), point) {
                return Some(i);
            }
        }
        None
    }

    fn pojav_end_finger(&mut self, id: u64) -> bool {
        let Some(f) = self.pojav_fingers.remove(&id) else {
            return false;
        };
        let index = f.index;
        let placement = self.custom_placement(index);
        let is_drawer_main = self
            .settings
            .custom_buttons
            .get(index)
            .is_some_and(|b| b.is_drawer_main());
        self.custom_last_pos.remove(&id);
        self.passthrough_fingers.remove(&id);
        self.fingers.remove(&id);
        if is_drawer_main {
            if let Some(group) = self
                .settings
                .custom_buttons
                .get(index)
                .and_then(|b| b.drawer.as_ref())
                .filter(|link| link.role == layout::DrawerRole::Main)
                .map(|link| link.group.clone())
            {
                if !self.open_drawers.remove(&group) {
                    self.open_drawers.insert(group);
                }
            }
            self.clicked = true;
            self.custom_fingers.remove(&id);
            return true;
        }
        // Pojav ControlLayout.onTouch releases the slided-to button on ACTION_UP.
        if let Some(target) = f.slide_target {
            let key = f.slide_key.unwrap_or_else(|| Self::pojav_slide_key(id));
            self.pojav_send_presses(Some(key), target, false);
        }
        if placement.toggleable {
            self.pojav_toggle_button(index);
        } else {
            self.pojav_send_presses(Some(id), index, false);
        }
        self.custom_fingers.remove(&id);
        true
    }

    fn pojav_move_finger(&mut self, id: u64, point: [f32; 2]) -> bool {
        let Some(f) = self.pojav_fingers.get(&id).copied() else {
            return false;
        };
        let index = f.index;
        let is_drawer_main = self
            .settings
            .custom_buttons
            .get(index)
            .is_some_and(|b| b.is_drawer_main());
        if !is_drawer_main {
            let placement = self.custom_placement(index);
            let aspect = self.aspect();
            let inside = layout::contains(placement.rect(aspect), point);
            if !inside {
                if placement.swipeable && !f.out_of_bounds {
                    if placement.toggleable {
                        self.pojav_toggle_button(index);
                    } else {
                        self.pojav_send_presses(Some(id), index, false);
                        if let Some(pf) = self.pojav_fingers.get_mut(&id) {
                            pf.pressed = false;
                        }
                    }
                }
                if let Some(pf) = self.pojav_fingers.get_mut(&id) {
                    pf.out_of_bounds = true;
                }
                // Pojav forwards out-of-bounds moves to ControlLayout.onTouch,
                // which holds the last hit swipeable button until the finger leaves it.
                if f.slide_target.is_some() {
                    let still_inside = f.slide_target.is_some_and(|target| {
                        self.settings.custom_buttons.get(target).is_some_and(|b| {
                            let tp = self.custom_placement(target);
                            tp.pojav.enabled
                                && b.layouts[self.settings.mode.index()].swipeable
                                && !b.is_drawer_main()
                                && self.custom_visible_for_state(target, self.in_menu)
                                && layout::contains(tp.rect(aspect), point)
                        })
                    });
                    if !still_inside {
                        self.pojav_release_slide(id);
                    }
                }
                let has_slide = self
                    .pojav_fingers
                    .get(&id)
                    .is_some_and(|pf| pf.slide_target.is_some());
                if !has_slide
                    && let Some(target) = self.pojav_swipe_target_at(point, index)
                {
                    let key = Self::pojav_slide_key(id);
                    self.pojav_send_presses(Some(key), target, true);
                    if let Some(pf) = self.pojav_fingers.get_mut(&id) {
                        pf.slide_target = Some(target);
                        pf.slide_key = Some(key);
                    }
                }
            } else if f.out_of_bounds {
                self.pojav_release_slide(id);
                if placement.swipeable && !placement.toggleable {
                    self.pojav_send_presses(Some(id), index, true);
                    if let Some(pf) = self.pojav_fingers.get_mut(&id) {
                        pf.pressed = true;
                    }
                }
                if let Some(pf) = self.pojav_fingers.get_mut(&id) {
                    pf.out_of_bounds = false;
                }
            }
        }
        self.custom_last_pos.insert(id, point);
        let passthrough_look = !self.in_menu
            && self
                .fingers
                .get(&id)
                .is_some_and(|(r, _)| matches!(r, Role::Look { .. }));
        !passthrough_look
    }

    pub fn pojav_joystick_placement(&self, index: usize) -> Option<Placement> {
        let mut p = self.settings.pojav_joysticks.get(index)?.placement;
        if self.settings.left_handed {
            p.center[0] = 1.0 - p.center[0];
        }
        Some(p)
    }

    fn pojav_joystick_geometry(&self, p: &Placement, aspect: f32) -> ([f32; 4], [f32; 2], f32) {
        let [nx, ny, nw, nh] = p.rect(aspect);
        let left = nx * aspect;
        let top = ny;
        let width_u = nw * aspect;
        let side = width_u.min(nh);
        let center = [left + side * 0.5, top + side * 0.5];
        ([left, top, width_u, nh], center, side)
    }

    pub fn pojav_joystick_screen_h(&self, index: usize) -> f32 {
        let Some(js) = self.settings.pojav_joysticks.get(index) else {
            return 360.0;
        };
        if js.screen_height_dp.is_finite() && js.screen_height_dp > 0.0 {
            js.screen_height_dp
        } else if let Some(meta) = &self.settings.pojav_layout
            && meta.screen_height_dp.is_finite()
            && meta.screen_height_dp > 0.0
        {
            meta.screen_height_dp
        } else {
            360.0
        }
    }

    pub fn pojav_joystick_at(&self, point: [f32; 2]) -> Option<usize> {
        if self.editor.is_some() || self.controls_hidden {
            return None;
        }
        let aspect = self.aspect();
        for i in (0..self.settings.pojav_joysticks.len()).rev() {
            let Some(p) = self.pojav_joystick_placement(i) else {
                continue;
            };
            let visible = if self.in_menu {
                p.visible_in_menu
            } else {
                p.visible_in_game
            };
            if !visible {
                continue;
            }
            let (_, center, side) = self.pojav_joystick_geometry(&p, aspect);
            let stroke_u = p.stroke_size / self.pojav_joystick_screen_h(i);
            let hit_radius = side * 0.5 * 0.75 + stroke_u * 0.5;
            let px = point[0] * aspect;
            if (px - center[0]).hypot(point[1] - center[1]) <= hit_radius.max(1e-5) {
                return Some(i);
            }
        }
        None
    }

    fn pojav_direction_keys(dir: i8) -> &'static [&'static str] {
        match dir {
            0 => &["key.keyboard.d"],
            1 => &["key.keyboard.w", "key.keyboard.d"],
            2 => &["key.keyboard.w"],
            3 => &["key.keyboard.w", "key.keyboard.a"],
            4 => &["key.keyboard.a"],
            5 => &["key.keyboard.s", "key.keyboard.a"],
            6 => &["key.keyboard.s"],
            7 => &["key.keyboard.s", "key.keyboard.d"],
            _ => &[],
        }
    }

    fn pojav_joystick_emit_direction(&mut self, old: i8, new: i8) {
        if old == new {
            return;
        }
        for tok in Self::pojav_direction_keys(old) {
            self.custom_events.push(((*tok).to_string(), false));
        }
        for tok in Self::pojav_direction_keys(new) {
            self.custom_events.push(((*tok).to_string(), true));
        }
    }

    fn pojav_joystick_set_forward_lock(&mut self, locked: bool) {
        self.custom_events
            .push(("key.keyboard.left.control".to_string(), locked));
    }

    fn pojav_joystick_update_finger(&mut self, id: u64, point: [f32; 2]) {
        let Some(finger) = self.pojav_joystick_fingers.get(&id).copied() else {
            return;
        };
        let index = finger.joystick;
        let Some(js) = self.settings.pojav_joysticks.get(index) else {
            return;
        };
        let Some(p) = self.pojav_joystick_placement(index) else {
            return;
        };
        let aspect = self.aspect();
        let (view_rect, view_center, side) = self.pojav_joystick_geometry(&p, aspect);
        let screen_h = self.pojav_joystick_screen_h(index);
        let stroke_u = p.stroke_size / screen_h;
        let ps = [point[0] * aspect, point[1]];
        let dx = ps[0] - finger.anchor[0];
        let dy = ps[1] - finger.anchor[1];
        let border_radius = side * 0.5 * 0.75;
        let mut new_lock = finger.forward_lock;
        if js.forward_lock {
            // Mathias-Boulay virtual-joystick-android 1.14 places the lock target
            // `min(60dp, side/2 - stroke/2)` above the square view's top edge.
            let lock_distance = js
                .forward_lock_norm
                .max(0.0)
                .min((side * 0.5 - stroke_u * 0.5).max(0.0));
            let lock_center = [view_center[0], view_rect[1] - lock_distance];
            let button_radius = side * 0.5 * 0.25;
            new_lock = if lock_center[1] - ps[1] > 0.0 {
                true
            } else {
                (ps[0] - lock_center[0]).hypot(ps[1] - lock_center[1])
                    < button_radius + stroke_u
            };
        }
        if new_lock != finger.forward_lock {
            self.pojav_joystick_set_forward_lock(new_lock);
        }
        let direction = if new_lock {
            2
        } else if border_radius <= 0.0 {
            -1
        } else {
            let dist = dx.hypot(dy);
            let clamped = dist.min(border_radius);
            let strength = (100.0 * clamped / border_radius) as i32;
            if strength < 35 {
                -1
            } else {
                let mut angle = (-dy).atan2(dx).to_degrees() as i32;
                if angle < 0 {
                    angle += 360;
                }
                ((((angle as f64 + 22.5) / 45.0) as i64).rem_euclid(8)) as i8
            }
        };
        self.pojav_joystick_emit_direction(finger.direction, direction);
        if let Some(f) = self.pojav_joystick_fingers.get_mut(&id) {
            f.direction = direction;
            f.forward_lock = new_lock;
            f.pos = ps;
        }
    }

    /// Knob offset (fraction of the joystick view side) and forward-lock flag for rendering.
    pub fn pojav_joystick_knob(&self, index: usize) -> (f32, f32, bool) {
        let Some(finger) = self
            .pojav_joystick_fingers
            .values()
            .find(|f| f.joystick == index)
        else {
            return (0.0, 0.0, false);
        };
        let Some(p) = self.pojav_joystick_placement(index) else {
            return (0.0, 0.0, false);
        };
        let aspect = self.aspect();
        let (_, _, side) = self.pojav_joystick_geometry(&p, aspect);
        if finger.forward_lock {
            let screen_h = self.pojav_joystick_screen_h(index);
            let stroke_u = p.stroke_size / screen_h;
            let bg_r = (side * 0.5 * 0.75 - stroke_u * 0.5).max(0.0);
            let frac = if side > 0.0 { -bg_r / side } else { 0.0 };
            return (0.0, frac, true);
        }
        let mut dx = finger.pos[0] - finger.anchor[0];
        let mut dy = finger.pos[1] - finger.anchor[1];
        let border = side * 0.375;
        let d = dx.hypot(dy);
        if d > border && d > 0.0 {
            dx *= border / d;
            dy *= border / d;
        }
        if side > 0.0 {
            (dx / side, dy / side, false)
        } else {
            (0.0, 0.0, false)
        }
    }

    fn pojav_joystick_update(
        &mut self,
        id: u64,
        point: [f32; 2],
        started: bool,
        ended: bool,
    ) -> bool {
        if ended {
            if let Some(f) = self.pojav_joystick_fingers.remove(&id) {
                self.pojav_joystick_emit_direction(f.direction, -1);
                if f.forward_lock {
                    self.pojav_joystick_set_forward_lock(false);
                }
                self.fingers.remove(&id);
                return true;
            }
            return false;
        }
        if started {
            if self.pojav_joystick_fingers.contains_key(&id) {
                return true;
            }
            // Android dispatches touches to the topmost view: buttons and drawers are
            // added after joysticks in Pojav, so a button over a joystick wins.
            if self.custom_at(point).is_some() {
                return false;
            }
            let Some(index) = self.pojav_joystick_at(point) else {
                return false;
            };
            // A JoystickView tracks one pointer id at a time; additional fingers on
            // the same joystick are consumed but do not steer it.
            if self
                .pojav_joystick_fingers
                .values()
                .any(|f| f.joystick == index)
            {
                self.fingers.insert(id, (Role::Ignore, point));
                return true;
            }
            let Some(p) = self.pojav_joystick_placement(index) else {
                return false;
            };
            let Some(js) = self.settings.pojav_joysticks.get(index) else {
                return false;
            };
            let aspect = self.aspect();
            let (_, view_center, _) = self.pojav_joystick_geometry(&p, aspect);
            let anchor = if js.absolute {
                view_center
            } else {
                [point[0] * aspect, point[1]]
            };
            self.pojav_joystick_fingers.insert(
                id,
                PojavJoystickFinger {
                    joystick: index,
                    anchor,
                    pos: [point[0] * aspect, point[1]],
                    direction: -1,
                    forward_lock: false,
                },
            );
            self.fingers.insert(id, (Role::Ignore, point));
            self.pojav_joystick_update_finger(id, point);
            return true;
        }
        if self.pojav_joystick_fingers.contains_key(&id) {
            self.pojav_joystick_update_finger(id, point);
            return true;
        }
        false
    }

    fn clear_pojav_joystick_fingers(&mut self) {
        let fingers = std::mem::take(&mut self.pojav_joystick_fingers);
        for (_, f) in fingers {
            for tok in Self::pojav_direction_keys(f.direction) {
                self.custom_events.push(((*tok).to_string(), false));
            }
            if f.forward_lock {
                self.pojav_joystick_set_forward_lock(false);
            }
        }
    }

    pub(super) fn custom_update(
        &mut self,
        id: u64,
        point: [f32; 2],
        started: bool,
        ended: bool,
    ) -> bool {
        if self.pojav_joystick_update(id, point, started, ended) {
            return true;
        }
        if ended {
            if self.pojav_fingers.contains_key(&id) {
                return self.pojav_end_finger(id);
            }
            self.custom_last_pos.remove(&id);
            let had_swipe = self.custom_swipe_btn.remove(&id).is_some();
            if self.custom_fingers.contains_key(&id) {
                self.release_custom_finger_key(id);
                let _ = self.fingers.remove(&id);
                return true;
            }
            if had_swipe {
                self.passthrough_fingers.remove(&id);
                let _ = self.fingers.remove(&id);
                return true;
            }
            return false;
        }

        if started {
            self.custom_last_pos.insert(id, point);
            if let Some(index) = self.custom_at(point) {
                let is_pojav = self
                    .settings
                    .custom_buttons
                    .get(index)
                    .is_some_and(|b| b.layouts[self.settings.mode.index()].pojav.enabled)
                    || self.custom_placement(index).pojav.enabled;
                if is_pojav {
                    return self.pojav_start_button(id, index, point);
                }
                return self.activate_custom_button_at(id, index, point, false);
            }
            return false;
        }
        if self.pojav_fingers.contains_key(&id) {
            return self.pojav_move_finger(id, point);
        }

        // Strict pointer ownership: never steal a finger owned by movement, built-in buttons,
        // shield, or an ignored UI/menu touch.
        let owned_by_custom =
            self.custom_fingers.contains_key(&id) || self.custom_swipe_btn.contains_key(&id);
        if !owned_by_custom
            && self
                .fingers
                .get(&id)
                .is_some_and(|(r, _)| !matches!(r, Role::Look { .. }))
        {
            return false;
        }

        let mode_idx = self.settings.mode.index();
        if !owned_by_custom {
            let any_swipeable = self
                .settings
                .custom_buttons
                .iter()
                .enumerate()
                .any(|(i, b)| {
                    b.layouts[mode_idx].swipeable
                        && !b.layouts[mode_idx].pojav.enabled
                        && (self.editor.is_some() || !self.drawer_child_closed(i))
                });
            if !any_swipeable {
                return false;
            }
        } else if let Some(old_idx) = self.custom_swipe_btn.get(&id).copied()
            && !self
                .settings
                .custom_buttons
                .get(old_idx)
                .is_some_and(|b| b.layouts[mode_idx].swipeable)
        {
            if !self.in_menu
                && self
                    .fingers
                    .get(&id)
                    .is_some_and(|(r, _)| matches!(r, Role::Look { .. }))
            {
                return false;
            }
            return true;
        }

        // Moving finger (`!started && !ended`): interpolate along `prev -> point` so even very fast
        // swipes across multiple `swipeable` ("Swipe: ON") buttons trigger each button in sequence!
        let prev = self.custom_last_pos.insert(id, point).unwrap_or(point);
        let dist = (point[0] - prev[0]).hypot(point[1] - prev[1]);
        let steps = ((dist / 0.015).ceil() as usize).clamp(1, 12);
        let mut swiped_any = false;

        for step in 1..=steps {
            let frac = step as f32 / steps as f32;
            let sample = [
                prev[0] + (point[0] - prev[0]) * frac,
                prev[1] + (point[1] - prev[1]) * frac,
            ];
            let hit = self.custom_at(sample);
            let prev_btn = self.custom_swipe_btn.get(&id).copied();

            // 1. Only release when sliding off a `swipeable` button; non-swipeable buttons
            // keep strict pointer ownership until finger release.
            if let Some(old_idx) = prev_btn
                && hit != Some(old_idx)
            {
                if self.custom_placement(old_idx).swipeable {
                    self.release_custom_finger_key(id);
                    self.custom_swipe_btn.remove(&id);
                    swiped_any = true;
                } else {
                    continue;
                }
            }

            // 2. Check if the finger slid onto a `swipeable` ("Swipe: ON") custom button
            if let Some(idx) = hit
                && self.custom_placement(idx).swipeable
                && !self.custom_placement(idx).pojav.enabled
                && self.custom_swipe_btn.get(&id) != Some(&idx)
            {
                if self.custom_fingers.contains_key(&id) {
                    self.release_custom_finger_key(id);
                }
                let _ = self.activate_custom_button_at(id, idx, sample, true);
                swiped_any = true;
            }
        }

        if self.custom_fingers.contains_key(&id)
            || self.custom_swipe_btn.contains_key(&id)
            || swiped_any
        {
            // If Pass-through is enabled in gameplay, allow TouchControls::update to also compute camera look delta!
            if !self.in_menu
                && self
                    .fingers
                    .get(&id)
                    .is_some_and(|(r, _)| matches!(r, Role::Look { .. }))
            {
                return false;
            }
            return true;
        }
        false
    }
    pub fn held_custom_tokens(&self) -> impl Iterator<Item = &str> + '_ {
        self.custom_fingers
            .values()
            .flat_map(|v| v.iter().map(String::as_str))
            .chain(self.latched_custom_buttons.iter().flat_map(|&idx| {
                self.settings
                    .custom_buttons
                    .get(idx)
                    .into_iter()
                    .flat_map(|b| b.active_token_slices())
            }))
    }
    pub fn custom_button_held(&self, index: usize) -> bool {
        self.custom_swipe_btn.values().any(|&idx| idx == index)
            || self
                .pojav_fingers
                .values()
                .any(|f| f.index == index && f.pressed)
    }
    pub fn custom_button_toggled(&self, index: usize) -> bool {
        self.latched_custom_buttons.contains(&index)
    }
    pub fn has_pending_key_events(&self) -> bool {
        !self.custom_events.is_empty()
    }
    pub fn key_events(&mut self) -> Vec<(String, bool)> {
        std::mem::take(&mut self.custom_events)
    }
    pub(super) fn clear_custom(&mut self) {
        self.pojav_fingers.clear();
        self.clear_pojav_joystick_fingers();
        self.custom_last_pos.clear();
        self.custom_swipe_btn.clear();
        let mut all_tokens: std::collections::BTreeSet<String> =
            std::mem::take(&mut self.custom_fingers)
                .into_values()
                .flatten()
                .collect();
        for idx in std::mem::take(&mut self.latched_custom_buttons) {
            if let Some(btn) = self.settings.custom_buttons.get(idx) {
                all_tokens.extend(btn.active_tokens());
            }
        }
        self.custom_events
            .extend(all_tokens.into_iter().map(|k| (k, false)));
    }
    pub(super) fn draw_custom(&self, b: &mut HudBatch, a: &HudAtlas) {
        let hud_scale = if self.editor.is_some() {
            1.0
        } else {
            self.hud_opacity_scale.clamp(0.0, 1.0)
        };
        if hud_scale <= 0.001 && self.editor.is_none() {
            return;
        }
        let in_editor = self.editor.is_some();
        let aspect = self.aspect();
        let is_goy_global = self.settings.control_style == layout::ControlStyle::GoyControl;
        for (i, button) in self.settings.custom_buttons.iter().enumerate() {
            let p = self.custom_placement(i);
            let is_goy = is_goy_global || p.use_goy_style;
            if !in_editor {
                if p.opacity <= 0.0 && !is_goy {
                    continue;
                }
                if self.controls_hidden && !self.custom_survives_hidden_controls(i) {
                    continue;
                }
                let vis = if self.in_menu {
                    p.visible_in_menu
                } else {
                    p.visible_in_game
                };
                if !vis {
                    continue;
                }
                if is_goy && self.goy_rendered_by_ui {
                    continue;
                }
                if self.drawer_child_closed(i) {
                    continue;
                }
            }
            let base_opacity = if in_editor {
                p.opacity.max(0.25)
            } else {
                p.opacity
            };
            let opacity = (base_opacity * hud_scale).clamp(0.0, 1.0);
            if opacity <= 0.001 {
                continue;
            }
            let [nx, ny, nw, nh] = p.rect(aspect);
            let rect = [nx * b.width, ny * b.height, nw * b.width, nh * b.height];
            let held = self.custom_button_held(i);
            let toggled =
                self.custom_button_toggled(i) || (self.drawer_open_for_button(i) && !held);
            let pressed = held || toggled;
            let label = button.label_cow();
            if is_goy {
                draw_goy_static_button(b, a, rect, &p, &label, held, toggled, opacity);
            } else {
                text_button(
                    b,
                    a,
                    rect,
                    &label,
                    pressed,
                    rgba(255, 255, 255, (opacity * 255.0).round() as u8),
                    true,
                );
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn inventory_modifier_and_mouse_hold_independently_and_cancel_cleanly() {
        let mut t = TouchControls::default();
        t.viewport(1920, 1080);
        t.inventory_mode = true;
        t.settings.mode = Mode::Crosshair;
        for (id, control, token) in [
            (1, Control::Sneak, "key.keyboard.left.shift"),
            (2, Control::Attack, "action:key.attack"),
            (3, Control::Use, "action:key.use"),
        ] {
            assert!(t.visible(control));
            assert!(t.inventory_update(id, t.placement(control).center, true, false));
            assert_eq!(t.key_events(), [(token.into(), true)]);
        }
        t.clear_world_gesture();
        assert_eq!(t.held_custom_tokens().count(), 3);
        assert_eq!(t.poll_state(), PadState::default());
        assert!(t.inventory_update(2, [0.0, 0.0], false, true));
        assert_eq!(t.key_events(), [("action:key.attack".into(), false)]);
        t.clear();
        let released = t.key_events();
        assert!(released.contains(&("key.keyboard.left.shift".into(), false)));
        assert!(released.contains(&("action:key.use".into(), false)));
    }
    #[test]
    fn inventory_overlay_preserves_configured_visibility_and_placements() {
        let mut touch = TouchControls::default();
        for mode in Mode::ALL {
            touch.settings.mode = mode;
            touch.settings.button_visibility[Control::Attack as usize] = 2;
            let before: Vec<_> = Control::ALL
                .into_iter()
                .map(|c| (c, touch.visible(c), touch.placement(c).center))
                .collect();
            touch.inventory_mode = true;
            for (control, visible, center) in before {
                assert_eq!(touch.visible(control), visible);
                assert_eq!(touch.placement(control).center, center);
            }
            touch.inventory_mode = false;
        }
    }
    #[test]
    fn unassigned_button_emits_no_input() {
        let mut touch = TouchControls::default();
        touch.viewport(1920, 1080);
        touch
            .settings
            .custom_buttons
            .push(CustomButton::new("key.keyboard.unknown".into(), 0));
        let point = touch.custom_placement(0).center;
        touch.update(1, point, true, false);
        assert!(touch.key_events().is_empty());
    }
    #[test]
    fn custom_keys_hold_through_motion_and_shared_keys_release_only_after_last_finger() {
        let mut t = TouchControls::default();
        t.viewport(1920, 1080);
        t.settings
            .custom_buttons
            .push(CustomButton::new("key.keyboard.z".into(), 0));
        let p = t.custom_placement(0).center;
        t.update(1, p, true, false);
        t.update(2, p, true, false);
        assert_eq!(t.key_events(), [("key.keyboard.z".into(), true)]);
        t.update(1, [0.99, 0.1], false, false);
        assert!(t.key_events().is_empty());
        t.update(1, p, false, true);
        assert!(t.key_events().is_empty());
        t.update(2, p, false, true);
        assert_eq!(t.key_events(), [("key.keyboard.z".into(), false)]);
    }
    #[test]
    fn cancellation_releases_all_custom_keys_and_scaling_preserves_saved_sizes() {
        let mut t = TouchControls::default();
        t.viewport(1920, 1080);
        let mut btn = CustomButton::new("key.keyboard.z".into(), 0);
        btn.set_event_slot(1, "key.keyboard.x".into());
        btn.set_event_slot(2, "key.mouse.left".into());
        t.settings.custom_buttons.push(btn);
        let stored = t.settings.custom_buttons[0].layouts[0].size;
        t.settings.button_scale = 2.0;
        assert_eq!(t.custom_placement(0).size, stored * 2.0);
        t.update(1, t.custom_placement(0).center, true, false);
        let down = t.key_events();
        assert_eq!(down.len(), 3);
        t.clear();
        let up = t.key_events();
        assert!(up.contains(&("key.keyboard.z".into(), false)));
        assert!(up.contains(&("key.keyboard.x".into(), false)));
        assert!(up.contains(&("key.mouse.left".into(), false)));
        assert_eq!(t.settings.custom_buttons[0].layouts[0].size, stored);
    }

    #[test]
    fn swipe_through_buttons_triggers_each_button_in_sequence_and_zero_opacity_goy_works() {
        let mut t = TouchControls::default();
        t.viewport(1920, 1080);
        t.settings.set_control_style(layout::ControlStyle::GoyControl);
        t.settings.custom_buttons.clear();

        // Create 3 adjacent Swipe: ON buttons at x = 0.30, 0.45, 0.60, y = 0.50
        for (i, (key, cx)) in [
            ("key.keyboard.1", 0.30f32),
            ("key.keyboard.2", 0.45f32),
            ("key.keyboard.3", 0.60f32),
        ]
        .into_iter()
        .enumerate()
        {
            let mut b = CustomButton::new(key.into(), i);
            for m in 0..3 {
                b.layouts[m].center = [cx, 0.50];
                b.layouts[m].size = 0.10;
                b.layouts[m].swipeable = true;
                b.layouts[m].use_goy_style = true;
                // Make button 2 have 0% opacity to verify 0% opacity GoyControl buttons work!
                if i == 1 {
                    b.layouts[m].opacity = 0.0;
                }
            }
            t.settings.custom_buttons.push(b);
        }

        // Start finger 1 on button 1 (0.30, 0.50)
        t.update(1, [0.30, 0.50], true, false);
        assert_eq!(t.key_events(), [("key.keyboard.1".into(), true)]);

        // Fast swipe across button 2 (0.45, 0.50, 0% opacity) all the way to button 3 (0.60, 0.50) in a single frame!
        t.update(1, [0.60, 0.50], false, false);
        let evs = t.key_events();
        assert_eq!(
            evs,
            [
                ("key.keyboard.1".into(), false),
                ("key.keyboard.2".into(), true),
                ("key.keyboard.2".into(), false),
                ("key.keyboard.3".into(), true),
            ]
        );

        // Slide off button 3 into empty space (0.80, 0.50) -> button 3 releases immediately
        t.update(1, [0.80, 0.50], false, false);
        assert_eq!(t.key_events(), [("key.keyboard.3".into(), false)]);
    }

    #[test]
    fn duplicate_input_buttons_preserve_independent_ownership_and_ref_counted_release() {
        let mut t = TouchControls::default();
        t.viewport(1920, 1080);
        t.settings.set_control_style(layout::ControlStyle::GoyControl);
        t.settings.custom_buttons.clear();

        let mut btn_a = CustomButton::new("key.keyboard.left.shift".into(), 0);
        let mut btn_b = CustomButton::new("key.keyboard.left.shift".into(), 1);
        for m in 0..3 {
            btn_a.layouts[m].center = [0.25, 0.50];
            btn_a.layouts[m].size = 0.10;
            btn_a.layouts[m].toggleable = true;
            btn_b.layouts[m].center = [0.75, 0.50];
            btn_b.layouts[m].size = 0.10;
            btn_b.layouts[m].toggleable = true;
        }
        t.settings.custom_buttons.push(btn_a);
        t.settings.custom_buttons.push(btn_b);

        // Toggle Button A on: ONLY Button A is toggled, NEVER Button B!
        t.update(1, [0.25, 0.50], true, false);
        t.update(1, [0.25, 0.50], false, true);
        assert!(t.custom_button_toggled(0));
        assert!(!t.custom_button_toggled(1));
        assert_eq!(t.key_events(), [("key.keyboard.left.shift".into(), true)]);

        // Toggle Button B on: both toggled, NO duplicate press event!
        t.update(2, [0.75, 0.50], true, false);
        t.update(2, [0.75, 0.50], false, true);
        assert!(t.custom_button_toggled(0));
        assert!(t.custom_button_toggled(1));
        assert!(t.key_events().is_empty());

        // Toggle Button A off: Button B stays toggled and key stays held!
        t.update(3, [0.25, 0.50], true, false);
        t.update(3, [0.25, 0.50], false, true);
        assert!(!t.custom_button_toggled(0));
        assert!(t.custom_button_toggled(1));
        assert!(t.key_events().is_empty());

        // Toggle Button B off: last holder gone -> key releases!
        t.update(4, [0.75, 0.50], true, false);
        t.update(4, [0.75, 0.50], false, true);
        assert!(!t.custom_button_toggled(0));
        assert!(!t.custom_button_toggled(1));
        assert_eq!(t.key_events(), [("key.keyboard.left.shift".into(), false)]);
    }

    #[test]
    fn event_slot_4_binds_independently_persists_and_dispatches_in_priority_order() {
        let mut btn = CustomButton::new("key.keyboard.unknown".into(), 0);
        // Binding Event Slot #4 when Slot #1 is unassigned MUST stay in fourth_key!
        btn.set_event_slot(3, "key.mouse.right".into());
        assert_eq!(btn.event_slot(0), "key.keyboard.unknown");
        assert_eq!(btn.event_slot(3), "key.mouse.right");

        btn.set_event_slot(0, "key.mouse.left".into());
        btn.set_event_slot(1, "key.keyboard.space".into());
        btn.set_event_slot(2, "key.keyboard.1".into());
        assert_eq!(btn.event_slot(0), "key.mouse.left");
        assert_eq!(btn.event_slot(1), "key.keyboard.space");
        assert_eq!(btn.event_slot(2), "key.keyboard.1");
        assert_eq!(btn.event_slot(3), "key.mouse.right");

        // JSON round-trip preserves all 4 event slots
        let json = serde_json::to_string(&btn).expect("serialize custom button");
        let parsed: CustomButton = serde_json::from_str(&json).expect("deserialize custom button");
        assert_eq!(parsed, btn);

        // Active tokens dispatch in priority order: hotbar (0) -> jump (1) -> mouse (2)
        let active = parsed.active_tokens();
        assert_eq!(
            active,
            vec![
                "key.keyboard.1",
                "key.keyboard.space",
                "key.mouse.left",
                "key.mouse.right",
            ]
        );

        let mut t = TouchControls::default();
        t.viewport(1920, 1080);
        t.settings.custom_buttons.clear();
        t.settings.custom_buttons.push(parsed);
        let center = t.custom_placement(0).center;
        t.update(1, center, true, false);
        assert_eq!(
            t.key_events(),
            vec![
                ("key.keyboard.1".into(), true),
                ("key.keyboard.space".into(), true),
                ("key.mouse.left".into(), true),
                ("key.mouse.right".into(), true),
            ]
        );
        t.update(1, center, false, true);
        assert_eq!(
            t.key_events(),
            vec![
                ("key.mouse.right".into(), false),
                ("key.mouse.left".into(), false),
                ("key.keyboard.space".into(), false),
                ("key.keyboard.1".into(), false),
            ]
        );
    }

    #[test]
    fn duplicate_hold_buttons_and_toggle_passthrough_preserve_ownership_without_jitter_or_leak() {
        let mut t = TouchControls::default();
        t.viewport(1920, 1080);
        t.settings.set_control_style(layout::ControlStyle::GoyControl);
        t.settings.custom_buttons.clear();

        // Two non-toggleable buttons sharing key.mouse.left
        let mut a = CustomButton::new("key.mouse.left".into(), 0);
        let mut b = CustomButton::new("key.mouse.left".into(), 1);
        // A toggleable + passthrough button placed over the left-side joystick zone
        let mut c = CustomButton::new("key.keyboard.left.shift".into(), 2);
        for m in 0..3 {
            a.layouts[m].center = [0.70, 0.50];
            a.layouts[m].size = 0.10;
            b.layouts[m].center = [0.85, 0.50];
            b.layouts[m].size = 0.10;
            c.layouts[m].center = [0.20, 0.60];
            c.layouts[m].size = 0.12;
            c.layouts[m].toggleable = true;
            c.layouts[m].passthrough = true;
        }
        t.settings.custom_buttons.extend([a, b, c]);

        // Hold A: ONLY A highlighted
        t.update(1, [0.70, 0.50], true, false);
        assert!(t.custom_button_held(0));
        assert!(!t.custom_button_held(1));
        assert_eq!(t.key_events(), [("key.mouse.left".into(), true)]);

        // Hold B while A is held: both highlighted, NO duplicate press event
        t.update(2, [0.85, 0.50], true, false);
        assert!(t.custom_button_held(0));
        assert!(t.custom_button_held(1));
        assert!(t.key_events().is_empty());

        // Release A: B stays held and key stays down
        t.update(1, [0.70, 0.50], false, true);
        assert!(!t.custom_button_held(0));
        assert!(t.custom_button_held(1));
        assert!(t.key_events().is_empty());

        // Release B: last holder gone -> key releases
        t.update(2, [0.85, 0.50], false, true);
        assert!(!t.custom_button_held(1));
        assert_eq!(t.key_events(), [("key.mouse.left".into(), false)]);

        // Tap toggleable + passthrough button C over joystick zone:
        // Must NOT trigger joystick Role::Move, micro-jitter must NOT turn camera,
        // deliberate drag turns camera, and release cleans up passthrough_fingers!
        t.update(3, [0.20, 0.60], true, false);
        assert!(t.custom_button_toggled(2));
        assert!(t.move_anchor().is_none(), "toggle+passthrough button must not trigger joystick");
        assert_eq!(t.key_events(), [("key.keyboard.left.shift".into(), true)]);
        // Tiny micro-jitter (< 0.012) must produce zero camera delta
        assert_eq!(t.update(3, [0.202, 0.601], false, false), [0.0, 0.0]);
        // Deliberate drag (> 0.012) turns camera smoothly
        let delta = t.update(3, [0.24, 0.60], false, false);
        assert!(delta[0] > 0.0, "expected camera delta on deliberate passthrough drag");
        // Release finger 3: passthrough_fingers must NOT leak pointer id 3
        t.update(3, [0.24, 0.60], false, true);
        assert!(!t.passthrough_fingers.contains(&3));
    }

    #[test]
    fn swipeable_custom_button_never_steals_joystick_or_non_swipeable_button_finger() {
        let mut t = TouchControls::default();
        t.viewport(1920, 1080);
        t.settings.set_control_style(layout::ControlStyle::GoyControl);
        t.settings.custom_buttons.clear();

        let mut non_swipe = CustomButton::new("key.mouse.left".into(), 0);
        let mut swipe_btn = CustomButton::new("key.keyboard.1".into(), 1);
        for m in 0..3 {
            non_swipe.layouts[m].center = [0.70, 0.50];
            non_swipe.layouts[m].size = 0.10;
            non_swipe.layouts[m].swipeable = false;
            non_swipe.layouts[m].passthrough = true;
            swipe_btn.layouts[m].center = [0.30, 0.60];
            swipe_btn.layouts[m].size = 0.10;
            swipe_btn.layouts[m].swipeable = true;
        }
        t.settings.custom_buttons.extend([non_swipe, swipe_btn]);

        // 1. Start joystick with finger 1 at [0.15, 0.60], drag right across swipe_btn at [0.30, 0.60]
        t.update(1, [0.15, 0.60], true, false);
        assert!(t.move_anchor().is_some());
        t.update(1, [0.30, 0.60], false, false);
        assert!(t.move_anchor().is_some(), "joystick finger must not be stolen by swipeable button");
        assert!(t.key_events().is_empty(), "joystick drag must not fire swipeable button");
        t.update(1, [0.30, 0.60], false, true);

        // 2. Hold non-swipeable button with finger 2, drag across swipe_btn
        t.update(2, [0.70, 0.50], true, false);
        assert_eq!(t.key_events(), [("key.mouse.left".into(), true)]);
        t.update(2, [0.30, 0.60], false, false);
        assert!(t.custom_button_held(0), "non-swipeable button must retain pointer ownership");
        assert!(!t.custom_button_held(1), "swipeable button must not steal from non-swipeable button");
        assert!(t.key_events().is_empty());
        t.update(2, [0.30, 0.60], false, true);
        assert_eq!(t.key_events(), [("key.mouse.left".into(), false)]);
    }

    #[test]
    fn rectangular_goy_buttons_stay_inside_viewport_across_aspect_ratios() {
        for (w, h) in [(2400, 1080), (1920, 1080), (1080, 2400), (720, 1600)] {
            let mut t = TouchControls::default();
            t.viewport(w, h);
            t.settings.set_control_style(layout::ControlStyle::GoyControl);
            let mut wide = CustomButton::new("key.keyboard.e".into(), 0);
            for m in 0..3 {
                wide.layouts[m].center = [0.99, 0.99];
                wide.layouts[m].size = 0.20;
                wide.layouts[m].width_ratio = 2.4;
                wide.layouts[m].height_ratio = 1.6;
            }
            t.settings.custom_buttons = vec![wide];
            let r = t.custom_placement(0).rect(t.aspect());
            assert!(r[0] >= -1e-4 && r[0] + r[2] <= 1.0 + 1e-4, "{w}x{h} X out of bounds: {r:?}");
            assert!(r[1] >= -1e-4 && r[1] + r[3] <= 1.0 + 1e-4, "{w}x{h} Y out of bounds: {r:?}");
        }
    }

    #[test]
    fn goy_dpad_and_left_handed_joystick_and_visibility_sync() {
        let mut t = TouchControls::default();
        t.viewport(1920, 1080);
        t.settings.set_control_style(layout::ControlStyle::GoyControl);
        t.settings.mode = Mode::Dpad;
        // Empty-screen touch outside D-pad rect must stay Role::Look, not spawn D-pad movement
        t.update(1, [0.40, 0.40], true, false);
        assert!(t.move_anchor().is_none(), "D-pad must not spawn from empty-screen touch");
        t.clear();

        // Left-handed GoyControl FollowFinger mirrors to the right half
        t.settings.mode = Mode::Crosshair;
        t.settings.left_handed = true;
        t.settings.joystick_style.move_area = layout::JoystickMoveArea::FollowFinger;
        t.settings.custom_buttons.clear();
        t.update(2, [0.75, 0.60], true, false);
        assert!(t.move_anchor().is_some(), "left-handed FollowFinger must activate on right side");
        t.clear();

        // NaN dt in update_visibility must not corrupt hud_opacity_scale
        t.update_visibility(false, f32::NAN);
        assert!(t.hud_opacity_scale.is_finite());
        // Fading all the way to 0 clears latched sprint/controls
        t.sprint_latched = true;
        t.latched_controls = 1 << (Control::Jump as u16);
        for _ in 0..20 {
            t.update_visibility(false, 0.05);
        }
        assert_eq!(t.hud_opacity_scale, 0.0);
        assert!(!t.sprint_latched);
        assert_eq!(t.latched_controls, 0);
    }

    #[test]
    fn pojav_action_tokens_validate_and_use_friendly_labels() {
        for (token, label) in [
            ("action:pojav.keyboard", "Keyboard"),
            ("action:pojav.toggle_controls", "Toggle Controls"),
        ] {
            assert!(CustomButton::valid_token(token), "{token} must survive sanitize/load");
            assert_eq!(friendly_token_name(token), label);
            let btn = CustomButton::new(token.into(), 0);
            assert_eq!(btn.label(), label);
            assert_eq!(btn.active_tokens(), vec![token.to_owned()]);
            assert!(!CustomButton::is_keyboard_binding(token));
            assert!(CustomButton::is_mouse_binding(token));
        }
        assert!(choices(false)
            .iter()
            .any(|(token, label)| token == "action:pojav.keyboard" && label == "Keyboard"));
        assert!(choices(false).iter().any(|(token, label)| {
            token == "action:pojav.toggle_controls" && label == "Toggle Controls"
        }));
    }

    #[test]
    fn pojav_toggle_controls_hides_controls_but_keeps_toggle_button_operable() {
        let mut t = TouchControls::default();
        t.viewport(1920, 1080);
        t.settings.custom_buttons.clear();
        let mut toggle = CustomButton::new("action:pojav.toggle_controls".into(), 0);
        let mut other = CustomButton::new("key.keyboard.z".into(), 1);
        for m in 0..3 {
            toggle.layouts[m].center = [0.85, 0.85];
            toggle.layouts[m].size = 0.10;
            other.layouts[m].center = [0.70, 0.50];
            other.layouts[m].size = 0.10;
        }
        t.settings.custom_buttons.push(toggle);
        t.settings.custom_buttons.push(other);
        assert!(t.visible_for_state(Control::Attack, false));
        let toggle_p = t.custom_placement(0).center;
        let other_p = t.custom_placement(1).center;

        t.update(1, toggle_p, true, false);
        t.update(1, toggle_p, false, true);
        assert!(t.controls_hidden);
        assert!(
            t.key_events().is_empty(),
            "toggle-controls action is consumed internally"
        );
        assert!(!t.visible_for_state(Control::Attack, false));
        assert_eq!(t.control_at(t.placement(Control::Attack).center), None);
        assert!(t.custom_at(other_p).is_none(), "ordinary custom controls hide");
        assert_eq!(t.custom_at(toggle_p), Some(0), "toggle button stays reachable");
        assert!(t.custom_visible_for_state(0, false));
        assert!(!t.custom_visible_for_state(1, false));

        // Hidden controls do not own touches: drags become camera look.
        let hit = t.placement(Control::Attack).center;
        assert_eq!(t.update(2, hit, true, false), [0.0, 0.0]);
        let delta = t.update(2, [hit[0] + 0.06, hit[1]], false, false);
        assert!(delta[0] > 0.0, "drag over hidden control must turn the camera");
        t.update(2, [hit[0] + 0.06, hit[1]], false, true);
        assert!(t.key_events().is_empty());

        // Tapping the still-visible toggle button restores the controls.
        t.update(3, toggle_p, true, false);
        t.update(3, toggle_p, false, true);
        assert!(!t.controls_hidden);
        assert!(t.visible_for_state(Control::Attack, false));
        assert!(t.custom_at(other_p).is_some());
        assert!(t.key_events().is_empty());
    }

    #[test]
    fn pojav_keyboard_action_requests_keyboard_without_emitting_token() {
        let mut t = TouchControls::default();
        t.viewport(1920, 1080);
        t.settings.custom_buttons.clear();
        t.settings
            .custom_buttons
            .push(CustomButton::new("action:pojav.keyboard".into(), 0));
        let p = t.custom_placement(0).center;
        t.update(1, p, true, false);
        assert!(t.take_keyboard_request());
        assert!(!t.take_keyboard_request());
        assert!(t.key_events().is_empty());
        t.update(1, p, false, true);
        assert!(t.key_events().is_empty());
        // Pojav's keyboard button is hideable, unlike toggle-controls.
        t.controls_hidden = true;
        assert!(t.custom_at(p).is_none());
        assert!(!t.custom_visible_for_state(0, false));
    }

    fn drawer_link(
        group: &str,
        role: layout::DrawerRole,
        orientation: layout::DrawerOrientation,
        index: usize,
        offset: [f32; 2],
    ) -> layout::DrawerLink {
        layout::DrawerLink {
            group: group.into(),
            role,
            orientation,
            index,
            offset,
        }
    }

    fn place_all(btn: &mut CustomButton, center: [f32; 2], size: f32) {
        for m in 0..3 {
            btn.layouts[m].center = center;
            btn.layouts[m].size = size;
        }
    }

    fn drawer_test_controls() -> TouchControls {
        let mut t = TouchControls::default();
        t.viewport(1920, 1080);
        t.settings.set_control_style(layout::ControlStyle::GoyControl);
        // Drawer touch tests exercise camera drags on the left side, outside the
        // bottom-left dynamic joystick spawn zone.
        t.settings.joystick_style.move_area = JoystickMoveArea::MidBottomLeft;
        t.settings.custom_buttons.clear();
        t
    }

    fn push_drawer_pair(
        t: &mut TouchControls,
        main_center: [f32; 2],
        child_center: [f32; 2],
        offset: [f32; 2],
        orientation: layout::DrawerOrientation,
    ) {
        let mut main = CustomButton::new("key.keyboard.z".into(), 0);
        place_all(&mut main, main_center, 0.10);
        main.drawer = Some(drawer_link(
            "drawer-a",
            layout::DrawerRole::Main,
            orientation,
            0,
            [0.0, 0.0],
        ));
        let mut child = CustomButton::new("key.keyboard.a".into(), 1);
        place_all(&mut child, child_center, 0.08);
        child.drawer = Some(drawer_link(
            "drawer-a",
            layout::DrawerRole::Child,
            orientation,
            1,
            offset,
        ));
        t.settings.custom_buttons.push(main);
        t.settings.custom_buttons.push(child);
    }

    #[test]
    fn drawer_main_toggles_children_and_emits_no_keys() {
        let mut t = drawer_test_controls();
        push_drawer_pair(
            &mut t,
            [0.75, 0.75],
            [0.10, 0.10],
            [-0.15, 0.0],
            layout::DrawerOrientation::Left,
        );
        let main_center = t.custom_placement(0).center;
        let child_center = t.custom_placement(1).center;
        assert!((child_center[0] - (main_center[0] - 0.15)).abs() < 1e-4);
        assert!(!t.drawer_is_open("drawer-a"));
        assert!(!t.drawer_open_for_button(0));
        assert!(!t.custom_visible_for_state(1, false));
        assert_ne!(t.custom_at(child_center), Some(1));

        // Main button toggles the drawer and emits no key events despite its binding.
        t.update(1, main_center, true, false);
        assert!(t.drawer_is_open("drawer-a"));
        assert!(t.drawer_open_for_button(0));
        assert!(t.clicked);
        assert!(t.key_events().is_empty());
        t.update(1, main_center, false, true);
        assert!(t.key_events().is_empty());
        assert!(t.custom_visible_for_state(1, false));
        assert_eq!(t.custom_at(child_center), Some(1));

        // Open child behaves like a normal button.
        t.update(2, child_center, true, false);
        assert_eq!(t.key_events(), [("key.keyboard.a".into(), true)]);
        t.update(2, child_center, false, true);
        assert_eq!(t.key_events(), [("key.keyboard.a".into(), false)]);

        // Tapping the main button again closes the drawer and hides the child.
        t.update(3, main_center, true, false);
        t.update(3, main_center, false, true);
        assert!(!t.drawer_is_open("drawer-a"));
        assert!(!t.drawer_open_for_button(0));
        assert!(t.key_events().is_empty());
        assert!(!t.custom_visible_for_state(1, false));
        assert_ne!(t.custom_at(child_center), Some(1));
    }

    #[test]
    fn drawer_child_placement_follows_main_unless_free() {
        let mut t = drawer_test_controls();
        let mut main = CustomButton::new("key.keyboard.unknown".into(), 0);
        place_all(&mut main, [0.40, 0.50], 0.12);
        for m in 0..3 {
            main.layouts[m].width_ratio = 1.5;
            main.layouts[m].height_ratio = 2.0;
        }
        main.drawer = Some(drawer_link(
            "drawer-a",
            layout::DrawerRole::Main,
            layout::DrawerOrientation::Left,
            0,
            [0.0, 0.0],
        ));
        let mut aligned = CustomButton::new("key.keyboard.a".into(), 1);
        place_all(&mut aligned, [0.90, 0.90], 0.05);
        for m in 0..3 {
            aligned.layouts[m].width_ratio = 0.5;
            aligned.layouts[m].height_ratio = 0.5;
        }
        aligned.drawer = Some(drawer_link(
            "drawer-a",
            layout::DrawerRole::Child,
            layout::DrawerOrientation::Left,
            1,
            [-0.12, 0.03],
        ));
        let mut free = CustomButton::new("key.keyboard.b".into(), 2);
        place_all(&mut free, [0.75, 0.25], 0.07);
        for m in 0..3 {
            free.layouts[m].width_ratio = 1.2;
            free.layouts[m].height_ratio = 0.8;
        }
        free.drawer = Some(drawer_link(
            "drawer-a",
            layout::DrawerRole::Child,
            layout::DrawerOrientation::Free,
            2,
            [-0.30, -0.20],
        ));
        t.settings.custom_buttons.extend([main, aligned, free]);

        let parent = t.custom_placement(0);
        let child = t.custom_placement(1);
        assert!((child.center[0] - (parent.center[0] - 0.12)).abs() < 1e-4);
        assert!((child.center[1] - (parent.center[1] + 0.03)).abs() < 1e-4);
        assert_eq!(child.size, parent.size);
        assert_eq!(child.width_ratio, parent.width_ratio);
        assert_eq!(child.height_ratio, parent.height_ratio);
        let free_child = t.custom_placement(2);
        assert!((free_child.center[0] - 0.75).abs() < 1e-4);
        assert!((free_child.center[1] - 0.25).abs() < 1e-4);
        assert!(free_child.size != parent.size);

        // Left-handed mirrors the aligned drawer consistently with the main button.
        t.settings.left_handed = true;
        let parent_lh = t.custom_placement(0);
        let child_lh = t.custom_placement(1);
        assert!((parent_lh.center[0] - (1.0 - parent.center[0])).abs() < 1e-4);
        assert!((child_lh.center[0] - (1.0 - (0.40 - 0.12))).abs() < 1e-4);
    }

    #[test]
    fn closed_drawer_child_does_not_steal_camera_look_or_swipe() {
        let mut t = drawer_test_controls();
        let mut main = CustomButton::new("key.keyboard.unknown".into(), 0);
        place_all(&mut main, [0.80, 0.80], 0.10);
        main.drawer = Some(drawer_link(
            "drawer-a",
            layout::DrawerRole::Main,
            layout::DrawerOrientation::Left,
            0,
            [0.0, 0.0],
        ));
        let mut child = CustomButton::new("key.keyboard.1".into(), 1);
        place_all(&mut child, [0.30, 0.30], 0.12);
        for m in 0..3 {
            child.layouts[m].swipeable = true;
        }
        child.drawer = Some(drawer_link(
            "drawer-a",
            layout::DrawerRole::Child,
            layout::DrawerOrientation::Free,
            1,
            [0.0, 0.0],
        ));
        t.settings.custom_buttons.extend([main, child]);
        let child_center = t.custom_placement(1).center;

        // Direct drag on a closed child turns the camera instead of consuming the touch.
        t.update(1, child_center, true, false);
        let delta = t.update(1, [child_center[0] + 0.06, child_center[1]], false, false);
        assert!(delta[0] > 0.0, "drag over closed drawer child must turn camera");
        t.update(1, [child_center[0] + 0.06, child_center[1]], false, true);
        assert!(t.key_events().is_empty());

        // Sliding over a closed swipeable child does not trigger it.
        t.update(2, [0.55, 0.40], true, false);
        let delta = t.update(2, child_center, false, false);
        assert!(delta[0] != 0.0 || delta[1] != 0.0);
        assert!(t.key_events().is_empty());
        assert!(!t.custom_fingers.contains_key(&2));
        t.update(2, child_center, false, true);
        assert!(t.key_events().is_empty());
    }

    #[test]
    fn controls_hidden_hides_drawer_main_and_open_children() {
        let mut t = drawer_test_controls();
        push_drawer_pair(
            &mut t,
            [0.75, 0.75],
            [0.10, 0.10],
            [-0.15, 0.0],
            layout::DrawerOrientation::Left,
        );
        let main_center = t.custom_placement(0).center;
        let child_center = t.custom_placement(1).center;
        t.update(1, main_center, true, false);
        t.update(1, main_center, false, true);
        assert!(t.drawer_is_open("drawer-a"));
        assert!(t.custom_visible_for_state(1, false));

        t.controls_hidden = true;
        assert!(!t.custom_visible_for_state(0, false));
        assert!(!t.custom_visible_for_state(1, false));
        assert!(t.custom_at(main_center).is_none());
        assert!(t.custom_at(child_center).is_none());
        t.controls_hidden = false;
        assert!(t.custom_visible_for_state(0, false));
        assert!(t.custom_visible_for_state(1, false));
    }

    #[test]
    fn editor_shows_closed_drawer_children_and_removing_main_detaches_them() {
        let mut t = drawer_test_controls();
        push_drawer_pair(
            &mut t,
            [0.75, 0.75],
            [0.10, 0.10],
            [-0.15, 0.0],
            layout::DrawerOrientation::Left,
        );
        let child_center = t.custom_placement(1).center;
        assert!(!t.drawer_is_open("drawer-a"));
        t.open_editor();
        assert!(t.custom_visible_for_state(1, false));
        assert_eq!(t.custom_at(child_center), Some(1));
        t.cancel_editor();

        // Deleting the main button detaches orphaned children into normal buttons.
        t.remove_custom_button(0);
        assert_eq!(t.settings.custom_buttons.len(), 1);
        assert!(t.settings.custom_buttons[0].drawer.is_none());
        assert!(!t.settings.custom_buttons[0].is_drawer_child());
        assert!(t.custom_visible_for_state(0, false));
        let detached_center = t.custom_placement(0).center;
        assert_eq!(t.custom_at(detached_center), Some(0));
        assert!(!t.drawer_is_open("drawer-a"));
    }
    fn pojav_controls(value: serde_json::Value) -> TouchControls {
        let bytes = serde_json::to_vec(&value).expect("serialize pojav layout");
        let imported = crate::touch::pojav::import_layout(
            &bytes,
            "pojav-test.json",
            &crate::touch::pojav::ImportOptions::default(),
        )
        .expect("import pojav layout");
        let mut t = TouchControls::default();
        t.settings = imported.settings;
        t.viewport(2400, 1080);
        t
    }

    #[test]
    fn pojav_buttons_match_touch_toggle_swipe_and_scroll_semantics() {
        let mut t = pojav_controls(serde_json::json!({
            "version": 8,
            "scaledAt": 100,
            "mControlDataList": [
                {"name": "W", "dynamicX": "0", "dynamicY": "0", "width": 100, "height": 100,
                 "keycodes": [87], "isSwipeable": true,
                 "bgColor": 184549376i64, "strokeColor": -1, "strokeWidth": 0.5},
                {"name": "Toggle", "dynamicX": "400", "dynamicY": "0", "width": 100, "height": 100,
                 "keycodes": [66], "isToggle": true},
                {"name": "SwipeD", "dynamicX": "0", "dynamicY": "400", "width": 100, "height": 100,
                 "keycodes": [68], "isSwipeable": true},
                {"name": "Scroll", "dynamicX": "400", "dynamicY": "400", "width": 100, "height": 100,
                 "keycodes": [-7]}
            ],
            "mDrawerDataList": [],
            "mJoystickDataList": []
        }));
        let a = t.custom_placement(0).center;
        let b = t.custom_placement(1).center;
        let c = t.custom_placement(2).center;
        let scroll = t.custom_placement(3).center;

        // Non-toggle: down presses, release releases.
        assert_eq!(t.custom_at(a), Some(0));
        t.update(1, a, true, false);
        assert_eq!(t.key_events(), [("key.keyboard.w".into(), true)]);
        assert!(t.pojav_button_pressed(0));
        // Slide to the other swipeable button: original releases, target presses.
        t.update(1, c, false, false);
        assert_eq!(
            t.key_events(),
            [
                ("key.keyboard.w".into(), false),
                ("key.keyboard.d".into(), true)
            ]
        );
        assert!(!t.pojav_button_pressed(0));
        assert!(t.pojav_button_pressed(2));
        // Sliding back to own button releases the target and re-presses own.
        t.update(1, a, false, false);
        assert_eq!(
            t.key_events(),
            [
                ("key.keyboard.d".into(), false),
                ("key.keyboard.w".into(), true)
            ]
        );
        t.update(1, a, false, true);
        assert_eq!(t.key_events(), [("key.keyboard.w".into(), false)]);

        // Toggle: nothing on down, flips and sends on up.
        t.update(2, b, true, false);
        assert!(t.key_events().is_empty());
        assert!(!t.custom_button_toggled(1));
        t.update(2, b, false, true);
        assert_eq!(t.key_events(), [("key.keyboard.b".into(), true)]);
        assert!(t.custom_button_toggled(1));
        t.update(3, b, true, false);
        t.update(3, b, false, true);
        assert_eq!(t.key_events(), [("key.keyboard.b".into(), false)]);
        assert!(!t.custom_button_toggled(1));

        // Scroll only fires on release (sendKeyPresses(false)).
        t.update(4, scroll, true, false);
        assert!(t.key_events().is_empty());
        t.update(4, scroll, false, true);
        assert_eq!(t.key_events(), [("mouse.scroll.up".into(), true)]);
    }

    #[test]
    fn pojav_drawers_toggle_on_release_and_children_align() {
        let mut t = pojav_controls(serde_json::json!({
            "version": 8,
            "scaledAt": 100,
            "mControlDataList": [],
            "mDrawerDataList": [{
                "orientation": "right",
                "properties": {
                    "name": "Drawer", "dynamicX": "100", "dynamicY": "100",
                    "width": 80, "height": 80, "keycodes": [0],
                    "bgColor": 150994944i64, "strokeColor": -1, "strokeWidth": 0.5
                },
                "buttonProperties": [{
                    "name": "Sub", "keycodes": [69], "dynamicX": "0", "dynamicY": "0",
                    "width": 10, "height": 10
                }]
            }],
            "mJoystickDataList": []
        }));
        let main = t.custom_placement(0).center;
        let child = t.custom_placement(1).center;
        assert!(child[0] > main[0]);
        assert!(!t.custom_visible_for_state(1, false));
        assert!(t.custom_at(child).is_none());
        // Down does not toggle, release opens.
        t.update(1, main, true, false);
        assert!(!t.drawer_is_open("drawer-0"));
        assert!(t.key_events().is_empty());
        t.update(1, main, false, true);
        assert!(t.drawer_is_open("drawer-0"));
        assert!(t.custom_visible_for_state(1, false));
        assert_eq!(t.custom_at(child), Some(1));
        assert!(t.key_events().is_empty());
        t.update(2, child, true, false);
        assert_eq!(t.key_events(), [("key.keyboard.e".into(), true)]);
        t.update(2, child, false, true);
        assert_eq!(t.key_events(), [("key.keyboard.e".into(), false)]);
        // Tap main again to close.
        t.update(3, main, true, false);
        t.update(3, main, false, true);
        assert!(!t.drawer_is_open("drawer-0"));
    }

    #[test]
    fn pojav_special_buttons_dispatch_on_down_and_release() {
        let mut t = pojav_controls(serde_json::json!({
            "version": 8,
            "scaledAt": 100,
            "mControlDataList": [
                {"name": "Keyboard", "dynamicX": "0", "dynamicY": "0", "width": 80, "height": 80, "keycodes": [-1]},
                {"name": "GUI", "dynamicX": "600", "dynamicY": "0", "width": 80, "height": 80, "keycodes": [-2]},
                {"name": "Mouse", "dynamicX": "1200", "dynamicY": "0", "width": 80, "height": 80, "keycodes": [-5]},
                {"name": "Menu", "dynamicX": "1800", "dynamicY": "0", "width": 80, "height": 80, "keycodes": [-9]}
            ],
            "mDrawerDataList": [],
            "mJoystickDataList": []
        }));
        // Keyboard (-1) requests keyboard on down only.
        let kb = t.custom_placement(0).center;
        t.update(1, kb, true, false);
        assert!(t.take_keyboard_request());
        t.update(1, kb, false, true);
        assert!(!t.take_keyboard_request());
        // Toggle controls (-2) hides controls on down; the GUI button remains reachable.
        let gui = t.custom_placement(1).center;
        t.update(2, gui, true, false);
        assert!(t.controls_hidden);
        assert!(t.custom_at(gui).is_some());
        t.update(2, gui, false, true);
        assert!(t.controls_hidden);
        t.update(3, gui, true, false);
        t.update(3, gui, false, true);
        assert!(!t.controls_hidden);
        // Virtual mouse (-5) emits the toggle token on down only.
        let mouse = t.custom_placement(2).center;
        t.update(4, mouse, true, false);
        assert_eq!(t.key_events(), [("mouse.virtual.toggle".into(), true)]);
        t.update(4, mouse, false, true);
        assert!(t.key_events().is_empty());
        // App menu (-9) opens the floating menu token.
        let menu = t.custom_placement(3).center;
        t.update(5, menu, true, false);
        assert_eq!(t.key_events(), [("action:pojav.app_menu".into(), true)]);
        t.update(5, menu, false, true);
        assert!(t.key_events().is_empty());
    }

    #[test]
    fn pojav_joystick_emits_8way_wasd_and_forward_lock() {
        let mut t = pojav_controls(serde_json::json!({
            "version": 8,
            "scaledAt": 100,
            "mControlDataList": [],
            "mDrawerDataList": [],
            "mJoystickDataList": [{
                "name": "Stick", "dynamicX": "20", "dynamicY": "20", "width": 100, "height": 100,
                "forwardLock": true, "absolute": true, "strokeWidth": 1, "strokeColor": -1
            }]
        }));
        let p = t.settings.pojav_joysticks[0].placement;
        let aspect = t.aspect();
        let (view_rect, center_u, side) = t.pojav_joystick_geometry(&p, aspect);
        let center = [center_u[0] / aspect, center_u[1]];
        assert!(side > 0.1);
        assert_eq!(t.pojav_joystick_at(center), Some(0));
        // Down at centre: no direction yet (deadzone).
        t.update(1, center, true, false);
        assert!(t.key_events().is_empty());
        // Right of centre beyond 35% deadzone -> EAST -> D.
        let right = [(center_u[0] + side * 0.2) / aspect, center_u[1]];
        t.update(1, right, false, false);
        assert_eq!(t.key_events(), [("key.keyboard.d".into(), true)]);
        // Above centre -> NORTH -> W, releasing D.
        let up = [center_u[0] / aspect, center_u[1] - side * 0.2];
        t.update(1, up, false, false);
        assert_eq!(
            t.key_events(),
            [
                ("key.keyboard.d".into(), false),
                ("key.keyboard.w".into(), true)
            ]
        );
        // Small move within deadzone -> direction none, releases W.
        let near = [center_u[0] / aspect, center_u[1] - side * 0.03];
        t.update(1, near, false, false);
        assert_eq!(t.key_events(), [("key.keyboard.w".into(), false)]);
        // Drag above the square view's top edge to the forward-lock target.
        let stroke_u = t.settings.pojav_joysticks[0].placement.stroke_size
            / t.pojav_joystick_screen_h(0);
        let lock_dist = (side * 0.5 - stroke_u * 0.5).max(0.0);
        let lock_y = view_rect[1] - lock_dist - 0.01;
        let locked = [center_u[0] / aspect, lock_y];
        t.update(1, locked, false, false);
        let ev = t.key_events();
        assert!(ev.contains(&("key.keyboard.left.control".into(), true)), "{ev:?}");
        assert!(ev.contains(&("key.keyboard.w".into(), true)), "{ev:?}");
        // Release clears direction and forward lock.
        t.update(1, locked, false, true);
        let ev = t.key_events();
        assert!(ev.contains(&("key.keyboard.w".into(), false)), "{ev:?}");
        assert!(ev.contains(&("key.keyboard.left.control".into(), false)), "{ev:?}");
        assert!(!t.pojav_joystick_fingers.contains_key(&1));
    }

}
