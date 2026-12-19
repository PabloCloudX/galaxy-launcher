//! PojavLauncher `PojavControl` control-layout import/export.
//!
//! Supports the current v8 schema and the legacy v1-v7 formats by converting
//! them to v8 semantics the same way PojavLauncher's `LayoutConverter` does,
//! then maps the controls onto Horizon's Galaxy Touch (`GoyControl`) custom
//! buttons and built-in `Move` joystick.
//!
//! JSON field names and defaults mirror PojavLauncher's Gson model
//! (`CustomControls`, `ControlData`, `ControlJoystickData`,
//! `ControlDrawerData`).

use serde::de::{Deserializer, Error as DeError};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::touch::layout::{DrawerLink, DrawerOrientation, DrawerRole};
use crate::touch::{
    Control, ControlStyle, CustomButton, JoystickMoveArea, Mode, Placement, Settings,
};

pub mod expr;
pub mod keys;

const DEFAULT_BG_COLOR: i32 = 0x4D00_0000;
const DEFAULT_STROKE_COLOR: i32 = -1; // 0xFFFFFFFF

const GLFW_KEY_LEFT_SHIFT: i32 = 340;
const GLFW_KEY_LEFT_CONTROL: i32 = 341;
const GLFW_KEY_LEFT_ALT: i32 = 342;

// ---------------------------------------------------------------------------
// Public import/export API
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct ImportOptions {
    /// Landscape viewport physical width in px, e.g. 2400.
    pub width_px: f32,
    /// Landscape viewport physical height in px, e.g. 1080.
    pub height_px: f32,
    /// Physical px per dp, e.g. 3.0.
    pub density: f32,
    /// Pojav `PREF_BUTTONSIZE`, default 100.0.
    pub preferred_scale: f32,
    /// Pojav control margin in dp (`ControlInterface.getMarginDistance()` = 2dp).
    pub margin_dp: f32,
}

impl Default for ImportOptions {
    fn default() -> Self {
        Self {
            width_px: 2400.0,
            height_px: 1080.0,
            density: 3.0,
            preferred_scale: 100.0,
            margin_dp: 2.0,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct ImportReport {
    pub format_version: i32,
    pub mapped_buttons: usize,
    pub mapped_joysticks: usize,
    pub mapped_drawers: usize,
    pub skipped: Vec<String>,
    pub notes: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct ImportedPojav {
    pub settings: crate::touch::Settings,
    pub report: ImportReport,
}

// ---------------------------------------------------------------------------
// PojavControl JSON schema (v8)
// ---------------------------------------------------------------------------

fn default_control_name() -> String {
    "button".to_string()
}
fn default_one_f32() -> f32 {
    1.0
}
fn default_control_size() -> f32 {
    50.0
}
fn default_bg_color() -> i32 {
    DEFAULT_BG_COLOR
}
fn default_control_stroke_color() -> i32 {
    DEFAULT_STROKE_COLOR
}
fn default_true() -> bool {
    true
}
fn default_version() -> i32 {
    -1
}
fn default_scaled_at() -> f32 {
    100.0
}
fn default_orientation() -> Orientation {
    Orientation::Left
}

fn deserialize_string_flexible<'de, D>(deserializer: D) -> Result<String, D::Error>
where
    D: Deserializer<'de>,
{
    let value = Option::<Value>::deserialize(deserializer)?;
    Ok(match value {
        None | Some(Value::Null) => String::new(),
        Some(Value::String(s)) => s,
        Some(Value::Number(n)) => n.to_string(),
        Some(Value::Bool(b)) => b.to_string(),
        Some(_) => String::new(),
    })
}

fn deserialize_name<'de, D>(deserializer: D) -> Result<String, D::Error>
where
    D: Deserializer<'de>,
{
    let s = deserialize_string_flexible(deserializer)?;
    if s.is_empty() {
        Ok(default_control_name())
    } else {
        Ok(s)
    }
}

fn deserialize_keycodes<'de, D>(deserializer: D) -> Result<[i32; 4], D::Error>
where
    D: Deserializer<'de>,
{
    let value = Option::<Value>::deserialize(deserializer)?;
    let mut out = [0i32; 4];
    match value {
        None | Some(Value::Null) => {}
        Some(Value::Array(items)) => {
            for (i, item) in items.into_iter().take(4).enumerate() {
                let code = match item {
                    Value::Number(n) => n
                        .as_i64()
                        .map(|v| v as i32)
                        .or_else(|| n.as_u64().map(|v| v as i32))
                        .or_else(|| {
                            n.as_f64()
                                .filter(|f| f.is_finite())
                                .map(|f| f as i32)
                        })
                        .unwrap_or(0),
                    Value::String(s) => s
                        .trim()
                        .parse::<i64>()
                        .map(|v| v as i32)
                        .or_else(|_| s.trim().parse::<u64>().map(|v| v as i32))
                        .unwrap_or(0),
                    _ => 0,
                };
                out[i] = code;
            }
        }
        Some(_) => return Err(DeError::custom("keycodes must be an array of integers")),
    }
    Ok(out)
}

fn color_from_json_value(value: Option<Value>) -> Option<i32> {
    match value? {
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                Some(i as i32)
            } else if let Some(u) = n.as_u64() {
                Some(u as i32)
            } else {
                n.as_f64()
                    .filter(|f| f.is_finite())
                    .map(|f| f as i64 as i32)
            }
        }
        Value::String(s) => {
            let t = s.trim();
            if let Some(hex) = t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")) {
                u64::from_str_radix(hex, 16).ok().map(|v| v as i32)
            } else {
                t.parse::<i64>()
                    .ok()
                    .map(|v| v as i32)
                    .or_else(|| t.parse::<u64>().ok().map(|v| v as i32))
            }
        }
        _ => None,
    }
}

fn deserialize_bg_color<'de, D>(deserializer: D) -> Result<i32, D::Error>
where
    D: Deserializer<'de>,
{
    let value = Option::<Value>::deserialize(deserializer)?;
    Ok(color_from_json_value(value).unwrap_or(DEFAULT_BG_COLOR))
}

fn deserialize_control_stroke_color<'de, D>(deserializer: D) -> Result<i32, D::Error>
where
    D: Deserializer<'de>,
{
    let value = Option::<Value>::deserialize(deserializer)?;
    Ok(color_from_json_value(value).unwrap_or(DEFAULT_STROKE_COLOR))
}

fn deserialize_vec_or_null<'de, D, T>(deserializer: D) -> Result<Vec<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    Ok(Option::<Vec<T>>::deserialize(deserializer)?.unwrap_or_default())
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ControlData {
    #[serde(
        rename = "dynamicX",
        default,
        deserialize_with = "deserialize_string_flexible"
    )]
    pub dynamic_x: String,
    #[serde(
        rename = "dynamicY",
        default,
        deserialize_with = "deserialize_string_flexible"
    )]
    pub dynamic_y: String,
    #[serde(rename = "isToggle", default)]
    pub is_toggle: bool,
    #[serde(rename = "passThruEnabled", default)]
    pub pass_thru_enabled: bool,
    #[serde(rename = "name", default = "default_control_name", deserialize_with = "deserialize_name")]
    pub name: String,
    #[serde(rename = "keycodes", default, deserialize_with = "deserialize_keycodes")]
    pub keycodes: [i32; 4],
    #[serde(rename = "opacity", default = "default_one_f32")]
    pub opacity: f32,
    #[serde(rename = "bgColor", default = "default_bg_color", deserialize_with = "deserialize_bg_color")]
    pub bg_color: i32,
    #[serde(
        rename = "strokeColor",
        default = "default_control_stroke_color",
        deserialize_with = "deserialize_control_stroke_color"
    )]
    pub stroke_color: i32,
    #[serde(rename = "strokeWidth", default)]
    pub stroke_width: f32,
    #[serde(rename = "cornerRadius", default)]
    pub corner_radius: f32,
    #[serde(rename = "isSwipeable", default)]
    pub is_swipeable: bool,
    #[serde(rename = "displayInGame", default = "default_true")]
    pub display_in_game: bool,
    #[serde(rename = "displayInMenu", default = "default_true")]
    pub display_in_menu: bool,
    #[serde(rename = "width", default = "default_control_size")]
    pub width: f32,
    #[serde(rename = "height", default = "default_control_size")]
    pub height: f32,
    /// Original JSON object when parsed from a v8 file, preserved for lossless export.
    #[serde(skip)]
    pub raw_json: Option<Value>,
}

impl Default for ControlData {
    fn default() -> Self {
        Self {
            dynamic_x: String::new(),
            dynamic_y: String::new(),
            is_toggle: false,
            pass_thru_enabled: false,
            name: default_control_name(),
            keycodes: [0; 4],
            opacity: 1.0,
            bg_color: DEFAULT_BG_COLOR,
            stroke_color: DEFAULT_STROKE_COLOR,
            stroke_width: 0.0,
            corner_radius: 0.0,
            is_swipeable: false,
            display_in_game: true,
            display_in_menu: true,
            width: 50.0,
            height: 50.0,
            raw_json: None,
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ControlJoystickData {
    #[serde(flatten)]
    pub control: ControlData,
    #[serde(rename = "forwardLock", default)]
    pub forward_lock: bool,
    #[serde(rename = "absolute", default)]
    pub absolute: bool,
    #[serde(skip)]
    pub raw_json: Option<Value>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum Orientation {
    Down,
    Left,
    Up,
    Right,
    Free,
}

impl Orientation {
    fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_uppercase().as_str() {
            "DOWN" => Some(Self::Down),
            "LEFT" => Some(Self::Left),
            "UP" => Some(Self::Up),
            "RIGHT" => Some(Self::Right),
            "FREE" => Some(Self::Free),
            _ => None,
        }
    }

    fn from_index(index: i64) -> Option<Self> {
        match index {
            0 => Some(Self::Down),
            1 => Some(Self::Left),
            2 => Some(Self::Up),
            3 => Some(Self::Right),
            4 => Some(Self::Free),
            _ => None,
        }
    }
}

fn deserialize_orientation<'de, D>(deserializer: D) -> Result<Orientation, D::Error>
where
    D: Deserializer<'de>,
{
    let value = Option::<Value>::deserialize(deserializer)?;
    let Some(value) = value else {
        return Ok(Orientation::Left);
    };
    let parsed = match value {
        Value::String(s) => Orientation::parse(&s),
        Value::Number(n) => n.as_i64().and_then(Orientation::from_index),
        _ => None,
    };
    Ok(parsed.unwrap_or(Orientation::Left))
}

fn drawer_orientation(orientation: Orientation) -> DrawerOrientation {
    match orientation {
        Orientation::Down => DrawerOrientation::Down,
        Orientation::Left => DrawerOrientation::Left,
        Orientation::Up => DrawerOrientation::Up,
        Orientation::Right => DrawerOrientation::Right,
        Orientation::Free => DrawerOrientation::Free,
    }
}

fn pojav_orientation(orientation: DrawerOrientation) -> Orientation {
    match orientation {
        DrawerOrientation::Down => Orientation::Down,
        DrawerOrientation::Left => Orientation::Left,
        DrawerOrientation::Up => Orientation::Up,
        DrawerOrientation::Right => Orientation::Right,
        DrawerOrientation::Free => Orientation::Free,
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ControlDrawerData {
    #[serde(
        rename = "buttonProperties",
        default,
        deserialize_with = "deserialize_vec_or_null"
    )]
    pub button_properties: Vec<ControlData>,
    #[serde(rename = "properties", default)]
    pub properties: ControlData,
    #[serde(
        rename = "orientation",
        default = "default_orientation",
        deserialize_with = "deserialize_orientation"
    )]
    pub orientation: Orientation,
}

impl Default for ControlDrawerData {
    fn default() -> Self {
        Self {
            button_properties: Vec::new(),
            properties: ControlData::default(),
            orientation: Orientation::Left,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CustomControls {
    #[serde(default = "default_version")]
    pub version: i32,
    #[serde(rename = "scaledAt", default = "default_scaled_at")]
    pub scaled_at: f32,
    #[serde(
        rename = "mControlDataList",
        default,
        deserialize_with = "deserialize_vec_or_null"
    )]
    pub control_data_list: Vec<ControlData>,
    #[serde(
        rename = "mDrawerDataList",
        default,
        deserialize_with = "deserialize_vec_or_null"
    )]
    pub drawer_data_list: Vec<ControlDrawerData>,
    #[serde(
        rename = "mJoystickDataList",
        default,
        deserialize_with = "deserialize_vec_or_null"
    )]
    pub joystick_data_list: Vec<ControlJoystickData>,
}

impl Default for CustomControls {
    fn default() -> Self {
        Self {
            version: -1,
            scaled_at: 100.0,
            control_data_list: Vec::new(),
            drawer_data_list: Vec::new(),
            joystick_data_list: Vec::new(),
        }
    }
}

// ---------------------------------------------------------------------------
// Detection and parsing
// ---------------------------------------------------------------------------

/// True when JSON value looks like a PojavLauncher control layout (not Horizon Settings).
pub fn is_pojav_layout(value: &Value) -> bool {
    let Some(obj) = value.as_object() else {
        return false;
    };
    // Horizon Settings markers win, so a Horizon preset is never mistaken for Pojav.
    const HORIZON_KEYS: [&str; 10] = [
        "custom_buttons",
        "control_style",
        "layouts",
        "button_visibility",
        "joystick_style",
        "mode",
        "control_labels",
        "sensitivity",
        "button_scale",
        "split_controls",
    ];
    if HORIZON_KEYS.iter().any(|k| obj.contains_key(*k)) {
        return false;
    }
    const POJAV_KEYS: [&str; 5] = [
        "mControlDataList",
        "mDrawerDataList",
        "mJoystickDataList",
        "version",
        "scaledAt",
    ];
    POJAV_KEYS.iter().any(|k| obj.contains_key(*k))
}

fn validate_options(options: &ImportOptions) -> Result<(), String> {
    if !options.width_px.is_finite()
        || options.width_px <= 0.0
        || !options.height_px.is_finite()
        || options.height_px <= 0.0
    {
        return Err("viewport width_px/height_px must be positive finite values".to_string());
    }
    if !options.density.is_finite() || options.density <= 0.0 {
        return Err("density must be a positive finite value".to_string());
    }
    if !options.preferred_scale.is_finite() || options.preferred_scale <= 0.0 {
        return Err("preferred_scale must be a positive finite value".to_string());
    }
    if !options.margin_dp.is_finite() {
        return Err("margin_dp must be finite".to_string());
    }
    Ok(())
}

