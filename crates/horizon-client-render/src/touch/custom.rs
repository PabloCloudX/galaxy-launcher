//! User-added keys share drawing/hit geometry and retain per-finger ownership.
use super::*;
use layout::Placement;
use serde::{Deserialize, Serialize};
/// PojavControl `SPECIALBTN_KEYBOARD`: opens the platform on-screen keyboard.
pub const POJAV_KEYBOARD_TOKEN: &str = "action:pojav.keyboard";
/// PojavControl `SPECIALBTN_TOGGLECTRL`: hides/shows the touch controls.
pub const POJAV_TOGGLE_CONTROLS_TOKEN: &str = "action:pojav.toggle_controls";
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
                "action:pojav.keyboard" | "action:pojav.toggle_controls"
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
                [POJAV_KEYBOARD_TOKEN, POJAV_TOGGLE_CONTROLS_TOKEN]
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
    pub(super) fn custom_update(
        &mut self,
        id: u64,
        point: [f32; 2],
        started: bool,
        ended: bool,
    ) -> bool {
        if ended {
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
                return self.activate_custom_button_at(id, index, point, false);
            }
            return false;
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
        t.update(2, [0.40, 0.40], true, false);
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
}