fn detect_version(
    obj: &serde_json::Map<String, Value>,
    file_name: &str,
) -> Result<i32, String> {
    let Some(raw) = obj.get("version") else {
        return Ok(1); // Unversioned layouts are v1 in Pojav.
    };
    let parsed = match raw {
        Value::Number(n) => n
            .as_i64()
            .or_else(|| n.as_f64().filter(|f| f.fract() == 0.0).map(|f| f as i64)),
        Value::String(s) => s.trim().parse::<i64>().ok(),
        _ => None,
    };
    let Some(version) = parsed else {
        return Err(format!("{file_name}: invalid Pojav layout version field"));
    };
    if version < 1 || version > 8 {
        return Err(format!(
            "{file_name}: unsupported PojavControl layout version {version}"
        ));
    }
    Ok(version as i32)
}

fn parse_controls(value: &Value, file_name: &str) -> Result<CustomControls, String> {
    serde_json::from_value::<CustomControls>(value.clone())
        .map_err(|e| format!("{file_name}: invalid PojavControl layout: {e}"))
}

fn attach_raw_json(layout: &mut CustomControls, value: &Value) {
    let Some(obj) = value.as_object() else {
        return;
    };
    if let Some(raw) = obj.get("mControlDataList").and_then(Value::as_array) {
        for (control, raw) in layout.control_data_list.iter_mut().zip(raw) {
            if raw.is_object() {
                control.raw_json = Some(raw.clone());
            }
        }
    }
    if let Some(raw) = obj.get("mDrawerDataList").and_then(Value::as_array) {
        for (drawer, raw) in layout.drawer_data_list.iter_mut().zip(raw) {
            if let Some(props) = raw.get("properties")
                && props.is_object()
            {
                drawer.properties.raw_json = Some(props.clone());
            }
            if let Some(subs) = raw.get("buttonProperties").and_then(Value::as_array) {
                for (sub, raw_sub) in drawer.button_properties.iter_mut().zip(subs) {
                    if raw_sub.is_object() {
                        sub.raw_json = Some(raw_sub.clone());
                    }
                }
            }
        }
    }
    if let Some(raw) = obj.get("mJoystickDataList").and_then(Value::as_array) {
        for (joystick, raw) in layout.joystick_data_list.iter_mut().zip(raw) {
            if raw.is_object() {
                joystick.raw_json = Some(raw.clone());
                joystick.control.raw_json = Some(raw.clone());
            }
        }
    }
}

fn map_get_string(obj: &serde_json::Map<String, Value>, key: &str) -> Option<String> {
    match obj.get(key)? {
        Value::String(s) => Some(s.clone()),
        Value::Number(n) => Some(n.to_string()),
        Value::Bool(b) => Some(b.to_string()),
        _ => None,
    }
}

fn map_get_f64(obj: &serde_json::Map<String, Value>, key: &str) -> Option<f64> {
    match obj.get(key)? {
        Value::Number(n) => n.as_f64(),
        Value::String(s) => s.trim().parse::<f64>().ok(),
        _ => None,
    }
}

fn map_get_i64(obj: &serde_json::Map<String, Value>, key: &str) -> Option<i64> {
    match obj.get(key)? {
        Value::Number(n) => n
            .as_i64()
            .or_else(|| n.as_u64().map(|v| v as i64))
            .or_else(|| n.as_f64().filter(|f| f.is_finite()).map(|f| f as i64)),
        Value::String(s) => s
            .trim()
            .parse::<i64>()
            .ok()
            .or_else(|| s.trim().parse::<f64>().ok().map(|f| f as i64)),
        Value::Bool(b) => Some(i64::from(*b)),
        _ => None,
    }
}

fn map_get_bool(obj: &serde_json::Map<String, Value>, key: &str) -> Option<bool> {
    match obj.get(key)? {
        Value::Bool(b) => Some(*b),
        Value::Number(n) => n.as_f64().map(|v| v != 0.0),
        Value::String(s) => match s.trim().to_ascii_lowercase().as_str() {
            "true" | "1" => Some(true),
            "false" | "0" => Some(false),
            _ => None,
        },
        _ => None,
    }
}

fn apply_xy_fallback(
    control: &mut ControlData,
    raw: &serde_json::Map<String, Value>,
    options: &ImportOptions,
) {
    if control.dynamic_x.trim().is_empty() {
        if let Some(x) = map_get_f64(raw, "x") {
            if x.is_finite() && options.width_px.is_finite() && options.width_px > 0.0 {
                control.dynamic_x = format!(
                    "{} * ${{screen_width}}",
                    x / options.width_px as f64
                );
            }
        }
    }
    if control.dynamic_y.trim().is_empty() {
        if let Some(y) = map_get_f64(raw, "y") {
            if y.is_finite() && options.height_px.is_finite() && options.height_px > 0.0 {
                control.dynamic_y = format!(
                    "{} * ${{screen_height}}",
                    y / options.height_px as f64
                );
            }
        }
    }
}

fn convert_v1_layout(value: &Value, options: &ImportOptions) -> Result<CustomControls, String> {
    let obj = value
        .as_object()
        .ok_or_else(|| "v1 layout root must be a JSON object".to_string())?;
    let raw_controls = obj
        .get("mControlDataList")
        .and_then(Value::as_array)
        .ok_or_else(|| "v1 layout is missing mControlDataList array".to_string())?;

    let mut controls = Vec::with_capacity(raw_controls.len());
    for (index, entry) in raw_controls.iter().enumerate() {
        let raw = entry
            .as_object()
            .ok_or_else(|| format!("v1 mControlDataList[{index}] is not an object"))?;
        let mut control = ControlData::default();
        control.name = map_get_string(raw, "name")
            .filter(|s| !s.is_empty())
            .unwrap_or_else(default_control_name);
        control.dynamic_x = map_get_string(raw, "dynamicX").unwrap_or_default();
        control.dynamic_y = map_get_string(raw, "dynamicY").unwrap_or_default();
        apply_xy_fallback(&mut control, raw, options);

        let transparency = map_get_i64(raw, "transparency").unwrap_or(0) as f32;
        control.opacity = (100.0 - transparency) / 100.0;
        control.pass_thru_enabled = map_get_bool(raw, "passThruEnabled")
            .or_else(|| map_get_bool(raw, "passthru"))
            .unwrap_or(false);
        control.is_toggle = map_get_bool(raw, "isToggle").unwrap_or(false);
        if let Some(width_px) = map_get_f64(raw, "width") {
            control.width = (width_px as f32) / options.density;
        }
        if let Some(height_px) = map_get_f64(raw, "height") {
            control.height = (height_px as f32) / options.density;
        }
        control.bg_color = DEFAULT_BG_COLOR;
        control.stroke_width = 0.0;
        if map_get_bool(raw, "isRound").unwrap_or(false) {
            control.corner_radius = 35.0;
        }

        let mut keycodes = [0i32; 4];
        let mut next = 0usize;
        if map_get_bool(raw, "holdShift").unwrap_or(false) && next < 4 {
            keycodes[next] = GLFW_KEY_LEFT_SHIFT;
            next += 1;
        }
        if map_get_bool(raw, "holdCtrl").unwrap_or(false) && next < 4 {
            keycodes[next] = GLFW_KEY_LEFT_CONTROL;
            next += 1;
        }
        if map_get_bool(raw, "holdAlt").unwrap_or(false) && next < 4 {
            keycodes[next] = GLFW_KEY_LEFT_ALT;
            next += 1;
        }
        let keycode = map_get_i64(raw, "keycode").unwrap_or(0) as i32;
        if next < 4 {
            keycodes[next] = keycode;
        }
        control.keycodes = keycodes;
        controls.push(control);
    }

    let mut layout = CustomControls::default();
    layout.control_data_list = controls;
    layout.scaled_at = map_get_f64(obj, "scaledAt")
        .filter(|v| v.is_finite())
        .map(|v| v as f32)
        .unwrap_or(100.0);
    layout.version = 8;
    Ok(layout)
}

fn convert_v2_layout(
    value: &Value,
    file_name: &str,
    options: &ImportOptions,
) -> Result<CustomControls, String> {
    let obj = value
        .as_object()
        .ok_or_else(|| format!("{file_name}: v2 layout root must be a JSON object"))?;
    let raw_controls = obj
        .get("mControlDataList")
        .and_then(Value::as_array)
        .ok_or_else(|| format!("{file_name}: v2 layout is missing mControlDataList array"))?;
    let mut layout = parse_controls(value, file_name)?;

    for (index, raw_entry) in raw_controls.iter().enumerate() {
        let Some(control) = layout.control_data_list.get_mut(index) else {
            break;
        };
        if let Some(raw) = raw_entry.as_object() {
            apply_xy_fallback(control, raw, options);
        }
    }

    if let Some(raw_drawers) = obj.get("mDrawerDataList").and_then(Value::as_array) {
        for (index, raw_entry) in raw_drawers.iter().enumerate() {
            let Some(drawer) = layout.drawer_data_list.get_mut(index) else {
                break;
            };
            if let Some(raw_drawer) = raw_entry.as_object() {
                if let Some(raw_props) = raw_drawer.get("properties").and_then(Value::as_object) {
                    apply_xy_fallback(&mut drawer.properties, raw_props, options);
                }
            }
        }
    }

    convert_stroke_width(&mut layout, options);
    layout.version = 8;
    Ok(layout)
}

fn stroke_percent_to_dp(percent: f32, width_dp: f32, height_dp: f32, density: f32) -> f32 {
    if !percent.is_finite() || !width_dp.is_finite() || !height_dp.is_finite() {
        return 0.0;
    }
    let width_px = width_dp * density;
    let height_px = height_dp * density;
    let max_size = width_px.max(height_px);
    // Mirrors LayoutConverter.computeStrokeWidth + Tools.pxToDp, including the
    // Java `(int)` truncation before converting back to dp.
    let width_px_int = ((max_size / 2.0) * (percent / 100.0)) as i32 as f32;
    width_px_int / density
}

fn convert_stroke_width(layout: &mut CustomControls, options: &ImportOptions) {
    let density = options.density;
    for control in &mut layout.control_data_list {
        control.stroke_width =
            stroke_percent_to_dp(control.stroke_width, control.width, control.height, density);
    }
    for drawer in &mut layout.drawer_data_list {
        let parent_w = drawer.properties.width;
        let parent_h = drawer.properties.height;
        drawer.properties.stroke_width = stroke_percent_to_dp(
            drawer.properties.stroke_width,
            parent_w,
            parent_h,
            density,
        );
        for sub in &mut drawer.button_properties {
            // LayoutConverter converts drawer sub-buttons using the parent's
            // width for both dimensions.
            sub.stroke_width =
                stroke_percent_to_dp(sub.stroke_width, parent_w, parent_w, density);
        }
    }
}

fn convert_v6_7_joysticks(layout: &mut CustomControls) {
    for joystick in &mut layout.joystick_data_list {
        let width = joystick.control.width;
        let height = joystick.control.height;
        if height > width && width > 0.0 && width.is_finite() && height.is_finite() {
            let ratio = height / width;
            let ratio_text = format!("{ratio}");
            let replacement = format!("({ratio_text} * ${{height}})");
            joystick.control.dynamic_x =
                joystick.control.dynamic_x.replace("${height}", &replacement);
            let replaced_y = joystick.control.dynamic_y.replace("${height}", &replacement);
            let extra = format!(" + ({} * ${{height}})", ratio - 1.0);
            joystick.control.dynamic_y = format!("{replaced_y}{extra}");
            joystick.control.height = width;
        }
    }
}

fn control_is_sane(control: &ControlData) -> Result<(), String> {
    if !control.width.is_finite() || !control.height.is_finite() {
        return Err("width/height is not finite".to_string());
    }
    if control.width <= 0.0 || control.height <= 0.0 {
        return Err("width/height is zero or negative".to_string());
    }
    if control.dynamic_x.contains("Infinity")
        || control.dynamic_y.contains("Infinity")
        || control.dynamic_x.contains("NaN")
        || control.dynamic_y.contains("NaN")
    {
        return Err("dynamic position contains a non-finite value".to_string());
    }
    Ok(())
}

fn display_name<'a>(name: &'a str, fallback: &'a str) -> &'a str {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        fallback
    } else {
        trimmed
    }
}

fn sanitize_layout_with_report(layout: &mut CustomControls, report: &mut ImportReport) {
    let controls = std::mem::take(&mut layout.control_data_list);
    for control in controls {
        match control_is_sane(&control) {
            Ok(()) => layout.control_data_list.push(control),
            Err(reason) => {
                let label = display_name(&control.name, "button");
                report
                    .skipped
                    .push(format!("button '{label}': {reason}"));
            }
        }
    }

    let drawers = std::mem::take(&mut layout.drawer_data_list);
    for drawer in drawers {
        match control_is_sane(&drawer.properties) {
            Ok(()) => layout.drawer_data_list.push(drawer),
            Err(reason) => {
                let label = display_name(&drawer.properties.name, "drawer");
                report
                    .skipped
                    .push(format!("drawer '{label}': {reason}"));
            }
        }
    }

    let joysticks = std::mem::take(&mut layout.joystick_data_list);
    for joystick in joysticks {
        match control_is_sane(&joystick.control) {
            Ok(()) => layout.joystick_data_list.push(joystick),
            Err(reason) => {
                let label = display_name(&joystick.control.name, "joystick");
                report
                    .skipped
                    .push(format!("joystick '{label}': {reason}"));
            }
        }
    }
}

/// Parse Pojav JSON bytes (v1..v8), convert legacy to v8 semantics, convert to Horizon Settings.
pub fn import_layout(
    bytes: &[u8],
    file_name: &str,
    options: &ImportOptions,
) -> Result<ImportedPojav, String> {
    validate_options(options)?;
    let value: Value = serde_json::from_slice(bytes)
        .map_err(|e| format!("{file_name}: invalid JSON: {e}"))?;
    if !is_pojav_layout(&value) {
        return Err(format!(
            "{file_name}: data does not look like a PojavLauncher control layout"
        ));
    }
    let obj = value
        .as_object()
        .ok_or_else(|| format!("{file_name}: layout root must be a JSON object"))?;
    let format_version = detect_version(obj, file_name)?;

    let mut layout_meta: Option<crate::touch::layout::PojavLayoutMeta> = None;
    let mut layout = match format_version {
        1 => convert_v1_layout(&value, options)
            .map_err(|e| format!("{file_name}: {e}"))?,
        2 => convert_v2_layout(&value, file_name, options)?,
        3..=5 => {
            let mut layout = parse_controls(&value, file_name)?;
            convert_stroke_width(&mut layout, options);
            layout.version = 8;
            layout
        }
        6 | 7 => {
            let mut layout = parse_controls(&value, file_name)?;
            convert_v6_7_joysticks(&mut layout);
            layout.version = 8;
            layout
        }
        8 => {
            let mut layout = parse_controls(&value, file_name)?;
            attach_raw_json(&mut layout, &value);
            let mut extra = serde_json::Map::new();
            for (key, raw) in obj {
                if !matches!(
                    key.as_str(),
                    "version"
                        | "scaledAt"
                        | "mControlDataList"
                        | "mDrawerDataList"
                        | "mJoystickDataList"
                ) {
                    extra.insert(key.clone(), raw.clone());
                }
            }
            let (_, screen_h_dp) = screen_size_dp(options);
            layout_meta = Some(crate::touch::layout::PojavLayoutMeta {
                scaled_at: layout.scaled_at,
                screen_height_dp: screen_h_dp,
                extra,
            });
            layout.version = 8;
            layout
        }
        other => {
            return Err(format!(
                "{file_name}: unsupported PojavControl layout version {other}"
            ))
        }
    };

    let mut report = ImportReport {
        format_version,
        ..ImportReport::default()
    };
    if format_version < 8 {
        report.notes.push(format!(
            "Converted legacy PojavControl layout v{format_version} to v8 semantics."
        ));
    }
    let (_, screen_h_dp_meta) = screen_size_dp(options);
    if layout_meta.is_none() {
        layout_meta = Some(crate::touch::layout::PojavLayoutMeta {
            scaled_at: layout.scaled_at,
            screen_height_dp: screen_h_dp_meta,
            extra: serde_json::Map::new(),
        });
    }
    sanitize_layout_with_report(&mut layout, &mut report);
    let mut settings = convert_layout_to_settings(layout, options, &mut report);
    settings.pojav_layout = layout_meta;
    Ok(ImportedPojav { settings, report })
}

// ---------------------------------------------------------------------------
// Pojav -> Horizon Settings conversion
// ---------------------------------------------------------------------------

fn screen_size_dp(options: &ImportOptions) -> (f32, f32) {
    (
        options.width_px / options.density,
        options.height_px / options.density,
    )
}

fn make_vars(width_px: f32, height_px: f32, options: &ImportOptions) -> expr::Vars {
    let screen_width = options.width_px;
    let screen_height = options.height_px;
    expr::Vars {
        screen_width,
        screen_height,
        // Pojav uses `(int) dpToPx(2)` for the drawer margin.
        margin: (options.margin_dp * options.density).trunc(),
        width: width_px,
        height: height_px,
        right: screen_width - width_px,
        bottom: screen_height - height_px,
        preferred_scale: options.preferred_scale,
        density: options.density,
    }
}

fn eval_dynamic(raw: &str, vars: &expr::Vars) -> Result<f32, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(0.0);
    }
    match expr::eval(trimmed, vars) {
        Ok(value) if value.is_finite() => Ok(value),
        Ok(value) => Err(format!("position evaluated to non-finite value {value}")),
        Err(err) => {
            // Gracefully accept plain numeric strings even if the expression
            // evaluator rejects a leading `+` or similar formatting.
            if let Ok(value) = trimmed.parse::<f32>() {
                if value.is_finite() {
                    return Ok(value);
                }
            }
            Err(format!("invalid dynamic position '{raw}': {err}"))
        }
    }
}

/// Return `[x_dp, y_dp, scaled_width_dp, scaled_height_dp]` for a control.
fn evaluate_geometry(
    control: &ControlData,
    scale_factor: f32,
    options: &ImportOptions,
) -> Result<[f32; 4], String> {
    // Mirrors ControlInterface.preProcessProperties:
    // width/height = stored_dp / layout.scaledAt * preferred_scale.
    let width_dp = control.width * scale_factor;
    let height_dp = control.height * scale_factor;
    if !width_dp.is_finite()
        || !height_dp.is_finite()
        || width_dp <= 0.0
        || height_dp <= 0.0
    {
        return Err("scaled width/height is invalid".to_string());
    }
    let width_px = width_dp * options.density;
    let height_px = height_dp * options.density;
    if !width_px.is_finite()
        || !height_px.is_finite()
        || width_px <= 0.0
        || height_px <= 0.0
    {
        return Err("scaled width/height in px is invalid".to_string());
    }
    // Pojav evaluates dynamic expressions in physical pixels.
    let vars = make_vars(width_px, height_px, options);
    let x_px = eval_dynamic(&control.dynamic_x, &vars)?;
    let y_px = eval_dynamic(&control.dynamic_y, &vars)?;
    if !x_px.is_finite() || !y_px.is_finite() {
        return Err("position is not finite".to_string());
    }
    let x_dp = x_px / options.density;
    let y_dp = y_px / options.density;
    if !x_dp.is_finite() || !y_dp.is_finite() {
        return Err("position is not finite".to_string());
    }
    Ok([x_dp, y_dp, width_dp, height_dp])
}

#[allow(clippy::too_many_arguments)]
fn placement_from_control(
    control: &ControlData,
    geom: [f32; 4],
    options: &ImportOptions,
    label: &str,
    visibility_override: Option<(bool, bool)>,
    report: &mut ImportReport,
) -> Result<Placement, String> {
    let [x_dp, y_dp, w_dp, h_dp] = geom;
    if !x_dp.is_finite()
        || !y_dp.is_finite()
        || !w_dp.is_finite()
        || !h_dp.is_finite()
        || w_dp <= 0.0
        || h_dp <= 0.0
    {
        return Err("non-finite or invalid control geometry".to_string());
    }
    let (screen_w, screen_h) = screen_size_dp(options);
    let center_x_raw = (x_dp + w_dp * 0.5) / screen_w;
    let center_y_raw = (y_dp + h_dp * 0.5) / screen_h;
    let size_raw = h_dp / screen_h;
    let width_ratio_raw = w_dp / h_dp;

    let finite_or = |report: &mut ImportReport, field: &str, raw: f32, fallback: f32| -> f32 {
        if raw.is_finite() {
            raw
        } else {
            report.notes.push(format!(
                "button '{label}': {field} is non-finite; using {fallback:.4}"
            ));
            fallback
        }
    };
    let center_x = finite_or(report, "center X", center_x_raw, 0.5);
    let center_y = finite_or(report, "center Y", center_y_raw, 0.5);
    let size = finite_or(report, "size", size_raw, 0.15);
    let width_ratio = finite_or(report, "width_ratio", width_ratio_raw, 1.0);

    let opacity = if control.opacity.is_finite() {
        control.opacity.clamp(0.0, 1.0)
    } else {
        report
            .notes
            .push(format!("button '{label}': opacity is non-finite; using 1.0"));
        1.0
    };

    // Pojav draws strokeWidth * layoutScale / 100 dp after load; layoutScale is
    // set to preferred_scale when the layout is loaded into ControlLayout.
    let stroke_size = if control.stroke_width.is_finite() {
        control.stroke_width * options.preferred_scale / 100.0
    } else {
        report
            .notes
            .push(format!("button '{label}': strokeWidth is non-finite; using 0"));
        0.0
    };

    let min_dim = w_dp.min(h_dp);
    let roundness = if control.corner_radius.is_finite() {
        (min_dim * 0.5) * (control.corner_radius / 100.0)
    } else {
        report.notes.push(format!(
            "button '{label}': cornerRadius is non-finite; using 0"
        ));
        0.0
    };

    let mut placement = Placement::new(center_x, center_y, size);
    placement.opacity = opacity;
    placement.pojav = crate::touch::layout::PojavStyle {
        enabled: true,
        corner_percent: if control.corner_radius.is_finite() {
            control.corner_radius
        } else {
            0.0
        },
    };
    placement.passthrough = control.pass_thru_enabled;
    placement.toggleable = control.is_toggle;
    placement.swipeable = control.is_swipeable;
    placement.shape = 0;
    placement.icon_id = 0;
    placement.width_ratio = width_ratio;
    placement.height_ratio = 1.0;
    placement.use_goy_style = true;
    placement.stroke_size = stroke_size;
    placement.stroke_margin = 0.0;
    placement.stroke_roundness = roundness;
    placement.stroke_color = control.stroke_color as u32;
    placement.button_color = control.bg_color as u32;
    placement.shadow_size = 0.0;
    placement.roundness = roundness;
    let (visible_in_game, visible_in_menu) =
        visibility_override.unwrap_or((control.display_in_game, control.display_in_menu));
    placement.visible_in_game = visible_in_game;
    placement.visible_in_menu = visible_in_menu;
    Ok(placement)
}

fn is_unknown_token(token: &str) -> bool {
    let trimmed = token.trim();
    trimmed.is_empty() || trimmed == "key.keyboard.unknown"
}

fn make_custom_button(
    control: &ControlData,
    placement: Placement,
    ignore_keys: bool,
) -> CustomButton {
    let (key, second_key, third_key, fourth_key) = if ignore_keys {
        (
            "key.keyboard.unknown".to_string(),
            String::new(),
            String::new(),
            String::new(),
        )
    } else {
        let tokens = [
            keys::glfw_to_token(control.keycodes[0]),
            keys::glfw_to_token(control.keycodes[1]),
            keys::glfw_to_token(control.keycodes[2]),
            keys::glfw_to_token(control.keycodes[3]),
        ];
        let key = if is_unknown_token(&tokens[0]) {
            "key.keyboard.unknown".to_string()
        } else {
            tokens[0].clone()
        };
        let second = if is_unknown_token(&tokens[1]) {
            String::new()
        } else {
            tokens[1].clone()
        };
        let third = if is_unknown_token(&tokens[2]) {
            String::new()
        } else {
            tokens[2].clone()
        };
        let fourth = if is_unknown_token(&tokens[3]) {
            String::new()
        } else {
            tokens[3].clone()
        };
        (key, second, third, fourth)
    };
    CustomButton {
        key,
        second_key,
        third_key,
        fourth_key,
        custom_label: control.name.clone(),
        always_visible: false,
        layouts: [placement; 3],
        drawer: None,
        pojav: None,
    }
}

fn snapshot_values(
    label: String,
    keys: [String; 4],
    placement: &Placement,
) -> crate::touch::layout::PojavControlSnapshot {
    crate::touch::layout::PojavControlSnapshot {
        label,
        keys,
        center: placement.center,
        size: placement.size,
        width_ratio: placement.width_ratio,
        opacity: placement.opacity,
        bg_color: placement.button_color,
        stroke_color: placement.stroke_color,
        stroke_size: placement.stroke_size,
        roundness: placement.roundness,
        toggleable: placement.toggleable,
        swipeable: placement.swipeable,
        passthrough: placement.passthrough,
        visible_in_game: placement.visible_in_game,
        visible_in_menu: placement.visible_in_menu,
    }
}

fn control_snapshot(button: &CustomButton, placement: &Placement) -> crate::touch::layout::PojavControlSnapshot {
    snapshot_values(
        export_button_label(button),
        [
            button.key.clone(),
            button.second_key.clone(),
            button.third_key.clone(),
            button.fourth_key.clone(),
        ],
        placement,
    )
}

fn raw_control_json(control: &ControlData) -> Value {
    control
        .raw_json
        .clone()
        .unwrap_or_else(|| serde_json::to_value(control).unwrap_or_else(|_| Value::Object(Default::default())))
}

fn attach_button_meta(control: &ControlData, button: &mut CustomButton, placement: &Placement, scaled_at: f32) {
    button.pojav = Some(crate::touch::layout::PojavButtonMeta {
        raw: raw_control_json(control),
        snapshot: control_snapshot(button, placement),
        scaled_at,
    });
}

fn push_custom_button(
    settings: &mut Settings,
    _report: &mut ImportReport,
    button: CustomButton,
    _label: &str,
) -> bool {
    settings.custom_buttons.push(button);
    true
}

fn convert_layout_to_settings(
    mut layout: CustomControls,
    options: &ImportOptions,
    report: &mut ImportReport,
) -> Settings {
    let mut settings = Settings::default_goycontrol();
    settings.control_style = ControlStyle::GoyControl;
    settings.mode = Mode::Crosshair;
    settings.sensitivity = 1.0;
    settings.sensitivity_horizontal = 1.0;
    settings.sensitivity_vertical = 1.0;
    settings.custom_buttons.clear();
    settings.button_visibility = [2u8; 14];

    let scale_factor = if layout.scaled_at.is_finite() && layout.scaled_at > 0.0 {
        options.preferred_scale / layout.scaled_at
    } else {
        report.notes.push(
            "Layout scaledAt is invalid; button sizes were not rescaled.".to_string(),
        );
        1.0
    };

    // Main control buttons.
    let controls = std::mem::take(&mut layout.control_data_list);
    for control in &controls {
        let label = display_name(&control.name, "button");
        let geom = match evaluate_geometry(control, scale_factor, options) {
            Ok(geom) => geom,
            Err(err) => {
                report
                    .skipped
                    .push(format!("button '{label}': {err}"));
                continue;
            }
        };
        let placement =
            match placement_from_control(control, geom, options, label, None, report) {
                Ok(placement) => placement,
                Err(err) => {
                    report
                        .skipped
                        .push(format!("button '{label}': {err}"));
                    continue;
                }
            };
        let mut button = make_custom_button(control, placement, false);
        attach_button_meta(control, &mut button, &placement, layout.scaled_at);
        if push_custom_button(&mut settings, report, button, label) {
            report.mapped_buttons += 1;
        }
    }

    // Drawers: keep the main drawer button and its sub-buttons as drawer groups.
    let (screen_w_dp, screen_h_dp) = screen_size_dp(options);
    let drawers = std::mem::take(&mut layout.drawer_data_list);
    for (drawer_index, drawer) in drawers.iter().enumerate() {
        let parent = &drawer.properties;
        let parent_label = display_name(&parent.name, "Drawer");
        let parent_geom = match evaluate_geometry(parent, scale_factor, options) {
            Ok(geom) => geom,
            Err(err) => {
                report
                    .skipped
                    .push(format!("drawer '{parent_label}': {err}"));
                continue;
            }
        };
        let parent_placement =
            match placement_from_control(parent, parent_geom, options, parent_label, None, report)
            {
                Ok(placement) => placement,
                Err(err) => {
                    report
                        .skipped
                        .push(format!("drawer '{parent_label}': {err}"));
                    continue;
                }
            };
        let group = format!("drawer-{drawer_index}");
        let orientation = drawer_orientation(drawer.orientation);
        let mut main_button = make_custom_button(parent, parent_placement, true);
        main_button.drawer = Some(DrawerLink {
            group: group.clone(),
            role: DrawerRole::Main,
            orientation,
            index: 0,
            offset: [0.0, 0.0],
        });
        attach_button_meta(parent, &mut main_button, &parent_placement, layout.scaled_at);
        if !push_custom_button(&mut settings, report, main_button, parent_label) {
            continue;
        }

        let [parent_x, parent_y, parent_w, parent_h] = parent_geom;
        let margin = options.margin_dp;
        let visibility_override = Some((parent.display_in_game, parent.display_in_menu));
        for (index, sub) in drawer.button_properties.iter().enumerate() {
            let sub_label = display_name(&sub.name, "button");
            let offset = (index as f32 + 1.0) * (parent_w + margin);
            let offset_y = (index as f32 + 1.0) * (parent_h + margin);
            let geom = match drawer.orientation {
                Orientation::Free => match evaluate_geometry(sub, scale_factor, options) {
                    Ok(geom) => geom,
                    Err(err) => {
                        report.skipped.push(format!(
                            "drawer '{parent_label}' sub-button '{sub_label}': {err}"
                        ));
                        continue;
                    }
                },
                Orientation::Right => [parent_x + offset, parent_y, parent_w, parent_h],
                Orientation::Left => [parent_x - offset, parent_y, parent_w, parent_h],
                Orientation::Up => [parent_x, parent_y - offset_y, parent_w, parent_h],
                Orientation::Down => [parent_x, parent_y + offset_y, parent_w, parent_h],
            };
            let placement = match placement_from_control(
                sub,
                geom,
                options,
                sub_label,
                visibility_override,
                report,
            ) {
                Ok(placement) => placement,
                Err(err) => {
                    report.skipped.push(format!(
                        "drawer '{parent_label}' sub-button '{sub_label}': {err}"
                    ));
                    continue;
                }
            };
            // Store the normalized center offset from the main button using the
            // same raw geometry spacing as the aligned placement above.
            let drawer_offset = match drawer.orientation {
                Orientation::Free => [0.0, 0.0],
                Orientation::Right => [offset / screen_w_dp, 0.0],
                Orientation::Left => [-offset / screen_w_dp, 0.0],
                Orientation::Down => [0.0, offset_y / screen_h_dp],
                Orientation::Up => [0.0, -offset_y / screen_h_dp],
            };
            let mut sub_button = make_custom_button(sub, placement, false);
            sub_button.drawer = Some(DrawerLink {
                group: group.clone(),
                role: DrawerRole::Child,
                orientation,
                index,
                offset: drawer_offset,
            });
            attach_button_meta(sub, &mut sub_button, &placement, layout.scaled_at);
            let _ = push_custom_button(&mut settings, report, sub_button, sub_label);
        }
        report.mapped_drawers += 1;
    }
    if report.mapped_drawers > 0 {
        report.notes.push(
            "Pojav drawers are mapped to Galaxy Touch drawer groups (tap the main button to open/close)."
                .to_string(),
        );
    }

    // Joysticks: keep every Pojav joystick with its own placement, style and
    // 8-way WASD/forward-lock runtime (Pojav supports any number of them).
    let (_, screen_h_dp) = screen_size_dp(options);
    let joysticks = std::mem::take(&mut layout.joystick_data_list);
    for joystick in &joysticks {
        let label = display_name(&joystick.control.name, "Joystick");
        let geom = match evaluate_geometry(&joystick.control, scale_factor, options) {
            Ok(geom) => geom,
            Err(err) => {
                report
                    .skipped
                    .push(format!("joystick '{label}': {err}"));
                continue;
            }
        };
        let placement = match placement_from_control(
            &joystick.control,
            geom,
            options,
            label,
            None,
            report,
        ) {
            Ok(placement) => placement,
            Err(err) => {
                report
                    .skipped
                    .push(format!("joystick '{label}': {err}"));
                continue;
            }
        };
        let raw = joystick
            .raw_json
            .clone()
            .or_else(|| joystick.control.raw_json.clone())
            .unwrap_or_else(|| {
                serde_json::to_value(joystick).unwrap_or_else(|_| Value::Object(Default::default()))
            });
        settings.pojav_joysticks.push(crate::touch::layout::PojavJoystick {
            placement,
            forward_lock: joystick.forward_lock,
            absolute: joystick.absolute,
            name: label.to_string(),
            screen_height_dp: screen_h_dp,
            forward_lock_norm: 60.0 / screen_h_dp.max(1.0),
            meta: Some(crate::touch::layout::PojavJoystickMeta {
                raw,
                snapshot: snapshot_values(
                    label.to_string(),
                    [
                        "key.keyboard.unknown".to_string(),
                        String::new(),
                        String::new(),
                        String::new(),
                    ],
                    &placement,
                ),
                scaled_at: layout.scaled_at,
            }),
        });
        report.mapped_joysticks += 1;
    }

    // Hide unused built-in placements: Pojav layouts are drawn exclusively from
    // the imported custom buttons and joystick list.
    for mode in 0..3 {
        for control in Control::ALL {
            let placement = &mut settings.layouts[mode][control as usize];
            placement.visible_in_game = false;
            placement.visible_in_menu = false;
            placement.use_goy_style = true;
        }
    }
    settings.button_visibility[Control::Move as usize] = 2;

    settings
}

// ---------------------------------------------------------------------------
// Horizon Settings -> Pojav v8 export
// ---------------------------------------------------------------------------

fn export_opacity(opacity: f32) -> f32 {
    if opacity.is_finite() {
        opacity.clamp(0.0, 1.0)
    } else {
        1.0
    }
}

fn export_stroke_width(stroke_size: f32, preferred_scale: f32) -> f32 {
    if !stroke_size.is_finite() {
        return 0.0;
    }
    // Reverse of import: stroke_size = strokeWidth * preferred_scale / 100.
    (stroke_size.max(0.0) * 100.0 / preferred_scale).max(0.0)
}

fn corner_percent_from_radius(radius_dp: f32, width_dp: f32, height_dp: f32) -> f32 {
    let min_dim = width_dp.min(height_dp);
    if !radius_dp.is_finite() || radius_dp <= 0.0 || !min_dim.is_finite() || min_dim <= 0.0 {
        return 0.0;
    }
    (radius_dp / (min_dim * 0.5)) * 100.0
}

fn token_to_code(token: &str) -> i32 {
    let trimmed = token.trim();
    if trimmed.is_empty() || trimmed == "key.keyboard.unknown" {
        0
    } else {
        keys::token_to_glfw(trimmed).unwrap_or(0)
    }
}

fn export_dynamic(
    center_fraction: f32,
    size_dp: f32,
    screen_dp: f32,
    screen_var: &str,
    size_var: &str,
) -> String {
    let top_left = center_fraction * screen_dp - size_dp * 0.5;
    if center_fraction > 0.5 {
        // Right/bottom anchored, matching Pojav's generateDynamicX/Y style.
        let ratio = (top_left + size_dp) / screen_dp;
        format!("{} * ${{{}}} - ${{{}}}", ratio, screen_var, size_var)
    } else {
        let ratio = top_left / screen_dp;
        format!("{} * ${{{}}}", ratio, screen_var)
    }
}

fn export_geometry(
    placement: &Placement,
    options: &ImportOptions,
    label: &str,
) -> Result<(String, String, f32, f32), String> {
    if !placement.center[0].is_finite()
        || !placement.center[1].is_finite()
        || !placement.size.is_finite()
        || placement.size <= 0.0
    {
        return Err(format!("{label}: placement center/size is invalid"));
    }
    let width_ratio = if placement.width_ratio.is_finite() && placement.width_ratio > 0.0 {
        placement.width_ratio
    } else {
        1.0
    };
    let (screen_w, screen_h) = screen_size_dp(options);
    let height_dp = placement.size * screen_h;
    let width_dp = height_dp * width_ratio;
    if !height_dp.is_finite() || !width_dp.is_finite() || height_dp <= 0.0 || width_dp <= 0.0 {
        return Err(format!("{label}: exported width/height is invalid"));
    }
    let dynamic_x = export_dynamic(
        placement.center[0],
        width_dp,
        screen_w,
        "screen_width",
        "width",
    );
    let dynamic_y = export_dynamic(
        placement.center[1],
        height_dp,
        screen_h,
        "screen_height",
        "height",
    );
    Ok((dynamic_x, dynamic_y, width_dp, height_dp))
}

fn button_placement(button: &CustomButton, mode_index: usize) -> Placement {
    button
        .layouts
        .get(mode_index)
        .copied()
        .unwrap_or_else(|| Placement::new(0.5, 0.5, 0.105))
}

fn export_button_label(button: &CustomButton) -> String {
    let trimmed = button.custom_label.trim();
    if trimmed.is_empty() {
        button.label()
    } else {
        trimmed.to_string()
    }
}

fn button_keycodes(button: &CustomButton) -> [i32; 4] {
    [
        token_to_code(&button.key),
        token_to_code(&button.second_key),
        token_to_code(&button.third_key),
        token_to_code(&button.fourth_key),
    ]
}

fn close_f32(a: f32, b: f32) -> bool {
    a.is_finite() && b.is_finite() && (a - b).abs() <= 1e-5 * a.abs().max(b.abs()).max(1.0)
}

fn apply_raw_geometry_and_visuals(
    map: &mut serde_json::Map<String, Value>,
    snap: &crate::touch::layout::PojavControlSnapshot,
    scaled_at: f32,
    placement: &Placement,
    label: &str,
    keys: &[String; 4],
    keycodes: [i32; 4],
    options: &ImportOptions,
    layout_scaled_at: f32,
    auto_geometry: (&str, &str, f32, f32),
    context: &str,
) -> Result<(), String> {
    let (auto_x, auto_y, width_runtime, height_runtime) = auto_geometry;
    let geometry_changed = !close_f32(placement.center[0], snap.center[0])
        || !close_f32(placement.center[1], snap.center[1])
        || !close_f32(placement.size, snap.size)
        || !close_f32(placement.width_ratio, snap.width_ratio)
        || !map.contains_key("dynamicX")
        || !map.contains_key("dynamicY")
        || !map.contains_key("width")
        || !map.contains_key("height");
    if geometry_changed {
        if !placement.center[0].is_finite()
            || !placement.center[1].is_finite()
            || !placement.size.is_finite()
            || placement.size <= 0.0
        {
            return Err(format!("{context}: placement center/size is invalid"));
        }
        let layout_scale = if scaled_at.is_finite() && scaled_at > 0.0 {
            scaled_at
        } else {
            layout_scaled_at
        };
        let scale_back = layout_scale / options.preferred_scale;
        map.insert("dynamicX".into(), Value::String(auto_x.to_string()));
        map.insert("dynamicY".into(), Value::String(auto_y.to_string()));
        map.insert(
            "width".into(),
            serde_json::Number::from_f64((width_runtime * scale_back) as f64)
                .map(Value::Number)
                .unwrap_or(Value::from(50)),
        );
        map.insert(
            "height".into(),
            serde_json::Number::from_f64((height_runtime * scale_back) as f64)
                .map(Value::Number)
                .unwrap_or(Value::from(50)),
        );
    }
    if label != snap.label {
        map.insert("name".into(), Value::String(label.to_string()));
    }
    if keys != &snap.keys {
        map.insert(
            "keycodes".into(),
            Value::Array(keycodes.iter().map(|c| Value::from(*c)).collect()),
        );
    }
    if !close_f32(placement.opacity, snap.opacity) {
        map.insert("opacity".into(), Value::from(export_opacity(placement.opacity) as f64));
    }
    if placement.button_color != snap.bg_color {
        map.insert("bgColor".into(), Value::from(placement.button_color as i32));
    }
    if placement.stroke_color != snap.stroke_color {
        map.insert(
            "strokeColor".into(),
            Value::from(placement.stroke_color as i32),
        );
    }
    if !close_f32(placement.stroke_size, snap.stroke_size) {
        map.insert(
            "strokeWidth".into(),
            Value::from(export_stroke_width(placement.stroke_size, options.preferred_scale) as f64),
        );
    }
    if !close_f32(placement.roundness, snap.roundness) {
        map.insert(
            "cornerRadius".into(),
            Value::from(corner_percent_from_radius(
                placement.roundness,
                width_runtime,
                height_runtime,
            ) as f64),
        );
    }
    if placement.toggleable != snap.toggleable {
        map.insert("isToggle".into(), Value::Bool(placement.toggleable));
    }
    if placement.passthrough != snap.passthrough {
        map.insert("passThruEnabled".into(), Value::Bool(placement.passthrough));
    }
    if placement.swipeable != snap.swipeable {
        map.insert("isSwipeable".into(), Value::Bool(placement.swipeable));
    }
    if placement.visible_in_game != snap.visible_in_game {
        map.insert("displayInGame".into(), Value::Bool(placement.visible_in_game));
    }
    if placement.visible_in_menu != snap.visible_in_menu {
        map.insert("displayInMenu".into(), Value::Bool(placement.visible_in_menu));
    }
    Ok(())
}

fn plain_control_value(
    button: &CustomButton,
    placement: &Placement,
    options: &ImportOptions,
    context: &str,
    keycodes: [i32; 4],
) -> Result<Value, String> {
    let (dynamic_x, dynamic_y, width_dp, height_dp) =
        export_geometry(placement, options, context)?;
    let data = ControlData {
        dynamic_x,
        dynamic_y,
        is_toggle: placement.toggleable,
        pass_thru_enabled: placement.passthrough,
        name: export_button_label(button),
        keycodes,
        opacity: export_opacity(placement.opacity),
        bg_color: placement.button_color as i32,
        stroke_color: placement.stroke_color as i32,
        stroke_width: export_stroke_width(placement.stroke_size, options.preferred_scale),
        corner_radius: corner_percent_from_radius(placement.roundness, width_dp, height_dp),
        is_swipeable: placement.swipeable,
        display_in_game: placement.visible_in_game,
        display_in_menu: placement.visible_in_menu,
        width: width_dp,
        height: height_dp,
        raw_json: None,
    };
    serde_json::to_value(data).map_err(|e| format!("{context}: {e}"))
}

fn export_control_value(
    button: &CustomButton,
    placement: &Placement,
    options: &ImportOptions,
    context: &str,
    keycodes: [i32; 4],
    layout_scaled_at: f32,
) -> Result<Value, String> {
    let Some(meta) = &button.pojav else {
        return plain_control_value(button, placement, options, context, keycodes);
    };
    let (dynamic_x, dynamic_y, width_dp, height_dp) =
        export_geometry(placement, options, context)?;
    let mut map = meta.raw.as_object().cloned().unwrap_or_default();
    let label = export_button_label(button);
    let keys = [
        button.key.clone(),
        button.second_key.clone(),
        button.third_key.clone(),
        button.fourth_key.clone(),
    ];
    apply_raw_geometry_and_visuals(
        &mut map,
        &meta.snapshot,
        meta.scaled_at,
        placement,
        &label,
        &keys,
        keycodes,
        options,
        layout_scaled_at,
        (&dynamic_x, &dynamic_y, width_dp, height_dp),
        context,
    )?;
    Ok(Value::Object(map))
}

fn export_joystick_value(
    joystick: &crate::touch::layout::PojavJoystick,
    options: &ImportOptions,
    layout_scaled_at: f32,
) -> Result<Value, String> {
    let placement = &joystick.placement;
    let context = format!("joystick '{}'", joystick.name);
    let (dynamic_x, dynamic_y, width_dp, height_dp) =
        export_geometry(placement, options, &context)?;
    if let Some(meta) = &joystick.meta {
        let mut map = meta.raw.as_object().cloned().unwrap_or_default();
        let keys = [
            "key.keyboard.unknown".to_string(),
            String::new(),
            String::new(),
            String::new(),
        ];
        apply_raw_geometry_and_visuals(
            &mut map,
            &meta.snapshot,
            meta.scaled_at,
            placement,
            &joystick.name,
            &keys,
            [0; 4],
            options,
            layout_scaled_at,
            (&dynamic_x, &dynamic_y, width_dp, height_dp),
            &context,
        )?;
        if joystick.forward_lock || map.contains_key("forwardLock") {
            map.insert("forwardLock".into(), Value::Bool(joystick.forward_lock));
        }
        if joystick.absolute || map.contains_key("absolute") {
            map.insert("absolute".into(), Value::Bool(joystick.absolute));
        }
        return Ok(Value::Object(map));
    }
    let control = ControlData {
        dynamic_x,
        dynamic_y,
        is_toggle: placement.toggleable,
        pass_thru_enabled: placement.passthrough,
        name: joystick.name.clone(),
        keycodes: [0; 4],
        opacity: export_opacity(placement.opacity),
        bg_color: placement.button_color as i32,
        stroke_color: placement.stroke_color as i32,
        stroke_width: export_stroke_width(placement.stroke_size, options.preferred_scale),
        corner_radius: corner_percent_from_radius(placement.roundness, width_dp, height_dp),
        is_swipeable: placement.swipeable,
        display_in_game: placement.visible_in_game,
        display_in_menu: placement.visible_in_menu,
        width: width_dp,
        height: height_dp,
        raw_json: None,
    };
    let data = ControlJoystickData {
        control,
        forward_lock: joystick.forward_lock,
        absolute: joystick.absolute,
        raw_json: None,
    };
    serde_json::to_value(data).map_err(|e| format!("{context}: {e}"))
}

struct PendingExportDrawer {
    group: String,
    main: Option<(usize, DrawerLink)>,
    children: Vec<(usize, DrawerLink)>,
}

fn aligned_child_offset(
    orientation: DrawerOrientation,
    index: usize,
    parent_w_dp: f32,
    parent_h_dp: f32,
    options: &ImportOptions,
) -> [f32; 2] {
    let (screen_w, screen_h) = screen_size_dp(options);
    let step = index as f32 + 1.0;
    match orientation {
        DrawerOrientation::Right => [
            step * (parent_w_dp + options.margin_dp) / screen_w,
            0.0,
        ],
        DrawerOrientation::Left => [
            -step * (parent_w_dp + options.margin_dp) / screen_w,
            0.0,
        ],
        DrawerOrientation::Down => [
            0.0,
            step * (parent_h_dp + options.margin_dp) / screen_h,
        ],
        DrawerOrientation::Up => [
            0.0,
            -step * (parent_h_dp + options.margin_dp) / screen_h,
        ],
        DrawerOrientation::Free => [0.0, 0.0],
    }
}

/// Export Horizon Settings into PojavControl v8 JSON value/string (best-effort reverse mapping).
pub fn export_layout(settings: &Settings, options: &ImportOptions) -> Result<Value, String> {
    validate_options(options)?;
    let mode_index = settings.mode.index();
    let layout_scaled_at = settings
        .pojav_layout
        .as_ref()
        .map(|m| m.scaled_at)
        .filter(|v| v.is_finite() && *v > 0.0)
        .unwrap_or(options.preferred_scale);
    let mut controls = Vec::with_capacity(settings.custom_buttons.len());
    let mut pending_drawers: Vec<PendingExportDrawer> = Vec::new();
    for (index, button) in settings.custom_buttons.iter().enumerate() {
        let placement = button_placement(button, mode_index);
        let label = export_button_label(button);
        let context = format!("button #{} '{}'", index + 1, label);
        let drawer_link = button.drawer.as_ref().filter(|link| {
            !link.group.is_empty()
                && matches!(link.role, DrawerRole::Main | DrawerRole::Child)
        });
        if let Some(link) = drawer_link {
            let group_pos = pending_drawers
                .iter()
                .position(|group| group.group.as_str() == link.group.as_str());
            let group_pos = match group_pos {
                Some(pos) => pos,
                None => {
                    pending_drawers.push(PendingExportDrawer {
                        group: link.group.clone(),
                        main: None,
                        children: Vec::new(),
                    });
                    pending_drawers.len() - 1
                }
            };
            let group = &mut pending_drawers[group_pos];
            match link.role {
                DrawerRole::Main if group.main.is_none() => {
                    group.main = Some((index, DrawerLink::clone(link)));
                    continue;
                }
                DrawerRole::Child => {
                    group.children.push((index, DrawerLink::clone(link)));
                    continue;
                }
                _ => {}
            }
        }
        let data = export_control_value(
            button,
            &placement,
            options,
            &context,
            button_keycodes(button),
            layout_scaled_at,
        )?;
        controls.push(data);
    }

    let mut drawer_data_list = Vec::with_capacity(pending_drawers.len());
    for PendingExportDrawer {
        main,
        mut children,
        ..
    } in pending_drawers
    {
        let Some((main_index, main_link)) = main else {
            // A child group without a main button is invalid; keep the buttons usable.
            for (child_index, _) in children {
                let child = &settings.custom_buttons[child_index];
                let placement = button_placement(child, mode_index);
                let label = export_button_label(child);
                let context = format!("button #{} '{}'", child_index + 1, label);
                let data = export_control_value(
                    child,
                    &placement,
                    options,
                    &context,
                    button_keycodes(child),
                    layout_scaled_at,
                )?;
                controls.push(data);
            }
            continue;
        };
        let main_button = &settings.custom_buttons[main_index];
        let main_placement = button_placement(main_button, mode_index);
        let main_label = export_button_label(main_button);
        let main_context = format!("button #{} '{}'", main_index + 1, main_label);
        // Pojav drawer main buttons never send their keycodes during gameplay.
        let properties = export_control_value(
            main_button,
            &main_placement,
            options,
            &main_context,
            [0; 4],
            layout_scaled_at,
        )?;
        let orientation = main_link.orientation;
        let (_, screen_h) = screen_size_dp(options);
        let parent_width_ratio =
            if main_placement.width_ratio.is_finite() && main_placement.width_ratio > 0.0 {
                main_placement.width_ratio
            } else {
                1.0
            };
        let parent_h_dp = main_placement.size * screen_h;
        let parent_w_dp = parent_h_dp * parent_width_ratio;

        children.sort_by_key(|(_, link)| link.index);
        let mut button_properties = Vec::with_capacity(children.len());
        for (button_index, link) in children {
            let child = &settings.custom_buttons[button_index];
            let child_placement = button_placement(child, mode_index);
            let geometry_placement = if orientation == DrawerOrientation::Free {
                child_placement
            } else {
                let offset = if link.offset[0].is_finite()
                    && link.offset[1].is_finite()
                    && (link.offset[0] != 0.0 || link.offset[1] != 0.0)
                {
                    link.offset
                } else {
                    aligned_child_offset(
                        orientation,
                        link.index,
                        parent_w_dp,
                        parent_h_dp,
                        options,
                    )
                };
                let mut aligned = child_placement;
                aligned.center = [
                    main_placement.center[0] + offset[0],
                    main_placement.center[1] + offset[1],
                ];
                aligned.size = main_placement.size;
                aligned.width_ratio = parent_width_ratio;
                aligned.height_ratio = main_placement.height_ratio;
                aligned
            };
            let child_label = export_button_label(child);
            let child_context = format!("button #{} '{}'", button_index + 1, child_label);
            let data = export_control_value(
                child,
                &geometry_placement,
                options,
                &child_context,
                button_keycodes(child),
                layout_scaled_at,
            )?;
            button_properties.push(data);
        }
        let mut drawer_map = serde_json::Map::new();
        drawer_map.insert(
            "buttonProperties".into(),
            Value::Array(button_properties),
        );
        drawer_map.insert("properties".into(), properties);
        drawer_map.insert(
            "orientation".into(),
            serde_json::to_value(pojav_orientation(orientation))
                .map_err(|e| format!("failed to serialize drawer orientation: {e}"))?,
        );
        drawer_data_list.push(Value::Object(drawer_map));
    }

    let mut joysticks = Vec::new();
    if !settings.pojav_joysticks.is_empty() {
        for joystick in &settings.pojav_joysticks {
            joysticks.push(export_joystick_value(joystick, options, layout_scaled_at)?);
        }
    } else if settings.visible(Control::Move) {
        let base = settings.placement(Control::Move);
        let style = &settings.joystick_style;
        let mut placement = base;
        placement.opacity = style.base_opacity;
        placement.button_color = style.base_color;
        placement.stroke_color = style.base_stroke_color;
        placement.stroke_size = style.base_stroke;
        placement.roundness = style.base_roundness;
        let temp = crate::touch::layout::PojavJoystick {
            placement,
            forward_lock: settings.sprint_with_joystick,
            absolute: matches!(
                style.move_area,
                JoystickMoveArea::AbsoluteFixed
            ),
            name: "Joystick".to_string(),
            screen_height_dp: 0.0,
            forward_lock_norm: 0.0,
            meta: None,
        };
        joysticks.push(export_joystick_value(&temp, options, layout_scaled_at)?);
    }

    let mut root = serde_json::Map::new();
    if let Some(meta) = &settings.pojav_layout {
        for (key, value) in &meta.extra {
            if !matches!(
                key.as_str(),
                "version"
                    | "scaledAt"
                    | "mControlDataList"
                    | "mDrawerDataList"
                    | "mJoystickDataList"
            ) {
                root.insert(key.clone(), value.clone());
            }
        }
    }
    root.insert("version".into(), Value::from(8));
    root.insert(
        "scaledAt".into(),
        serde_json::Number::from_f64(layout_scaled_at as f64)
            .map(Value::Number)
            .unwrap_or_else(|| Value::from(100)),
    );
    root.insert("mControlDataList".into(), Value::Array(controls));
    root.insert("mDrawerDataList".into(), Value::Array(drawer_data_list));
    root.insert("mJoystickDataList".into(), Value::Array(joysticks));
    Ok(Value::Object(root))
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn approx(a: f32, b: f32) {
        assert!((a - b).abs() < 1e-4, "expected {b}, got {a}");
    }

    fn import_value(value: &Value) -> ImportedPojav {
        import_layout(
            &serde_json::to_vec(value).expect("serialize test value"),
            "test.json",
            &ImportOptions::default(),
        )
        .expect("import should succeed")
    }

    #[test]
    fn detects_pojav_layouts_and_rejects_horizon_settings() {
        assert!(is_pojav_layout(&json!({"version": 8, "mControlDataList": []})));
        assert!(is_pojav_layout(&json!({"mControlDataList": []})));
        assert!(is_pojav_layout(&json!({"scaledAt": 100.0})));
        assert!(is_pojav_layout(&json!({"mJoystickDataList": []})));

        let mut horizon = json!({
            "mode": "crosshair",
            "control_style": "goy-control",
            "custom_buttons": [],
            "layouts": [],
        });
        assert!(!is_pojav_layout(&horizon));
        assert!(!is_pojav_layout(&json!([])));
        assert!(!is_pojav_layout(&json!("not an object")));
        assert!(!is_pojav_layout(&json!(null)));
        // Even if a Pojav-looking key sneaks in, Horizon markers win.
        horizon["version"] = json!(8);
        assert!(!is_pojav_layout(&horizon));
        assert!(!is_pojav_layout(&json!({"unrelated": true})));
    }

    #[test]
    fn parses_v8_with_all_control_fields_and_defaults() {
        let value = json!({
            "version": 8,
            "scaledAt": 100.0,
            "mControlDataList": [
                {
                    "dynamicX": "${screen_width} * 0.5",
                    "dynamicY": "${screen_height} * 0.5",
                    "isToggle": true,
                    "passThruEnabled": true,
                    "name": "Jump",
                    "keycodes": [32],
                    "opacity": 0.5,
                    "bgColor": 0x11223344,
                    // Java int for 0xFF00FF00 (signed representation Gson emits).
                    "strokeColor": -16711936i32,
                    "strokeWidth": 2.0,
                    "cornerRadius": 50.0,
                    "isSwipeable": true,
                    "displayInGame": true,
                    "displayInMenu": false,
                    "width": 100.0,
                    "height": 50.0
                },
                {
                    "name": "Multi",
                    "keycodes": [65, 66, 67, 68, 69],
                    "dynamicX": "0",
                    "dynamicY": "0"
                }
            ],
            "mDrawerDataList": [],
            "mJoystickDataList": []
        });

        let imported = import_value(&value);
        assert_eq!(imported.report.format_version, 8);
        assert_eq!(imported.report.mapped_buttons, 2);
        assert_eq!(imported.report.mapped_joysticks, 0);
        assert_eq!(imported.report.mapped_drawers, 0);
        assert!(imported.report.skipped.is_empty());
        let settings = &imported.settings;
        assert_eq!(settings.control_style, ControlStyle::GoyControl);
        assert_eq!(settings.mode, Mode::Crosshair);
        assert_eq!(settings.custom_buttons.len(), 2);
        // Default landscape: 2400x1080 @ density 3 -> 800x360 dp.
        assert_eq!(settings.button_visibility[Control::Move as usize], 2);
        assert!(!settings.visible(Control::Move));

        let btn = &settings.custom_buttons[0];
        assert_eq!(btn.key, "key.keyboard.space");
        assert_eq!(btn.second_key, "");
        assert_eq!(btn.third_key, "");
        assert_eq!(btn.fourth_key, "");
        assert_eq!(btn.custom_label, "Jump");
        assert!(!btn.always_visible);
        let p = btn.layouts[0];
        assert_eq!(p, btn.layouts[1]);
        assert_eq!(p, btn.layouts[2]);
        // x = 800*0.5 = 400dp, y = 360*0.5 = 180dp, 100x50dp.
        approx(p.center[0], (400.0 + 50.0) / 800.0);
        approx(p.center[1], (180.0 + 25.0) / 360.0);
        approx(p.size, 50.0 / 360.0);
        approx(p.width_ratio, 2.0);
        approx(p.height_ratio, 1.0);
        approx(p.opacity, 0.5);
        assert_eq!(p.button_color, 0x11223344);
        assert_eq!(p.stroke_color, 0xFF00FF00);
        approx(p.stroke_size, 2.0);
        // cornerRadius 50% of min(100,50)/2 = 12.5dp.
        approx(p.roundness, 12.5);
        approx(p.stroke_roundness, 12.5);
        assert!(p.passthrough);
        assert!(p.toggleable);
        assert!(p.swipeable);
        assert!(p.use_goy_style);
        assert!(p.visible_in_game);
        assert!(!p.visible_in_menu);
        assert_eq!(p.shape, 0);
        assert_eq!(p.icon_id, 0);

        let multi = &settings.custom_buttons[1];
        assert_eq!(multi.key, "key.keyboard.a");
        assert_eq!(multi.second_key, "key.keyboard.b");
        assert_eq!(multi.third_key, "key.keyboard.c");
        assert_eq!(multi.fourth_key, "key.keyboard.d");
        let mp = multi.layouts[0];
        // Defaults: opacity 1, bgColor 0x4D000000, strokeColor white,
        // strokeWidth 0, cornerRadius 0, displayInGame/Menu true, 50x50dp.
        approx(mp.opacity, 1.0);
        assert_eq!(mp.button_color, 0x4D000000);
        assert_eq!(mp.stroke_color, 0xFFFFFFFF);
        approx(mp.stroke_size, 0.0);
        approx(mp.roundness, 0.0);
        assert!(mp.visible_in_game);
        assert!(mp.visible_in_menu);
        approx(mp.size, 50.0 / 360.0);
        approx(mp.width_ratio, 1.0);
    }

    #[test]
    fn converts_legacy_v1_layout() {
        let value = json!({
            "scaledAt": 100.0,
            "mControlDataList": [
                {
                    "name": "Sneak",
                    "keycode": 87,
                    "transparency": 20,
                    "holdShift": true,
                    "holdCtrl": false,
                    "holdAlt": false,
                    "isRound": true,
                    "isToggle": true,
                    "passThruEnabled": true,
                    "width": 150,
                    "height": 150,
                    "x": 1200,
                    "y": 540
                },
                {
                    "name": "Combo",
                    "keycode": 32,
                    "transparency": 0,
                    "holdShift": true,
                    "holdCtrl": true,
                    "holdAlt": true,
                    "width": 60,
                    "height": 60,
                    "dynamicX": "${screen_width} * 0.25",
                    "dynamicY": "${screen_height} * 0.25"
                }
            ]
        });
        let imported = import_value(&value);
        assert_eq!(imported.report.format_version, 1);
        assert_eq!(imported.report.mapped_buttons, 2);
        assert!(imported
            .report
            .notes
            .iter()
            .any(|n| n.contains("legacy") && n.contains("v1")));
        let settings = &imported.settings;
        let sneak = &settings.custom_buttons[0];
        assert_eq!(sneak.key, "key.keyboard.left.shift");
        assert_eq!(sneak.second_key, "key.keyboard.w");
        assert_eq!(sneak.custom_label, "Sneak");
        let p = sneak.layouts[0];
        approx(p.opacity, 0.8);
        // 150 old px / density 3 = 50dp.
        approx(p.size, 50.0 / 360.0);
        approx(p.width_ratio, 1.0);
        // x/y fallbacks: 1200/2400 = 0.5 * screen_width; 540/1080 = 0.5 * screen_height.
        approx(p.center[0], (400.0 + 25.0) / 800.0);
        approx(p.center[1], (180.0 + 25.0) / 360.0);
        approx(p.roundness, 25.0 * 0.35);
        assert!(p.toggleable);
        assert!(p.passthrough);
        assert!(!p.swipeable);

        let combo = &settings.custom_buttons[1];
        assert_eq!(combo.key, "key.keyboard.left.shift");
        assert_eq!(combo.second_key, "key.keyboard.left.control");
        assert_eq!(combo.third_key, "key.keyboard.left.alt");
        assert_eq!(combo.fourth_key, "key.keyboard.space");
    }

    #[test]
    fn converts_legacy_v2_xy_fallback_and_stroke_percent() {
        let value = json!({
            "version": 2,
            "scaledAt": 100.0,
            "mControlDataList": [
                {
                    "name": "Attack",
                    "keycodes": [65],
                    "dynamicX": "",
                    "x": 600,
                    "y": 270,
                    "width": 80,
                    "height": 40,
                    "strokeWidth": 10
                }
            ],
            "mDrawerDataList": [],
            "mJoystickDataList": []
        });
        let imported = import_value(&value);
        assert_eq!(imported.report.format_version, 2);
        assert_eq!(imported.report.mapped_buttons, 1);
        let btn = &imported.settings.custom_buttons[0];
        assert_eq!(btn.key, "key.keyboard.a");
        let p = btn.layouts[0];
        // x = 600/2400 * 800 = 200dp; y = 270/1080 * 360 = 90dp.
        approx(p.center[0], (200.0 + 40.0) / 800.0);
        approx(p.center[1], (90.0 + 20.0) / 360.0);
        approx(p.size, 40.0 / 360.0);
        approx(p.width_ratio, 2.0);
        // percent 10 of max(240,120)px/2 = 12px -> 4dp.
        approx(p.stroke_size, 4.0);
    }

    #[test]
    fn converts_v6_v7_joystick_height_fix() {
        let value = json!({
            "version": 7,
            "scaledAt": 100.0,
            "mControlDataList": [],
            "mDrawerDataList": [],
            "mJoystickDataList": [
                {
                    "name": "Joystick",
                    "dynamicX": "${height} + ${margin}",
                    "dynamicY": "${height} + ${margin}",
                    "width": 50,
                    "height": 100,
                    "forwardLock": true,
                    "absolute": true,
                    "strokeWidth": 2,
                    "strokeColor": -1
                }
            ]
        });
        let imported = import_value(&value);
        assert_eq!(imported.report.format_version, 7);
        assert_eq!(imported.report.mapped_joysticks, 1);
        assert_eq!(imported.report.mapped_buttons, 0);
        let settings = &imported.settings;
        assert_eq!(settings.pojav_joysticks.len(), 1);
        let js = &settings.pojav_joysticks[0];
        assert!(js.forward_lock);
        assert!(js.absolute);
        assert_eq!(settings.button_visibility[Control::Move as usize], 2);
        assert!(!settings.visible(Control::Move));
        let p = js.placement;
        // ratio = 100/50 = 2, height fixed to 50dp.
        // dynamicX = 2*50 + 2 = 102dp; dynamicY = 2*50 + 2 + (2-1)*50 = 152dp.
        approx(p.center[0], (102.0 + 25.0) / 800.0);
        approx(p.center[1], (152.0 + 25.0) / 360.0);
        approx(p.size, 50.0 / 360.0);
        approx(p.width_ratio, 1.0);
        approx(p.stroke_size, 2.0);
        assert_eq!(p.button_color, 0x4D000000);
        assert_eq!(p.stroke_color, 0xFFFFFFFF);
        assert!((p.pojav.corner_percent - 0.0).abs() < 1e-4);
        assert!(js.meta.is_some());
    }

    #[test]
    fn maps_drawers_with_orientation_alignment() {
        let value = json!({
            "version": 8,
            "scaledAt": 100.0,
            "mControlDataList": [],
            "mDrawerDataList": [
                {
                    "orientation": "right",
                    "properties": {
                        "name": "Drawer",
                        "dynamicX": "100",
                        "dynamicY": "50",
                        "width": 60,
                        "height": 60,
                        "keycodes": [-3],
                        "displayInMenu": false
                    },
                    "buttonProperties": [
                        {
                            "name": "SubA",
                            "keycodes": [65],
                            "dynamicX": "0",
                            "dynamicY": "0",
                            "width": 10,
                            "height": 10
                        },
                        {
                            "name": "SubB",
                            "keycodes": [66],
                            "dynamicX": "0",
                            "dynamicY": "0",
                            "width": 10,
                            "height": 10
                        }
                    ]
                },
                {
                    "orientation": "FREE",
                    "properties": {
                        "name": "FreeDrawer",
                        "dynamicX": "0",
                        "dynamicY": "0",
                        "width": 20,
                        "height": 20
                    },
                    "buttonProperties": [
                        {
                            "name": "FreeSub",
                            "keycodes": [67],
                            "dynamicX": "400",
                            "dynamicY": "200",
                            "width": 40,
                            "height": 20
                        }
                    ]
                }
            ],
            "mJoystickDataList": []
        });
        let imported = import_value(&value);
        assert_eq!(imported.report.mapped_drawers, 2);
        assert_eq!(imported.report.mapped_buttons, 0);
        assert!(imported
            .report
            .notes
            .iter()
            .any(|n| n.to_lowercase().contains("drawer")));
        let settings = &imported.settings;
        assert_eq!(settings.custom_buttons.len(), 5);

        // Drawer main button sends no key even though properties had keycodes.
        let main = &settings.custom_buttons[0];
        assert_eq!(main.key, "key.keyboard.unknown");
        assert_eq!(main.custom_label, "Drawer");
        let main_link = main.drawer.as_ref().expect("main drawer link");
        assert_eq!(main_link.group, "drawer-0");
        assert_eq!(main_link.role, DrawerRole::Main);
        assert_eq!(main_link.orientation, DrawerOrientation::Right);
        assert_eq!(main_link.index, 0);
        assert_eq!(main_link.offset, [0.0, 0.0]);
        let mp = main.layouts[0];
        // Pojav expressions are in px: 100px / 3 = 33.333dp, 50px / 3 = 16.667dp.
        let parent_x_dp = 100.0 / 3.0;
        let parent_y_dp = 50.0 / 3.0;
        approx(mp.center[0], (parent_x_dp + 30.0) / 800.0);
        approx(mp.center[1], (parent_y_dp + 30.0) / 360.0);
        approx(mp.size, 60.0 / 360.0);
        assert!(!mp.visible_in_menu);

        // RIGHT aligned: x = parent_x + (parent_w + margin) * (i + 1), margin = 2dp.
        let sub_a = &settings.custom_buttons[1];
        assert_eq!(sub_a.key, "key.keyboard.a");
        let link_a = sub_a.drawer.as_ref().expect("child drawer link");
        assert_eq!(link_a.group, "drawer-0");
        assert_eq!(link_a.role, DrawerRole::Child);
        assert_eq!(link_a.orientation, DrawerOrientation::Right);
        assert_eq!(link_a.index, 0);
        approx(link_a.offset[0], 62.0 / 800.0);
        approx(link_a.offset[1], 0.0);
        let pa = sub_a.layouts[0];
        approx(pa.center[0], (parent_x_dp + 62.0 + 30.0) / 800.0);
        approx(
            pa.center[1],
            (parent_y_dp + 30.0) / 360.0,
        );
        // Sub buttons share parent size (60x60), not their own 10x10.
        approx(pa.size, 60.0 / 360.0);
        approx(pa.width_ratio, 1.0);
        assert!(!pa.visible_in_menu, "children follow drawer visibility");

        let sub_b = &settings.custom_buttons[2];
        assert_eq!(sub_b.key, "key.keyboard.b");
        let link_b = sub_b.drawer.as_ref().expect("child drawer link");
        assert_eq!(link_b.role, DrawerRole::Child);
        assert_eq!(link_b.index, 1);
        approx(link_b.offset[0], 2.0 * 62.0 / 800.0);
        approx(link_b.offset[1], 0.0);
        let pb = sub_b.layouts[0];
        approx(pb.center[0], (parent_x_dp + 62.0 * 2.0 + 30.0) / 800.0);
        approx(
            pb.center[1],
            (parent_y_dp + 30.0) / 360.0,
        );

        // FREE drawer: the main button is tagged as its group's main button.
        let free_main = &settings.custom_buttons[3];
        let free_main_link = free_main.drawer.as_ref().expect("free main link");
        assert_eq!(free_main_link.group, "drawer-1");
        assert_eq!(free_main_link.role, DrawerRole::Main);
        assert_eq!(free_main_link.orientation, DrawerOrientation::Free);
        assert_eq!(free_main_link.index, 0);
        assert_eq!(free_main_link.offset, [0.0, 0.0]);

        // FREE sub-button keeps its own dynamic position and size.
        let free_sub = &settings.custom_buttons[4];
        assert_eq!(free_sub.key, "key.keyboard.c");
        let free_sub_link = free_sub.drawer.as_ref().expect("free child link");
        assert_eq!(free_sub_link.group, "drawer-1");
        assert_eq!(free_sub_link.role, DrawerRole::Child);
        assert_eq!(free_sub_link.orientation, DrawerOrientation::Free);
        assert_eq!(free_sub_link.index, 0);
        assert_eq!(free_sub_link.offset, [0.0, 0.0]);
        let pf = free_sub.layouts[0];
        // 400px / 3 = 133.333dp, 200px / 3 = 66.667dp.
        approx(pf.center[0], (400.0 / 3.0 + 20.0) / 800.0);
        approx(pf.center[1], (200.0 / 3.0 + 10.0) / 360.0);
        approx(pf.size, 20.0 / 360.0);
        approx(pf.width_ratio, 2.0);
    }

    #[test]
    fn dynamic_expressions_use_pixel_semantics() {
        let options = ImportOptions::default();
        let mut control = ControlData {
            width: 80.0,
            height: 50.0,
            dynamic_x: "100".into(),
            dynamic_y: "50".into(),
            ..ControlData::default()
        };
        let g = evaluate_geometry(&control, 1.0, &options).unwrap();
        approx(g[0], 100.0 / 3.0);
        approx(g[1], 50.0 / 3.0);
        approx(g[2], 80.0);
        approx(g[3], 50.0);

        control.dynamic_x = "${width} + 10".into();
        control.dynamic_y = "${bottom} - ${margin}".into();
        let g = evaluate_geometry(&control, 1.0, &options).unwrap();
        // width = 80dp -> 240px; + 10px = 250px -> 83.333dp.
        approx(g[0], (80.0 * 3.0 + 10.0) / 3.0);
        // bottom = 1080 - 150 = 930px; margin = (int) (2 * 3) = 6px.
        approx(g[1], (1080.0 - 50.0 * 3.0 - 6.0) / 3.0);

        control.dynamic_x = "dp(30)".into();
        control.dynamic_y = "px(10)".into();
        let g = evaluate_geometry(&control, 1.0, &options).unwrap();
        // dp(x) = x / density, px(x) = x * density; the result is in px.
        approx(g[0], 10.0 / 3.0);
        approx(g[1], 10.0);

        // scaledAt 150 with preferred_scale 100 scales 60x60dp to 40x40dp.
        let scaled = ControlData {
            width: 60.0,
            height: 60.0,
            dynamic_x: "${width} + 10".into(),
            dynamic_y: "${right} + ${bottom}".into(),
            ..ControlData::default()
        };
        let g = evaluate_geometry(&scaled, 100.0 / 150.0, &options).unwrap();
        approx(g[2], 40.0);
        approx(g[3], 40.0);
        // width = 40dp -> 120px; + 10px = 130px -> 43.333dp.
        approx(g[0], (40.0 * 3.0 + 10.0) / 3.0);
        // right = 2400 - 120 = 2280px, bottom = 1080 - 120 = 960px.
        approx(g[1], (2280.0 + 960.0) / 3.0);
    }

    #[test]
    fn maps_spec_worked_example_to_exact_placement() {
        let value = json!({
            "version": 8,
            "scaledAt": 100.0,
            "mControlDataList": [
                {
                    "dynamicX": "0.5 * ${screen_width}",
                    "dynamicY": "${bottom} - ${margin}",
                    "isToggle": false,
                    "passThruEnabled": true,
                    "name": "Jump",
                    "keycodes": [32, 0, 0, 0],
                    "opacity": 0.65,
                    "bgColor": 1291845632i64,
                    "strokeColor": -1,
                    "strokeWidth": 2.0,
                    "cornerRadius": 35.0,
                    "isSwipeable": false,
                    "displayInGame": true,
                    "displayInMenu": false,
                    "width": 80.0,
                    "height": 50.0
                }
            ],
            "mDrawerDataList": [],
            "mJoystickDataList": []
        });
        let imported = import_value(&value);
        assert_eq!(imported.report.mapped_buttons, 1);
        let p = imported.settings.custom_buttons[0].layouts[0];
        approx(p.center[0], 0.55);
        approx(p.center[1], 0.925);
        approx(p.size, 50.0 / 360.0);
        approx(p.width_ratio, 1.6);
        approx(p.height_ratio, 1.0);
        approx(p.roundness, 8.75);
        approx(p.stroke_size, 2.0);
        let rect = p.rect(2400.0 / 1080.0);
        approx(rect[2] * 2400.0, 240.0);
        approx(rect[3] * 1080.0, 150.0);
    }

    #[test]
    fn round_trips_drawer_hierarchy_and_orientation() {
        let options = ImportOptions::default();
        let (screen_w, screen_h) = screen_size_dp(&options);
        let mut settings = Settings::default_goycontrol();
        settings.button_visibility[Control::Move as usize] = 2;
        settings.custom_buttons.clear();

        let mut main_p = Placement::new(0.35, 0.45, 0.12);
        main_p.width_ratio = 1.25;
        main_p.opacity = 0.8;
        main_p.button_color = 0x80112233;
        main_p.stroke_color = 0xFF00FF00;
        main_p.stroke_size = 1.5;
        main_p.roundness = 8.0;
        main_p.stroke_roundness = 8.0;
        main_p.visible_in_game = true;
        main_p.visible_in_menu = false;
        let parent_w_dp = main_p.size * screen_h * main_p.width_ratio;
        let step = (parent_w_dp + options.margin_dp) / screen_w;

        let mut child0_p = Placement::new(0.35 + step, 0.45, 0.11);
        child0_p.button_color = 0x80223344;
        let mut child1_p = Placement::new(0.35 + step * 2.0, 0.45, 0.11);
        child1_p.width_ratio = 1.5;

        let mut free_main_p = Placement::new(0.6, 0.25, 0.10);
        free_main_p.width_ratio = 1.0;
        let mut free_child_p = Placement::new(0.2, 0.75, 0.08);
        free_child_p.width_ratio = 2.0;

        settings.custom_buttons.push(CustomButton {
            key: "key.keyboard.unknown".into(),
            second_key: String::new(),
            third_key: String::new(),
            fourth_key: String::new(),
            custom_label: "Drawer".into(),
            always_visible: false,
            layouts: [main_p; 3],
            drawer: Some(DrawerLink {
                group: "drawer-0".into(),
                role: DrawerRole::Main,
                orientation: DrawerOrientation::Right,
                index: 0,
                offset: [0.0, 0.0],
            }),
            pojav: None,
        });
        settings.custom_buttons.push(CustomButton {
            key: "key.keyboard.a".into(),
            second_key: "key.mouse.left".into(),
            third_key: String::new(),
            fourth_key: String::new(),
            custom_label: "SubA".into(),
            always_visible: false,
            layouts: [child0_p; 3],
            drawer: Some(DrawerLink {
                group: "drawer-0".into(),
                role: DrawerRole::Child,
                orientation: DrawerOrientation::Right,
                index: 0,
                offset: [step, 0.0],
            }),
            pojav: None,
        });
        settings.custom_buttons.push(CustomButton {
            key: "key.keyboard.b".into(),
            second_key: String::new(),
            third_key: String::new(),
            fourth_key: String::new(),
            custom_label: "SubB".into(),
            always_visible: false,
            layouts: [child1_p; 3],
            drawer: Some(DrawerLink {
                group: "drawer-0".into(),
                role: DrawerRole::Child,
                orientation: DrawerOrientation::Right,
                index: 1,
                offset: [step * 2.0, 0.0],
            }),
            pojav: None,
        });
        settings.custom_buttons.push(CustomButton {
            key: "key.keyboard.unknown".into(),
            second_key: String::new(),
            third_key: String::new(),
            fourth_key: String::new(),
            custom_label: "FreeDrawer".into(),
            always_visible: false,
            layouts: [free_main_p; 3],
            drawer: Some(DrawerLink {
                group: "drawer-1".into(),
                role: DrawerRole::Main,
                orientation: DrawerOrientation::Free,
                index: 0,
                offset: [0.0, 0.0],
            }),
            pojav: None,
        });
        settings.custom_buttons.push(CustomButton {
            key: "key.keyboard.c".into(),
            second_key: String::new(),
            third_key: String::new(),
            fourth_key: String::new(),
            custom_label: "FreeSub".into(),
            always_visible: false,
            layouts: [free_child_p; 3],
            drawer: Some(DrawerLink {
                group: "drawer-1".into(),
                role: DrawerRole::Child,
                orientation: DrawerOrientation::Free,
                index: 0,
                offset: [0.0, 0.0],
            }),
            pojav: None,
        });
        let plain_p = Placement::new(0.8, 0.8, 0.1);
        settings.custom_buttons.push(CustomButton {
            key: "key.keyboard.f".into(),
            second_key: String::new(),
            third_key: String::new(),
            fourth_key: String::new(),
            custom_label: "Plain".into(),
            always_visible: false,
            layouts: [plain_p; 3],
            drawer: None,
            pojav: None,
        });

        let exported = export_layout(&settings, &options).expect("export drawers");
        let controls = exported["mControlDataList"].as_array().unwrap();
        assert_eq!(controls.len(), 1);
        assert_eq!(controls[0]["name"], json!("Plain"));
        let drawers = exported["mDrawerDataList"].as_array().unwrap();
        assert_eq!(drawers.len(), 2);

        let right = &drawers[0];
        assert_eq!(right["orientation"], json!("RIGHT"));
        assert_eq!(right["properties"]["name"], json!("Drawer"));
        assert_eq!(right["properties"]["keycodes"], json!([0, 0, 0, 0]));
        let props = right["buttonProperties"].as_array().unwrap();
        assert_eq!(props.len(), 2);
        assert_eq!(props[0]["name"], json!("SubA"));
        assert_eq!(props[0]["keycodes"], json!([65, -3, 0, 0]));
        assert_eq!(props[1]["name"], json!("SubB"));
        approx(
            props[0]["width"].as_f64().unwrap() as f32,
            right["properties"]["width"].as_f64().unwrap() as f32,
        );
        approx(
            props[0]["height"].as_f64().unwrap() as f32,
            right["properties"]["height"].as_f64().unwrap() as f32,
        );

        let free = &drawers[1];
        assert_eq!(free["orientation"], json!("FREE"));
        assert_eq!(free["buttonProperties"][0]["name"], json!("FreeSub"));
        approx(
            free["buttonProperties"][0]["width"].as_f64().unwrap() as f32,
            0.08 * screen_h * 2.0,
        );
        approx(
            free["properties"]["width"].as_f64().unwrap() as f32,
            0.10 * screen_h,
        );

        let bytes = serde_json::to_vec(&exported).expect("serialize exported");
        let imported = import_layout(&bytes, "drawers.json", &options).expect("import drawers");
        assert_eq!(imported.report.mapped_drawers, 2);
        assert_eq!(imported.report.mapped_buttons, 1);
        let buttons = &imported.settings.custom_buttons;
        assert_eq!(buttons.len(), 6);
        let find_index = |label: &str| {
            buttons
                .iter()
                .position(|button| button.custom_label == label)
                .unwrap_or_else(|| panic!("missing button '{label}'"))
        };

        let rt_main = &buttons[find_index("Drawer")];
        assert_eq!(rt_main.key, "key.keyboard.unknown");
        let rt_main_link = rt_main.drawer.as_ref().expect("roundtrip main link");
        assert_eq!(rt_main_link.group, "drawer-0");
        assert_eq!(rt_main_link.role, DrawerRole::Main);
        assert_eq!(rt_main_link.orientation, DrawerOrientation::Right);
        approx(rt_main.layouts[0].center[0], main_p.center[0]);
        approx(rt_main.layouts[0].center[1], main_p.center[1]);
        approx(rt_main.layouts[0].size, main_p.size);
        approx(rt_main.layouts[0].width_ratio, main_p.width_ratio);
        approx(rt_main.layouts[0].opacity, main_p.opacity);

        let rt_a = &buttons[find_index("SubA")];
        assert_eq!(rt_a.key, "key.keyboard.a");
        assert_eq!(rt_a.second_key, "key.mouse.left");
        let rt_a_link = rt_a.drawer.as_ref().expect("roundtrip child link");
        assert_eq!(rt_a_link.group, "drawer-0");
        assert_eq!(rt_a_link.role, DrawerRole::Child);
        assert_eq!(rt_a_link.orientation, DrawerOrientation::Right);
        assert_eq!(rt_a_link.index, 0);
        approx(rt_a_link.offset[0], step);
        approx(rt_a_link.offset[1], 0.0);
        approx(rt_a.layouts[0].center[0], main_p.center[0] + step);
        approx(rt_a.layouts[0].center[1], main_p.center[1]);
        approx(rt_a.layouts[0].size, main_p.size);
        approx(rt_a.layouts[0].width_ratio, main_p.width_ratio);
        assert_eq!(rt_a.layouts[0].button_color, 0x80223344);

        let rt_b = &buttons[find_index("SubB")];
        assert_eq!(rt_b.key, "key.keyboard.b");
        let rt_b_link = rt_b.drawer.as_ref().expect("roundtrip child link");
        assert_eq!(rt_b_link.role, DrawerRole::Child);
        assert_eq!(rt_b_link.index, 1);
        approx(rt_b_link.offset[0], step * 2.0);
        approx(rt_b.layouts[0].center[0], main_p.center[0] + step * 2.0);

        let rt_free_main = &buttons[find_index("FreeDrawer")];
        let rt_free_main_link = rt_free_main.drawer.as_ref().expect("free main link");
        assert_eq!(rt_free_main_link.group, "drawer-1");
        assert_eq!(rt_free_main_link.role, DrawerRole::Main);
        assert_eq!(rt_free_main_link.orientation, DrawerOrientation::Free);
        let rt_free_sub = &buttons[find_index("FreeSub")];
        assert_eq!(rt_free_sub.key, "key.keyboard.c");
        let rt_free_link = rt_free_sub.drawer.as_ref().expect("free child link");
        assert_eq!(rt_free_link.group, "drawer-1");
        assert_eq!(rt_free_link.role, DrawerRole::Child);
        assert_eq!(rt_free_link.orientation, DrawerOrientation::Free);
        approx(rt_free_sub.layouts[0].center[0], free_child_p.center[0]);
        approx(rt_free_sub.layouts[0].center[1], free_child_p.center[1]);
        approx(rt_free_sub.layouts[0].size, free_child_p.size);
        approx(rt_free_sub.layouts[0].width_ratio, free_child_p.width_ratio);

        let rt_plain = &buttons[find_index("Plain")];
        assert!(rt_plain.drawer.is_none());
    }

    #[test]
    fn maps_special_keys_and_unknown_tokens() {
        let value = json!({
            "version": 8,
            "scaledAt": 100.0,
            "mControlDataList": [
                {"name": "Keyboard", "keycodes": [-1], "dynamicX": "0", "dynamicY": "0"},
                {"name": "Toggle", "keycodes": [-2], "dynamicX": "0", "dynamicY": "0"},
                {"name": "Mouse", "keycodes": [-3, -6, -7], "dynamicX": "0", "dynamicY": "0"},
                {"name": "Menu", "keycodes": [-9], "dynamicX": "0", "dynamicY": "0"},
                {"name": "Unbound", "keycodes": [0], "dynamicX": "0", "dynamicY": "0"}
            ],
            "mDrawerDataList": [],
            "mJoystickDataList": []
        });
        let imported = import_value(&value);
        assert_eq!(imported.report.mapped_buttons, 5);
        let buttons = &imported.settings.custom_buttons;
        assert_eq!(buttons[0].key, keys::KEYBOARD_TOKEN);
        assert_eq!(buttons[1].key, keys::TOGGLE_CONTROLS_TOKEN);
        assert_eq!(buttons[2].key, "key.mouse.left");
        assert_eq!(buttons[2].second_key, "key.mouse.middle");
        assert_eq!(buttons[2].third_key, "mouse.scroll.up");
        assert_eq!(buttons[2].fourth_key, "");
        assert_eq!(buttons[3].key, keys::APP_MENU_TOKEN);
        assert_eq!(buttons[4].key, "key.keyboard.unknown");
        assert_eq!(buttons[4].second_key, "");
    }

    #[test]
    fn round_trips_export_and_import() {
        let mut settings = Settings::default_goycontrol();
        settings.button_visibility[Control::Move as usize] = 2;
        settings.custom_buttons.clear();
        let mut placement = Placement::new(0.7, 0.8, 0.15);
        placement.width_ratio = 1.5;
        placement.opacity = 0.75;
        placement.passthrough = true;
        placement.toggleable = true;
        placement.swipeable = true;
        placement.use_goy_style = true;
        placement.button_color = 0x80FF0000;
        placement.stroke_color = 0xFF00FF00;
        placement.stroke_size = 2.5;
        placement.roundness = 12.0;
        placement.stroke_roundness = 12.0;
        placement.visible_in_game = true;
        placement.visible_in_menu = true;
        settings.custom_buttons.push(CustomButton {
            key: "key.keyboard.space".into(),
            second_key: "key.mouse.left".into(),
            third_key: String::new(),
            fourth_key: String::new(),
            custom_label: "Jump".into(),
            always_visible: false,
            layouts: [placement; 3],
            drawer: None,
            pojav: None,
        });

        let options = ImportOptions::default();
        let exported = export_layout(&settings, &options).expect("export should succeed");
        assert_eq!(exported["version"], json!(8));
        approx(exported["scaledAt"].as_f64().unwrap() as f32, 100.0);
        assert_eq!(exported["mControlDataList"].as_array().unwrap().len(), 1);
        assert_eq!(exported["mDrawerDataList"].as_array().unwrap().len(), 0);
        assert_eq!(exported["mJoystickDataList"].as_array().unwrap().len(), 0);
        let exported_btn = &exported["mControlDataList"][0];
        assert_eq!(exported_btn["name"], json!("Jump"));
        assert_eq!(
            exported_btn["keycodes"],
            json!([32, -3, 0, 0])
        );

        let bytes = serde_json::to_vec(&exported).expect("serialize exported");
        let imported = import_layout(&bytes, "roundtrip.json", &options)
            .expect("roundtrip import should succeed");
        assert_eq!(imported.report.format_version, 8);
        assert_eq!(imported.report.mapped_buttons, 1);
        assert_eq!(imported.report.mapped_joysticks, 0);
        let buttons = &imported.settings.custom_buttons;
        assert_eq!(buttons.len(), 1);
        let button = &buttons[0];
        assert_eq!(button.key, "key.keyboard.space");
        assert_eq!(button.second_key, "key.mouse.left");
        assert_eq!(button.third_key, "");
        assert_eq!(button.fourth_key, "");
        assert_eq!(button.custom_label, "Jump");
        assert!(!button.always_visible);
        let p = button.layouts[0];
        approx(p.center[0], 0.7);
        approx(p.center[1], 0.8);
        approx(p.size, 0.15);
        approx(p.width_ratio, 1.5);
        approx(p.height_ratio, 1.0);
        approx(p.opacity, 0.75);
        approx(p.stroke_size, 2.5);
        approx(p.roundness, 12.0);
        assert_eq!(p.button_color, 0x80FF0000);
        assert_eq!(p.stroke_color, 0xFF00FF00);
        assert!(p.passthrough);
        assert!(p.toggleable);
        assert!(p.swipeable);
        assert!(p.use_goy_style);
        assert!(p.visible_in_game);
        assert!(p.visible_in_menu);
    }

    #[test]
    fn round_trips_visible_move_joystick() {
        let mut settings = Settings::default_goycontrol();
        settings.button_visibility[Control::Move as usize] = 1;
        settings.custom_buttons.clear();
        settings.sprint_with_joystick = true;
        settings.joystick_style.move_area = JoystickMoveArea::AbsoluteFixed;
        settings.joystick_style.base_color = 0x80112233;
        settings.joystick_style.base_opacity = 0.6;
        settings.joystick_style.base_stroke_color = 0xFF445566;
        settings.joystick_style.base_stroke = 3.0;
        settings.joystick_style.base_roundness = 25.0;
        let mut p = Placement::new(0.2, 0.7, 0.25);
        p.visible_in_game = true;
        p.visible_in_menu = false;
        for mode in 0..3 {
            settings.layouts[mode][Control::Move as usize] = p;
        }

        let options = ImportOptions::default();
        let exported = export_layout(&settings, &options).expect("export should succeed");
        assert_eq!(exported["mJoystickDataList"].as_array().unwrap().len(), 1);
        let exported_joystick = &exported["mJoystickDataList"][0];
        assert_eq!(exported_joystick["forwardLock"], json!(true));
        assert_eq!(exported_joystick["absolute"], json!(true));

        let bytes = serde_json::to_vec(&exported).expect("serialize exported");
        let imported = import_layout(&bytes, "joystick.json", &options)
            .expect("import should succeed");
        assert_eq!(imported.report.mapped_joysticks, 1);
        assert_eq!(imported.report.mapped_buttons, 0);
        let s = &imported.settings;
        assert_eq!(s.pojav_joysticks.len(), 1);
        let js = &s.pojav_joysticks[0];
        assert!(js.forward_lock);
        assert!(js.absolute);
        let mp = js.placement;
        approx(mp.center[0], 0.2);
        approx(mp.center[1], 0.7);
        approx(mp.size, 0.25);
        approx(mp.opacity, 0.6);
        assert_eq!(mp.button_color, 0x80112233);
        assert_eq!(mp.stroke_color, 0xFF445566);
        approx(mp.stroke_size, 3.0);
        approx(mp.roundness, 25.0);
        assert!(mp.visible_in_game);
        assert!(!mp.visible_in_menu);
        assert_eq!(s.button_visibility[Control::Move as usize], 2);
    }

    #[test]
    fn rejects_invalid_json_and_unsupported_shapes() {
        let options = ImportOptions::default();
        assert!(import_layout(b"{", "bad.json", &options).is_err());
        assert!(import_layout(b"[]", "array.json", &options).is_err());
        assert!(import_layout(b"\"text\"", "text.json", &options).is_err());
        assert!(import_layout(b"{\"custom_buttons\":[]}", "horizon.json", &options).is_err());
        assert!(import_layout(
            br#"{"version": 99, "mControlDataList": []}"#,
            "future.json",
            &options
        )
        .is_err());
        assert!(import_layout(
            br#"{"version": 2}"#,
            "missing.json",
            &options
        )
        .is_err());
        assert!(import_layout(b"{\"mControlDataList\": 5}", "badlist.json", &options).is_err());
    }

    #[test]
    fn sanitizes_zero_sized_and_infinite_controls_with_report() {
        let value = json!({
            "version": 8,
            "scaledAt": 100.0,
            "mControlDataList": [
                {
                    "name": "Zero",
                    "dynamicX": "0",
                    "dynamicY": "0",
                    "width": 0,
                    "height": 50
                },
                {
                    "name": "Infinite",
                    "dynamicX": "Infinity * ${screen_width}",
                    "dynamicY": "0",
                    "width": 50,
                    "height": 50
                },
                {
                    "name": "Good",
                    "keycodes": [87],
                    "dynamicX": "0",
                    "dynamicY": "0",
                    "width": 50,
                    "height": 50
                }
            ],
            "mDrawerDataList": [],
            "mJoystickDataList": []
        });
        let imported = import_value(&value);
        assert_eq!(imported.report.mapped_buttons, 1);
        assert_eq!(imported.report.skipped.len(), 2);
        assert_eq!(imported.settings.custom_buttons.len(), 1);
        assert_eq!(imported.settings.custom_buttons[0].key, "key.keyboard.w");
    }

    #[test]
    fn keeps_all_joysticks() {
        let value = json!({
            "version": 8,
            "scaledAt": 100.0,
            "mControlDataList": [],
            "mDrawerDataList": [],
            "mJoystickDataList": [
                {"name": "Main", "dynamicX": "0", "dynamicY": "0", "width": 50, "height": 50},
                {"name": "Second", "dynamicX": "100", "dynamicY": "100", "width": 70, "height": 70,
                 "forwardLock": true, "absolute": true}
            ]
        });
        let imported = import_value(&value);
        assert_eq!(imported.report.mapped_joysticks, 2);
        assert!(imported.report.skipped.is_empty());
        assert_eq!(imported.settings.pojav_joysticks.len(), 2);
        assert_eq!(imported.settings.pojav_joysticks[0].name, "Main");
        assert_eq!(imported.settings.pojav_joysticks[1].name, "Second");
        assert!(imported.settings.pojav_joysticks[1].forward_lock);
        assert!(imported.settings.pojav_joysticks[1].absolute);
    }
    #[test]
    fn imports_more_than_32_buttons_with_exact_pojav_colors_and_survives_sanitize() {
        let mut controls = Vec::new();
        for i in 0..60 {
            let label = if i % 3 == 0 {
                format!("BTN {i}\nLINE")
            } else {
                format!("B{i}")
            };
            controls.push(json!({
                "name": label,
                "dynamicX": if i == 0 {
                    "-200".to_string()
                } else {
                    format!("px({}) / 110 * ${{preferred_scale}}", 100 + i * 10)
                },
                "dynamicY": format!("px({}) / 110 * ${{preferred_scale}}", 80 + (i % 5) * 20),
                "width": 60.0,
                "height": 45.0,
                "keycodes": [87, 0, 68, 0],
                "opacity": 0.6,
                "bgColor": 184549376i64,
                "strokeColor": -1,
                "strokeWidth": 0.5,
                "cornerRadius": 30.0,
                "isToggle": i % 7 == 0,
                "isSwipeable": i % 5 == 0,
                "passThruEnabled": i % 11 == 0,
                "displayInGame": i != 59,
                "displayInMenu": true,
                "unknownField": {"n": i}
            }));
        }
        let value = json!({
            "version": 8,
            "scaledAt": 110,
            "mControlInfoDataList": [{"index": 1, "name": "extra"}],
            "mControlDataList": controls,
            "mDrawerDataList": [],
            "mJoystickDataList": [
                {
                    "name": "Stick",
                    "dynamicX": "5",
                    "dynamicY": "10",
                    "width": 80,
                    "height": 80,
                    "forwardLock": true,
                    "absolute": false,
                    "strokeWidth": 1.0,
                    "strokeColor": -1,
                    "bgColor": 167772160i64,
                    "joystickExtra": 7
                }
            ]
        });
        let imported = import_value(&value);
        assert_eq!(imported.report.mapped_buttons, 60);
        assert_eq!(imported.report.mapped_joysticks, 1);
        assert_eq!(imported.settings.custom_buttons.len(), 60);
        let first = &imported.settings.custom_buttons[0];
        assert_eq!(first.custom_label, "BTN 0\nLINE");
        assert!(first.layouts[0].center[0] < 0.0);
        let p = first.layouts[0];
        assert!(p.pojav.enabled);
        approx(p.opacity, 0.6);
        approx(p.stroke_size, 0.5);
        approx(p.roundness, (45.0 * 100.0 / 110.0) * 0.5 * 0.3);
        assert_eq!(p.button_color, 184549376);
        assert_eq!(p.stroke_color, 0xFFFF_FFFF);
        assert!(p.visible_in_game);
        assert!(imported.settings.custom_buttons[59].layouts[0].visible_in_game == false);
        assert!(imported.settings.pojav_joysticks[0].forward_lock);
        assert_eq!(imported.settings.pojav_joysticks[0].placement.button_color, 167772160);

        // Metadata must survive serialization/sanitize used by presets and export.
        let mut settings = imported.settings;
        settings.sanitize();
        let bytes = serde_json::to_vec(&settings).expect("serialize settings");
        let mut loaded: Settings = serde_json::from_slice(&bytes).expect("deserialize settings");
        loaded.sanitize();
        assert_eq!(loaded.custom_buttons.len(), 60);
        assert!(loaded.custom_buttons[0].pojav.is_some());
        assert_eq!(loaded.pojav_joysticks.len(), 1);
        assert!(loaded.pojav_layout.is_some());
        let exported = export_layout(&loaded, &ImportOptions::default()).expect("export");
        let arr = exported["mControlDataList"].as_array().unwrap();
        assert_eq!(arr.len(), 60);
        assert_eq!(arr[0], value["mControlDataList"][0]);
        assert_eq!(arr[59], value["mControlDataList"][59]);
        assert_eq!(exported["mControlInfoDataList"], value["mControlInfoDataList"]);
        approx(exported["scaledAt"].as_f64().unwrap() as f32, 110.0);
        let exported_js = &exported["mJoystickDataList"][0];
        assert_eq!(exported_js, &value["mJoystickDataList"][0]);
    }

    #[test]
    fn edited_pojav_button_rewrites_only_changed_raw_fields() {
        let value = json!({
            "version": 8,
            "scaledAt": 110,
            "mControlInfoDataList": [1, 2, 3],
            "mControlDataList": [
                {
                    "name": "Old",
                    "dynamicX": "px(100) / 110 * ${preferred_scale}",
                    "dynamicY": "px(50) / 110 * ${preferred_scale}",
                    "width": 60.0,
                    "height": 45.0,
                    "keycodes": [87, 0, 68, 0],
                    "opacity": 0.6,
                    "bgColor": 184549376i64,
                    "strokeColor": -1,
                    "strokeWidth": 0.5,
                    "cornerRadius": 30.0,
                    "isToggle": false,
                    "isSwipeable": false,
                    "passThruEnabled": false,
                    "displayInGame": true,
                    "displayInMenu": true,
                    "extra": "keep"
                },
                {
                    "name": "Untouched",
                    "dynamicX": "10",
                    "dynamicY": "20",
                    "width": 50.0,
                    "height": 50.0,
                    "keycodes": [32, 0, 0, 0],
                    "bgColor": 150994944i64,
                    "strokeColor": -1,
                    "strokeWidth": 0.5,
                    "cornerRadius": 50.0
                }
            ],
            "mDrawerDataList": [],
            "mJoystickDataList": []
        });
        let imported = import_value(&value);
        let mut settings = imported.settings;
        let mode_idx = settings.mode.index();
        let btn = &mut settings.custom_buttons[0];
        btn.custom_label = "New".into();
        let p = &mut btn.layouts[mode_idx];
        p.button_color = 0xFF112233;
        p.center[0] += 0.1;
        p.size *= 1.2;
        let exported = export_layout(&settings, &ImportOptions::default()).expect("export");
        approx(exported["scaledAt"].as_f64().unwrap() as f32, 110.0);
        assert_eq!(exported["mControlInfoDataList"], json!([1, 2, 3]));
        let changed = &exported["mControlDataList"][0];
        assert_eq!(changed["name"], json!("New"));
        assert_eq!(changed["bgColor"], json!(0xFF112233u32 as i32));
        assert_eq!(changed["extra"], json!("keep"));
        assert_eq!(changed["strokeColor"], json!(-1));
        assert_eq!(changed["strokeWidth"], json!(0.5));
        assert_eq!(changed["cornerRadius"], json!(30.0));
        assert_eq!(changed["keycodes"], json!([87, 0, 68, 0]));
        assert_ne!(changed["dynamicX"], value["mControlDataList"][0]["dynamicX"]);
        assert_ne!(changed["dynamicY"], value["mControlDataList"][0]["dynamicY"]);
        approx(changed["width"].as_f64().unwrap() as f32, 60.0 * 1.2);
        approx(changed["height"].as_f64().unwrap() as f32, 45.0 * 1.2);
        assert_eq!(
            exported["mControlDataList"][1],
            value["mControlDataList"][1]
        );
    }

    #[test]
    fn joystick_only_layout_survives_disk_reload_without_default_buttons() {
        let value = json!({
            "version": 8,
            "scaledAt": 100,
            "mControlDataList": [],
            "mDrawerDataList": [],
            "mJoystickDataList": [
                {"name": "Move", "dynamicX": "10", "dynamicY": "20", "width": 100, "height": 100,
                 "forwardLock": true, "absolute": true}
            ]
        });
        let imported = import_value(&value);
        assert_eq!(imported.report.mapped_joysticks, 1);
        let path = std::env::temp_dir().join(format!(
            "galaxy-pojav-load-test-{}.json",
            std::process::id()
        ));
        imported.settings.save_to(&path).expect("save imported settings");
        let loaded = Settings::load_from(&path);
        let _ = std::fs::remove_file(&path);
        assert!(loaded.custom_buttons.is_empty());
        assert_eq!(loaded.pojav_joysticks.len(), 1);
        assert!(loaded.pojav_layout.is_some());
        assert!(loaded.pojav_joysticks[0].forward_lock);
        assert!(loaded.pojav_joysticks[0].absolute);
        let exported = export_layout(&loaded, &ImportOptions::default()).expect("export");
        assert_eq!(exported["mControlDataList"], json!([]));
        assert_eq!(exported["mJoystickDataList"][0], value["mJoystickDataList"][0]);
    }

}
