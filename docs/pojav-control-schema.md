# PojavControl Layout Schema & Horizon Compatibility Specification

Read-only reference for PojavLauncher's `PojavControl` control-layout format (v8 plus legacy v1–v7), the exact runtime semantics needed to reproduce it, and the mapping into Horizon's touch engine (`Galaxy Touch`/`GoyControl` custom buttons and the `Move` joystick).

Sources used:
- **Pojav**: `/tmp/pojav-src` (paths below are relative to that root).
- **Horizon**: `/home/anjay/l/Horizon-Android` (paths below are relative to that root).

Horizon currently contains an in-progress implementation under `crates/horizon-client-render/src/touch/pojav.rs`, `touch/pojav/expr.rs`, and `touch/pojav/keys.rs`, wired through `crates/horizon-client-render/src/touch.rs:36` and `touch/layout.rs:1526-1649`. This document specifies the full Pojav behavior first, then records where the current Horizon implementation matches, differs, or still needs work.

---

## 0. Conventions, units, coordinates

| Concept | Pojav | Horizon |
|---|---|---|
| Position | Android view top-left `(x, y)` in **px**, produced by `dynamicX`/`dynamicY` | `Placement.center` = normalized **center** `[x, y]` in `0..1`, relative to viewport width/height |
| Size | `width`/`height` fields stored in **dp** (private fields serialized by Gson); getters return **px** (`dp * density`) | `Placement.size` = **height fraction** of surface height; `width = size * width_ratio / aspect` in normalized width units (`layout.rs:366-379`) |
| Density | `Tools.currentDisplayMetrics.density` (`Tools.java:670-677`) | Supplied at import as `ImportOptions.density` (default `3.0`, `pojav.rs:36-60`) |
| Coordinate origin | Top-left, y down | Normalized top-left, y down |
| Colors | Java signed 32-bit ARGB `int` (e.g. `0xFFFFFFFF` serializes as `-1`) | `u32` ARGB `0xAARRGGBB` (`Placement.button_color`, `stroke_color`, …; `layout.rs:311-328`) |
| Visibility alpha | View alpha `opacity` 0..1 multiplied over ARGB color alpha | `color::with_alpha(argb, alpha)` multiplies existing ARGB alpha (`ui_theme.rs:65`, `touch.rs:1902-1905`) |

A layout is authored for a landscape viewport. Pojav has no stored viewport size; positions are functions of the current physical screen and scaled button size. Horizon import therefore needs explicit `ImportOptions { width_px, height_px, density, preferred_scale, margin_dp }` (`pojav.rs:36-60`).

---

## 1. PojavControl v8 JSON Schema (1:1)

### 1.1 Top level: `CustomControls`

Gson-serialized model (`CustomControls.java:10-28,64-69`). No `@SerializedName`; JSON names are the literal Java field names.

| JSON key | Java type | Default when omitted (Gson) | Meaning |
|---|---|---|---|
| `version` | `int` | Java `0` on raw Gson; model initializer is `-1` only when constructed normally (`CustomControls.java:12`). Absence of `version` is how v1 is detected; `save()` always writes `8` (`CustomControls.java:64-69`). | Schema version |
| `scaledAt` | `float` | `0.0` on raw Gson; constructor sets `100f` (`CustomControls.java:27`). | `PREF_BUTTONSIZE` at which the layout was last authored/saved; used only while constructing views, before the runtime overwrites it |
| `mControlDataList` | `List<ControlData>` | `null` with raw Gson (constructor creates empty list) | Plain buttons |
| `mDrawerDataList` | `List<ControlDrawerData>` | `null` with raw Gson | Drawers with sub-buttons |
| `mJoystickDataList` | `List<ControlJoystickData>` | `null` with raw Gson | Joysticks |

Gson notes (`Tools.java:106` = `new GsonBuilder().setPrettyPrinting().create()`):
- All five fields are serialized, including `version` and `scaledAt`; `null` fields are omitted by Gson's default null handling, but lists are non-null in normal saves.
- Private fields are serialized too, so `width`/`height` **do** appear in JSON (`ControlData.java:68-69`).
- `transient` fields are excluded: `ControlData.isHideable` is `transient` and never serialized (`ControlData.java:48`).
- Gson deserialization uses `Unsafe`-style allocation and does **not** run constructors. An omitted non-transient field therefore reads as JVM default (`0`, `false`, `null`), **not** the constructor default. Normal Pojav saves write every field, but hand-edited or third-party files can omit fields. (The current Horizon serde model instead fills constructor defaults; see §5 gap “Omitted-field defaults”.)
- `keycodes` is an `int[]`; the normal constructors pad to length 4 with `0` (`GLFW_KEY_UNKNOWN`) (`ControlData.java:193-197`), but Gson accepts whatever array is in the file and `sendKeyPresses` iterates it as-is (`ControlButton.java:190-201`). No element-count validation exists.

### 1.2 `ControlData` (button properties)

Declared at `ControlData.java:56-69`; constructor defaults at `ControlData.java:111-132`.

| JSON key | Java type | Constructor default | Units / semantics |
|---|---|---|---|
| `dynamicX` | `String` | `null` (raw object); required in normal saves | Expression for top-left X in px; see §3 |
| `dynamicY` | `String` | `null` | Expression for top-left Y in px |
| `isToggle` | `boolean` | `false` (`ControlData.java:112`) | Toggle mode: first touch latches key down, next touch releases it |
| `passThruEnabled` | `boolean` | `false` | While grabbing, drag events are also forwarded to the game surface (camera look) |
| `name` | `String` | `"button"` (`ControlData.java:72`) | Display label (all-caps controlled by preference) |
| `keycodes` | `int[4]` | `[]` padded to `[0,0,0,0]` | Up to 4 simultaneous GLFW keycodes or special negative codes (Table §4) |
| `opacity` | `float` | `1.0` (`0x3F800000`; `ControlData.java:112`) | View alpha 0..1; `ControlLayout` applies `view.setAlpha(opacity)` only when not modifiable (`ControlLayout.java:139-143`) |
| `bgColor` | `int` | `0x4D000000` (translucent black) | ARGB background color |
| `strokeColor` | `int` | `0xFFFFFFFF` (`-1`) | ARGB stroke color |
| `strokeWidth` | `float` | `0` | Stroke width in **dp** since v6 (`ControlData.java:63`) |
| `cornerRadius` | `float` | `0` | Rounded corner percent 0..100 of `min(w,h)/2` (`ControlData.java:64`, `ControlInterface.java:203-206`) |
| `isSwipeable` | `boolean` | `false` (constructor arg `isSwipable=false`, `ControlData.java:112`) | Sliding off releases; sliding onto a swipeable button re-presses; see §2/§5 |
| `displayInGame` | `boolean` | `true` | Visible when `CallbackBridge.isGrabbing()` (mouse captured / gameplay) |
| `displayInMenu` | `boolean` | `true` | Visible when not grabbing (menus/UI) |
| `width` | `float` (private) | `50` (default `ControlData(name,keycodes,x,y)` passes 50,50; `ControlData.java:84,120`) | Stored in **dp**; getter `getWidth()` returns px (`ControlData.java:268-274`) |
| `height` | `float` (private) | `50` | Stored in **dp** |

No field controls icon, shape, text color, font size, or pressed-state color in Pojav. All buttons are rounded rectangles plus centered white text. In gameplay Pojav paints a translucent overlay while pressed/toggled (`ControlButton.java:84-89`; white alpha 60 for normal, accent alpha 128 for toggle).

### 1.3 `ControlJoystickData extends ControlData`

`ControlJoystickData.java:3-21`. Because it extends `ControlData`, the JSON object contains **all** `ControlData` fields flat, plus:

| JSON key | Java type | Constructor default | Meaning |
|---|---|---|---|
| `forwardLock` | `boolean` | `false` | Enables forward-lock push past `60dp`: sends `GLFW_KEY_LEFT_CONTROL` (`ControlJoystick.java:30-36,73-75,95`) |
| `absolute` | `boolean` | `false` | Passed to `setFixedCenter(data.absolute)` (`ControlJoystick.java:55,96`): `true` = joystick center stays fixed in its placed view; `false` = center re-anchors under the finger |

Joystick rendering/behavior (`ControlJoystick.java:51-77,128-167`):
- `setDeadzone(35)`, `setFixedCenter(absolute)`, `setAutoReCenterButton(true)`.
- `getDirectionInt(angle, strength) = (int)(((angle + 22.5) / 45) % 8)` with `strength == 0` → `DIRECTION_NONE`; angle 0° = east, 90° = north (JoystickView convention).
- Discrete 8-way keys: N=`W`, NE=`W+D`, E=`D`, SE=`D+S`, S=`S`, SW=`S+A`, W=`A`, NW=`W+A` (codes 87/68/83/65 at `ControlJoystick.java:33-36`). Only on direction change: release previous direction, press new (`ControlJoystick.java:60-70`).
- Forward lock sends `LEFT_CONTROL` (341) on lock/unlock (`ControlJoystick.java:45-48,73-75`).
- Joystick never sends its `keycodes` array (`sendKeyPresses` is a stub, `ControlJoystick.java:120-121`).
- Background uses `bgColor`, border uses `strokeWidth * layoutScale/100` dp and `strokeColor` (`ControlJoystick.java:113-118`).

### 1.4 `ControlDrawerData`

`ControlDrawerData.java:14-27,55-71`.

| JSON key | Java type | Constructor default | Meaning |
|---|---|---|---|
| `buttonProperties` | `ArrayList<ControlData>` | empty list | Sub-buttons revealed by the drawer |
| `properties` | `ControlData` | `new ControlData("Drawer", {}, center X/Y)` | Main drawer button properties (size/position/colors/visibility). Its keycodes do not fire during gameplay (§1.4 behavior) |
| `orientation` | `enum Orientation` (`DOWN`,`LEFT`,`UP`,`RIGHT`,`FREE`) | `LEFT` (`LEFT` is default ctor; `ControlDrawerData.java:63-65`; enum `DOWN=0,LEFT=1,UP=2,RIGHT=3,FREE=4`, `:33-53`) | Controls automatic alignment/resizing; `FREE` lets sub-buttons use their own dynamicX/Y and width/height |

Drawer runtime behavior:
- The drawer's main touch handler only toggles sub-button visibility on `ACTION_UP`/`ACTION_POINTER_UP` when not in edit mode and returns `true`; it never calls `super.onTouchEvent` or `sendKeyPresses` (`ControlDrawer.java:139-153`). Therefore main-button key bindings are inert in gameplay.
- Sub-buttons start `GONE` unless the layout is modifiable (`ControlDrawer.java:28-34,42-46`); visibility of a sub-button is handled by the drawer, not by `displayInGame`/`displayInMenu` (`ControlSubButton.java:32-41`).
- Non-`FREE` drawers align sub-buttons in a line at `drawer.props.width + margin` (horizontal) or `height + margin` (vertical) spacing, `margin = dpToPx(2)` (`ControlDrawer.java:61-90`, `ControlInterface.java:411-413`), and force each sub-button's size to the drawer's width/height (`ControlDrawer.java:93-106`, `ControlSubButton.java:23-30,44-50`). Positions are generated using `generateDynamicX/Y` with current view coordinates.
- `FREE` drawers skip alignment/resizing; sub-buttons keep their own `dynamicX`/`dynamicY`/`width`/`height` and behave like normal buttons (`ControlDrawer.java:63,94`, `ControlSubButton.java:24-27,55-56`).
- In the editor, non-`FREE` sub-button taps map to long-click/edit and do not send keys (`ControlSubButton.java:54-64`).

### 1.5 Example v8 document

```json
{
  "version": 8,
  "scaledAt": 100.0,
  "mControlDataList": [
    {
      "dynamicX": "0.5 * ${screen_width}",
      "dynamicY": "${bottom} - ${margin} * 2 - ${height}",
      "isToggle": false,
      "passThruEnabled": true,
      "name": "Jump",
      "keycodes": [32, 0, 0, 0],
      "opacity": 0.65,
      "bgColor": 1291845632,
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
}
```

(`1291845632 == 0x4D000000`, `-1 == 0xFFFFFFFF` as signed Java ints.)

### 1.6 Load lifecycle and sanitization

`ControlLayout.loadLayout` (`ControlLayout.java:82-128`):
1. `LayoutSanitizer.sanitizeLayout` removes any control, drawer (tested by `drawer.properties`), or joystick whose `getWidth() == 0 || getHeight() == 0` or whose `dynamicX`/`dynamicY` contains the literal substring `"Infinity"` (`LayoutSanitizer.java:9-16,27-50`). Negative and NaN values are not rejected.
2. Joysticks are added first, then controls, then drawers with their sub-buttons (`ControlLayout.java:107-121`).
3. Each view's constructor calls `preProcessProperties`, which rescales width/height in place using the file's `scaledAt` and sets `isHideable` (`ControlInterface.java:78-87`; see §3.1).
4. After all views are created, `mLayout.scaledAt = LauncherPreferences.PREF_BUTTONSIZE` (`ControlLayout.java:123`). From then on stroke drawing uses `PREF_BUTTONSIZE/100` as its scale factor, while the stored width/height already hold the rescaled values.
5. In gameplay mode (`!mModifiable`), `view.setAlpha(opacity)` is applied to controls, drawers, sub-buttons, and joysticks (`ControlLayout.java:139-143,163-167,188-191,212-216`).
6. Visibility: `setControlVisible(isVisible)` sets each button visible iff `((displayInGame && isGrabbing()) || (displayInMenu && !isGrabbing())) && isVisible` (`ControlLayout.java:250-257`). `ControlInterface.setVisible` skips buttons with `isHideable == false` (`ControlInterface.java:53-56`). `isHideable` is `false` for any control whose keycodes contain `-2` (`TOGGLECTRL`) or `-5` (`VIRTUALMOUSE`), and `true` for joysticks/drawers (`ControlInterface.java:84`, `ControlJoystick.java:92`, `ControlDrawer.java:121-126`). In edit mode all controls are forced visible (`ControlLayout.java:264-269`).

`PREF_BUTTONSIZE` default is `100f` (`prefs/LauncherPreferences.java:31,78`), preference slider range 80..250 step 5 (`res/xml/pref_control.xml:54-57`, `res/values/values.xml:11-13`).

---

## 2. Legacy Format Conversion (v1–v7), mirroring `LayoutConverter`

Dispatch (`LayoutConverter.java:17-48`):
- Missing `version` → v1: convert, **save converted layout to the same path** (`layout.save` writes `version=8`).
- `version == 2` → v2: convert, **save** (writes 8).
- `version` in `{3,4,5}` → convert to v6 semantics, return in memory only (not saved).
- `version` in `{6,7}` → convert to v8 semantics, return in memory only.
- `version == 8` → Gson parse directly.
- Any other/missing null result → `ControlLayout` throws `IOException("Unsupported control layout version")`.
- `CustomControls.save()` sets `version = 8` before serializing (`CustomControls.java:64-69`).

All legacy Gson parses of control objects bypass constructors for fields present/omitted exactly as in §1.1; v1 instead explicitly constructs `new ControlData()`.

### 2.1 v1 (no `version` key)

`LayoutConverter.convertV1Layout` (`LayoutConverter.java:127-180`):

Input legacy fields per control: `dynamicX`, `dynamicY` (required strings via `getString`), optional `x`, `y` (numeric px), `name`, `transparency` (int 0..100), `passThruEnabled`, `isToggle`, `height`, `width` (ints **px**), `isRound`, `holdShift`, `holdCtrl`, `holdAlt` (booleans), `keycode` (int); top-level `scaledAt`.

Algorithm per button:
1. Create fresh `ControlData` with constructor defaults (opacity 1, bg `0x4D000000`, stroke white, strokeWidth 0, corner 0, displayInGame/Menu true, isSwipeable false, 50×50dp, isToggle/passThru false).
2. `dynamicX`/`dynamicY` copied as-is. If empty and `x`/`y` present:
   - `ratio = x / CallbackBridge.physicalWidth`, `dynamicX = ratio + " * ${screen_width}"`
   - `ratio = y / CallbackBridge.physicalHeight`, `dynamicY = ratio + " * ${screen_height}"`
   (`Tools.isValidString` = non-null and non-empty, `Tools.java:1224-1226`.)
3. `name` copied.
4. `opacity = ((float)((transparency - 100) * -1)) / 100f = (100 - transparency)/100` (clamped only later by Android alpha behavior; not clamped in data).
5. `passThruEnabled`, `isToggle` copied.
6. `setHeight(height)` / `setWidth(width)` convert **px → dp** (`pxToDp`, `ControlData.java:272-282`).
7. `bgColor = 0x4d000000`, `strokeWidth = 0`; `isRound == true` → `cornerRadius = 35f`. `strokeColor` stays constructor default white (`0xFFFFFFFF`).
8. Keycodes array initialized to `[0,0,0,0]`; fill in order:
   - `holdShift` → `GLFW_KEY_LEFT_SHIFT` (340)
   - `holdCtrl` → `GLFW_KEY_LEFT_CONTROL` (341)
   - `holdAlt` → `GLFW_KEY_LEFT_ALT` (342)
   - then `keycode` at the next slot.
9. Top-level `scaledAt = old.scaledAt`; `version` set to 3 before `save()`, which immediately rewrites it to `8` on disk.
10. v1 has no drawers/joysticks.

Current Horizon implementation (`pojav.rs:579-649`) additionally tolerates missing `dynamicX`/`dynamicY` (defaults empty), `passthru` alias for `passThruEnabled`, missing `scaledAt` → 100, string/number coercions, and sets `version = 8` in memory. These are supersets of Pojav; see §5.

### 2.2 v2

`LayoutConverter.convertV2Layout` (`LayoutConverter.java:84-125`):
1. Gson-parse the full document into `CustomControls`.
2. Rebuild `mControlDataList` by parsing each raw entry individually with Gson; if parsed `dynamicX` is empty/null and the raw object has `x`: `dynamicX = (x / physicalWidth) + " * ${screen_width}"`; same for `dynamicY` with height/`${screen_height}`.
3. Rebuild `mDrawerDataList` the same way, applying only to `properties.dynamicX/Y` using `properties`' raw `x`/`y`. Sub-button `x`/`y` are **not** converted.
4. `convertStrokeWidth(layout)` (see §2.5).
5. Set `version = 3`, return; caller immediately `save()`s, writing `version = 8` to disk.

### 2.3 v3, v4, v5

`LayoutConverter.convertV3_4Layout` (`LayoutConverter.java:76-81`):
1. Gson-parse full document.
2. `convertStrokeWidth(layout)`.
3. Set `version = 6`; return in memory (do not write disk). The original v3–v5 file remains on disk and is reconverted each load.

### 2.4 v6, v7

`LayoutConverter.convertV6_7Layout` (`LayoutConverter.java:56-71`):
1. Gson-parse full document.
2. For each joystick where `getHeight() > getWidth()` (px values; ratio is density-independent):
   - `ratio = h / w`
   - `dynamicX = dynamicX.replace("${height}", "(" + ratio + " * ${height})")`
   - `dynamicY = dynamicY.replace("${height}", "(" + ratio + " * ${height})") + " + (" + (ratio - 1) + " * ${height})"`
   - `data.setHeight(data.getWidth())` (makes the joystick square in dp; converts px→dp inside setter).
   - All string concatenations use Java float formatting (e.g. `2.0`, `1.0`).
3. Set `version = 8`; return in memory only.

### 2.5 Legacy stroke conversion (`convertStrokeWidth`)

`LayoutConverter.java:186-205`, used by v2 and v3–v5:

```
computeStrokeWidth(widthPercent, widthPx, heightPx):
    maxSize = max(widthPx, heightPx)
    return (int)((maxSize / 2) * (widthPercent / 100))   // px, truncated toward zero
newStrokeDp = pxToDp(computeStrokeWidth(oldPercent, ...)) // divide by density
```

- For `mControlDataList` and `mDrawerDataList[i].properties`: `widthPx = data.getWidth()`, `heightPx = data.getHeight()` (current dp × density; note for v2 these are raw stored dp before any scaling).
- For drawer sub-buttons: both arguments use the **parent drawer's width px**: `computeStrokeWidth(sub.strokeWidth, parent.getWidth(), parent.getWidth())` (`LayoutConverter.java:193-195`).
- Java `(int)` truncation occurs **before** `pxToDp`, so the result can be non-integral dp. Horizon mirrors this in `stroke_percent_to_dp` (`pojav.rs:692-727`).

---

## 3. Dynamic Expressions, Scaling, and Pojav → Horizon Placement Conversion

### 3.1 Button size scaling (`preProcessProperties`)

`ControlInterface.java:78-87`, invoked from every `ControlButton`/`ControlJoystick`/`ControlDrawer`/`ControlSubButton` constructor (`ControlButton.java:40-56`, `ControlJoystick.java:51-58`, `ControlDrawer.java:28-35`, `ControlSubButton.java:17-30`):

```
stored_dp_new = stored_dp * PREF_BUTTONSIZE / layout.scaledAt
```

because `getWidth()` returns `stored_dp * density` px and `setWidth(px)` stores `px / density`; `density` cancels. The multiplication mutates `ControlData.width/height` in place.

- Effective scale on import: `s = preferred_scale / scaledAt` (guard `scaledAt <= 0`/non-finite → `s = 1`; Horizon `pojav.rs:1185-1195`). Use `PREF_BUTTONSIZE = preferred_scale` (default 100).
- `ControlLayout` then sets `mLayout.scaledAt = PREF_BUTTONSIZE` (`ControlLayout.java:123`).
- All dynamic position variables `${width}` / `${height}` / `${right}` / `${bottom}` therefore reference the **scaled** size, and dynamic expressions are evaluated in `setProperties` right after preprocessing (`ControlInterface.java:95-99`).

### 3.2 Dynamic position evaluation

`ControlData.insertDynamicPos` (`ControlData.java:250-256`):
1. `${name}` placeholders are replaced by `JSONUtils.insertSingleJSONValue` (`JSONUtils.java:13-18`): plain string replacement for every key in the conversion map; null values become `""`.
2. The resulting expression is evaluated with exp4j (`ExpressionBuilder`, `ControlData.java:188-191,202-215`), result cast to `float` px.
3. Android applies that as `view.setX/y(...)` (top-left px).

Conversion-map variables (`ControlData.java:233-247,290-305`):

| Placeholder | Pojav value (all length vars in **px** except `margin` int px and scales) |
|---|---|
| `${top}`, `${left}` | `0` |
| `${right}` | `physicalWidth - scaled_width_px` |
| `${bottom}` | `physicalHeight - scaled_height_px` |
| `${width}` | `scaled_width_px` (= `preProcess`'d stored dp × density) |
| `${height}` | `scaled_height_px` |
| `${screen_width}` | `CallbackBridge.physicalWidth` px (int string) |
| `${screen_height}` | `CallbackBridge.physicalHeight` px (int string) |
| `${margin}` | `(int) dpToPx(2)` px, truncated to int (`ControlData.java:244`; `ControlInterface.java:411-413`) |
| `${preferred_scale}` | `LauncherPreferences.PREF_BUTTONSIZE` (number, default 100) |

Functions registered by Pojav (`ControlData.java:203-215`):
- `dp(x)` = `Tools.pxToDp(x)` = `x / density`
- `px(x)` = `Tools.dpToPx(x)` = `x * density`

exp4j additionally provides standard operators `+ - * / % ^`, unary signs, parentheses, and standard functions/constants (`abs`, `sqrt`, `sin`, `cos`, `tan`, `asin`, `acos`, `atan`, `atan2`, `sinh`, `cosh`, `tanh`, `log`, `log10`, `log2`, `ln`, `exp`, `ceil`, `floor`, `round`, `signum`, `cbrt`, `min`, `max`, `pow`, `pi`, `π`, `e`, `φ`). Unknown identifiers raise an evaluation error and crash layout application in Pojav.

Horizon WIP evaluator (`touch/pojav/expr.rs`):
- Placeholders are already substituted as `Vars` identifiers rather than `${...}` strings (`expr.rs:14-58`); `top`/`left` are accepted as `0`.
- Implements `+ - * / % ^`, unary `+/-`, parentheses, comparison-free grammar, max length 4096 bytes, max depth 64 (`expr.rs:8-11,236-365`).
- Functions implemented: `dp`, `px`, `abs`, `sqrt`, `round`, `floor`, `ceil`, `sin`, `cos`, `tan`, `min`, `max`, `pow` (`expr.rs:366-447`). No trig inverse/hyperbolic, log/exp, constants, `signum`, `cbrt`.
- `Vars.density` is used by `dp()`/`px()`.
- **Unit difference**: `pojav.rs:879-923` evaluates expressions with `screen_width`, `screen_height`, `width`, `height`, `right`, `bottom`, `margin` in **dp** (screen px / density; margin in dp) while Pojav evaluates in **px**. Expressions built solely from these variables and `preferred_scale` are scale-homogeneous and give the same normalized result, but expressions with bare numeric constants (e.g. `"100"`, `"${width} + 10"`) mean px in Pojav and dp in Horizon. Also Pojav truncates margin to integer px (`(int) dpToPx(2)`), while Horizon uses exact `margin_dp`. See §5 gap “Dynamic expressions”.

### 3.3 Geometry applied by Pojav

- Background at layout time (`ControlInterface.java:113-122`):
  - fill = `bgColor`
  - stroke px width = `(int) dpToPx(strokeWidth * layoutScale / 100f)`, where after load `layoutScale = PREF_BUTTONSIZE` (`ControlLayout.java:123`)
  - stroke color = `strokeColor`
  - corner radius px = `min(width_px, height_px) / 2 * (cornerRadius / 100)` (`ControlInterface.java:203-206`), computed from post-`preProcess` px size
- View alpha = `opacity` (`ControlLayout.java:139-143`).
- Position `(x_px, y_px)` = top-left dynamic result; size `(w_px, h_px)` = scaled dp × density.

### 3.4 Exact Pojav → Horizon `Placement` conversion

Given `ImportOptions { width_px Wp, height_px Hp, density d, preferred_scale p, margin_dp m }`:

```
screen_w_dp = Wp / d
screen_h_dp = Hp / d
s = (scaledAt finite && scaledAt > 0) ? p / scaledAt : 1

w_dp = control.width  * s
h_dp = control.height * s
```

Evaluate `dynamicX`/`dynamicY` with scaled `w_dp`,`h_dp` to get `(x, y)` in the evaluator's unit (dp in Horizon implementation; px converted by `/ d` for Pojav-exact semantics).

```
center_x = (x_dp + w_dp / 2) / screen_w_dp
center_y = (y_dp + h_dp / 2) / screen_h_dp
size     = h_dp / screen_h_dp
width_ratio  = w_dp / h_dp
height_ratio = 1.0
```

Clamp before storing (matching `Placement::sanitize`, `layout.rs:381-434`, also applied by `pojav.rs:973-1088` with report notes):

| Field | Formula source | Range / fallback |
|---|---|---|
| `center[0]`, `center[1]` | above | clamp `0.025..0.975`, fallback `0.5` |
| `size` | `h_dp / screen_h_dp` | clamp `0.045..0.45`, fallback `0.15` |
| `width_ratio` | `w_dp / h_dp` | clamp `0.4..3.2`, fallback `1.0` if non-finite/≤0.05 |
| `height_ratio` | `1.0` | always `1.0` |
| `opacity` | `control.opacity` | clamp `0..1` |
| `stroke_size` dp | `control.strokeWidth * p / 100` | clamp `0..8` |
| `roundness` / `stroke_roundness` dp | `min(w_dp, h_dp) * 0.5 * cornerRadius / 100` | clamp `0..50` |
| `button_color` | `control.bgColor as u32` | bit-preserving signed→unsigned |
| `stroke_color` | `control.strokeColor as u32` | bit-preserving signed→unsigned |
| `passthrough` | `passThruEnabled` | bool |
| `toggleable` | `isToggle` | bool |
| `swipeable` | `isSwipeable` | bool |
| `visible_in_game` | `displayInGame` | bool |
| `visible_in_menu` | `displayInMenu` | bool |
| `shape` | constant `0` (Rounded) | `0` |
| `icon_id` | constant `0` | `0` |
| `use_goy_style` | constant `true` | `true` |
| `stroke_margin` | `0.0` | `0` |
| `shadow_size` | `0.0` | `0` |
| `on_click_*` / `on_toggle_*` | not in Pojav | Horizon defaults (`layout.rs:321-328`) |

`pojav.rs:973-1088` implements this mapping.

**Worked example** (defaults `Wp=2400, Hp=1080, d=3` → `screen=800×360 dp`; `p=100`, `scaledAt=100` → `s=1`):
- `ControlData`: `width=80, height=50` dp, `dynamicX="0.5 * ${screen_width}"`, `dynamicY="${bottom} - ${margin}"`, `cornerRadius=35`, `strokeWidth=2`.
- `w_dp=80, h_dp=50`; `x = 0.5*800 = 400`, `y = (360-50) - 2 = 308`.
- `center = [(400+40)/800, (308+25)/360] = [0.55, 0.925]`
- `size = 50/360 = 0.1388889`; `width_ratio = 80/50 = 1.6`; `height_ratio = 1`
- `roundness = min(80,50)*0.5*0.35 = 8.75 dp`; `stroke_size = 2*100/100 = 2.0 dp`.
- `Placement::rect(aspect=2400/1080)` (`layout.rs:366-379`): `sx = (size*width_ratio)/aspect = (0.138889*1.6)/(2.2222) = 0.1`, `sy = 0.138889`; so pixel width `0.1*2400 = 240 px = 80 dp*3`, pixel height `0.138889*1080 = 150 px = 50 dp*3`. Exact.

Runtime transforms after import (must be accounted for when testing exactness):
- `TouchControls::fit_placement` multiplies `size` by `settings.button_scale` and clamps `size ≤ min(aspect/width_ratio, 1/height_ratio, aspect, 1)`, then clamps center into `[half, 1-half]` (`custom.rs:370-395`). `settings.button_scale` defaults to `1.0` (`layout.rs:612`, sanitize range 0.5..2.0 at `layout.rs:845-849`). Keep `button_scale = 1.0` for 1:1.
- `left_handed` mirrors `center[0]` (`custom.rs:400-404`); import leaves `left_handed=false`.
- Placements are stored per `mode` (3 modes); import writes the same placement to all 3 and selects `Mode::Crosshair` (`pojav.rs:1163-1350`).
- Horizon limits custom buttons to 32 (`layout.rs:865`; `pojav.rs` skips excess with a report note).
- MCPE style clears `second_key..fourth_key` (`layout.rs:873-879`), so Pojav import always selects `ControlStyle::GoyControl`.
- `use_goy_style=true` makes buttons draw with the GoyControl box renderer (`touch_ui.rs:1563-1615`, `touch.rs:1909-1966`); `GoyControl` hides built-in controls except `Move` (`touch.rs:464-531`, `pojav.rs:1327-1345`).

### 3.5 Mapping containers

- **Drawers** (`pojav.rs:1227-1310`): flattened into static buttons because Horizon has no drawer widget.
  - Main button: placement from `properties`; key bindings suppressed (`ignore_keys=true` → `key="key.keyboard.unknown"`, extras empty), matching Pojav gameplay where the main drawer does not fire keys.
  - Orientations (margin `m` = `margin_dp`, default 2dp):
    - `RIGHT`: `[x + (i+1)(parent_w + m), y, parent_w, parent_h]`
    - `LEFT`: `[x - (i+1)(parent_w + m), y, parent_w, parent_h]`
    - `DOWN`: `[x, y + (i+1)(parent_h + m), parent_w, parent_h]`
    - `UP`: `[x, y - (i+1)(parent_h + m), parent_w, parent_h]`
    - `FREE`: sub-button's own evaluated geometry.
  - Sub-button visibility forced to parent's `(displayInGame, displayInMenu)`.
- **Joysticks** (`pojav.rs:1312-1327`): only the first joystick maps onto Horizon's built-in `Control::Move`:
  - placement from joystick control (with `Move` visibility set to the joystick's `displayInGame/Menu`; `button_visibility[Move] = 1`).
  - `joystick_style.base_color = bgColor`, `base_stroke_color = strokeColor`, `base_opacity = placement.opacity`, `base_stroke = placement.stroke_size`, `base_roundness = placement.roundness`, `stick_color = strokeColor`, `stick_stroke_color = strokeColor`, `stick_stroke = placement.stroke_size`, `stick_opacity = placement.opacity`.
  - `absolute == true` → `JoystickMoveArea::AbsoluteFixed`; `absolute == false` → `JoystickMoveArea::FollowFinger`.
  - `sprint_with_joystick = forwardLock`.
  - Additional joysticks are skipped with a report note.

---

## 4. Keycodes: GLFW and Special Codes -1…-9

### 4.1 Special codes (`ControlData.java:27-35`)

Pojav sends every array entry: `keycodes[i] >= 0` → `CallbackBridge.sendKeyPress(code, currentMods, isDown)` then `setModifiers(code, isDown)`; negative → `sendSpecialKey(code, isDown)` (`ControlButton.java:190-201`, `203-240`).

| Code | Pojav constant | Pojav effect (source) | Proposed Horizon token | Current Horizon handling / gap |
|---|---|---|---|---|
| `-1` | `SPECIALBTN_KEYBOARD` | On down only: `MainActivity.switchKeyboardState()` toggles soft keyboard via `TouchCharInput.switchKeyboardState()` (`ControlButton.java:205-207`; `MainActivity.java:447-449`; `keyboard/TouchCharInput.java:64`) | `action:pojav.keyboard` | Added (`pojav/keys.rs:25,33`; `custom.rs:6,505,515`; `android_input.rs:243-248`; `startup_menu.rs:1048-1053`; editor list `touch_ui.rs:1159`). Horizon opens keyboard/chat (game: `android_show_keyboard` → `open_chat("")` when not in menu, `android_input.rs:1234-1238`; menu: `platform::show("")`), does not toggle/close. Pointer/mouse capture and modifier semantics differ. |
| `-2` | `SPECIALBTN_TOGGLECTRL` | On down only: `ControlLayout.toggleControlVisible()`; non-hideable button itself survives; joysticks/drawers are hideable; editor forces visible (`ControlButton.java:209-211`; `ControlLayout.java:237-257,264-269`; `ControlInterface.java:84`) | `action:pojav.toggle_controls` | Added (`pojav/keys.rs:26,34`; `custom.rs:8,503,511-513,406-412`; `android_input.rs:249-254`; `startup_menu.rs:1054-1059`; `touch.rs:220,477,619`; editor list `touch_ui.rs:1160`). `controls_hidden` is ephemeral, not serialized. Button survives hiding only if it binds this or `mouse.virtual.toggle` (`custom.rs:407-411`). Built-in HUD hiding remains separate. |
| `-3` | `SPECIALBTN_MOUSEPRI` | Hold/release `sendMouseButton(GLFW_MOUSE_BUTTON_LEFT, isDown)` (`ControlButton.java:217-219`) | `key.mouse.left` | Mapped (`keys.rs:35,202`). Dispatched as custom mouse hold (`android_input.rs:357-365` → `android_custom_mouse`). In menus routes to `android_menu_mouse` for LMB/RMB (`android_input.rs:617-630`). |
| `-4` | `SPECIALBTN_MOUSESEC` | `sendMouseButton(GLFW_MOUSE_BUTTON_RIGHT, isDown)` (`ControlButton.java:225-227`) | `key.mouse.right` | Mapped (`keys.rs:36,203`). Same path as above. |
| `-5` | `SPECIALBTN_VIRTUALMOUSE` | On down: `MainActivity.toggleMouse(ctx)`; immediately returns if `CallbackBridge.isGrabbing()`; otherwise toggles `Touchpad` state and shows toast (`ControlButton.java:213-215`; `MainActivity.java:419-425`) | `mouse.virtual.toggle` | Mapped (`keys.rs:37,204`). Toggles `settings.virtual_mouse_enabled` / `goy_in_game_mouse`, saves settings (`android_input.rs:381-400`; menu `startup_menu.rs:1061-1079`). Behaviour differs: Pojav only outside grab; Horizon also toggles in-world, persists toggle, drives pointer visibility (`touch_ui.rs:557-603`). |
| `-6` | `SPECIALBTN_MOUSEMID` | `sendMouseButton(GLFW_MOUSE_BUTTON_MIDDLE, isDown)` (`ControlButton.java:221-223`) | `key.mouse.middle` | Mapped (`keys.rs:38,205`). `android_custom_mouse` handles middle (menu path routes L/R only; check middle in menus). |
| `-7` | `SPECIALBTN_SCROLLUP` | **On up only**: `CallbackBridge.sendScroll(0, -1d)` (`ControlButton.java:233-235`; `CallbackBridge.java:104`) | `mouse.scroll.up` | Mapped (`keys.rs:39,206`). Fires on down edge; gameplay hotbar selection delta `8.0` (`android_input.rs:366-376`) rather than a mouse wheel packet; in menus only token-click handling (`startup_menu.rs:1900-1902`). |
| `-8` | `SPECIALBTN_SCROLLDOWN` | **On up only**: `CallbackBridge.sendScroll(0, 1d)` (`ControlButton.java:229-231`) | `mouse.scroll.down` | Mapped (`keys.rs:40,207`). Same as above, delta `1.0`. |
| `-9` | `SPECIALBTN_MENU` | Calls `mControlLayout.notifyAppMenu()` on **both down and up** (no `isDown` check) → `MainActivity.onClickedMenu()` opens navigation drawer (`ControlButton.java:236-238`; `ControlLayout.java:456-458`; `MainActivity.java:519-522`). Presence hides pull button (`MainActivity.java:241`, `ControlLayout.hasMenuButton` `:443-450`). | `action:pojav.app_menu` (proposed) or keep `key.keyboard.escape` as fallback | **Gap**: current table maps `-9` → `key.keyboard.escape` (`pojav/keys.rs:41`, export inverse `:208`), which is in-game pause/Esc, not the launcher navigation drawer. Also conflates real GLFW `256` Escape with Pojav MENU on export. |

Notes:
- Codes `< -9` or any unknown negative map to `key.keyboard.unknown` in Horizon (`keys.rs:183-196`); Pojav silently ignores them (no switch case).
- `0` (`GLFW_KEY_UNKNOWN`) is sent by Pojav as a key event (because `0 >= 0`); it has no usable Horizon token → `key.keyboard.unknown` (ignored).
- Horizon `CustomButton::valid_token` now accepts both Pojav action tokens (`custom.rs:40-55`), and the editor token list includes them (`touch_ui.rs:1159-1160`).

### 4.2 GLFW keycode table coverage

Horizon `pojav/keys.rs:47-181` maps every key listed in `LwjglGlfwKeycode.java` 1:1 to Horizon InputConstants tokens:
- Printable: 32, 39, 44–47, 48–57, 59, 61, 65–90, 91–93, 96, 161 (`key.keyboard.*`, letters lowercased, punctuation names).
- Navigation/function: 256–269, 280–284, 290–313; keypad 320–336; modifiers/menu 340–348 (`left/right.shift`, `left/right.control`, `left/right.alt`, `left/right.win`, `menu`).
- **Unmapped / gaps**: `162` `GLFW_KEY_WORLD_2` (Horizon has only `key.keyboard.world.1`), `314` `GLFW_KEY_F25` (Horizon keys stop at F24). Pojav itself never defines printable codes 33–38, 40–43, etc.; those and any code ≥ 349 have no switch case → `key.keyboard.unknown`.
- Pojav mouse button codes `0..7` (`LwjglGlfwKeycode.java:185-197`) are not used as negative specials; if placed directly in `keycodes` they are sent as keyboard `sendKeyPress`, which is generally meaningless and maps to unknown in Horizon.
- Inverse export `token_to_glfw` (`keys.rs:198-216`) maps all tokens back; `key.keyboard.unknown`/empty → `0`; `key.keyboard.escape` → `-9` (collision noted above).
- Friendly names `glfw_key_name` (`keys.rs:218-241`).

---

## 5. Parity matrix

All PojavControl data is imported into Galaxy Touch (`ControlStyle::GoyControl`) presets. The importer accepts any number of buttons, drawers and joysticks; no 32-button cap or placement clamping is applied to Pojav-imported controls.

| Area | Pojav behavior | Galaxy Launcher implementation |
|---|---|---|
| **Schema v8** | `CustomControls` + `ControlData`, `ControlJoystickData`, `ControlDrawerData` | Full field names/types in `touch/pojav.rs`. Raw JSON objects are kept per button, drawer main/child and joystick plus unknown top-level fields, and export rewrites only fields whose live values changed. |
| **Legacy v1–v7** | `LayoutConverter.java` | v1, v2, v3–v5 and v6–v7 conversions mirror `LayoutConverter`: modifier packing, transparency/opacity, x/y fallback, stroke percent conversion, joystick height rewrite, dynamic expression substitution. |
| **Expressions** | `${...}` substitution + exp4j in physical px; `dp()`/`px()`; integer-truncated margin | Safe evaluator in `pojav/expr.rs` with Pojav px units, `${margin}` truncation, full exp4j function/constant set. Errors are reported as skipped elements. |
| **Keys & macros** | GLFW keycodes `>=0`; specials `-1..-9`; up to 4 keycodes in order | Full `LwjglGlfwKeycode` table in `pojav/keys.rs` (World 2/F25 unknown), four keycodes preserved per button, `-9` has its own `action:pojav.app_menu` token distinct from GLFW Escape 256. |
| **Button rendering** | GradientDrawable fill/stroke/corner radius; View alpha; TextView uppercase white 14sp, 4px padding, centered, no shadow; overlay drawn after text (non-toggle pressed white alpha 60, toggle `#FF80CBC4` alpha 128) | `touch_ui.rs` `draw_pojav_button` reproduces fill, integer-truncated stroke px, corner percentage, opacity, padding, multiline uppercase wrapping and post-text overlay. Uses the bundled Monocraft Regular face, which carries the symbol coverage of the imported layouts. |
| **Touch / toggle / swipe** | Non-toggle sends on down/up; toggle toggles and sends on up; swipe-off releases/toggles; re-entry re-presses only non-toggle; slide-through releases the prior target and presses the first swipeable control under the finger | Implemented in `touch/custom.rs` with ref-counted holds and synthetic slide keys. Non-swipeable buttons keep their hold until release. |
| **Pass-through** | `passThruEnabled` forwards moves/up to game surface | Supported for Pojav buttons in gameplay (not menus). |
| **Drawers** | Main toggles children on ACTION_UP, emits no keys; non-FREE children inherit parent size and align by `(i+1)*(size+2dp)`; FREE children keep own geometry | Native drawer groups (`DrawerLink`): runtime open/close, collapsed children hidden, aligned runtime geometry, FREE independence, export reconstructs hierarchy/orientation/children. |
| **Joysticks** | Any number; square `min(w,h)` view; deadzone 35; 8-way W/A/S/D key events; 60dp forward lock → LControl; `absolute` fixed center vs touch-down anchor; border/background/black knob | Every joystick is kept in `Settings.pojav_joysticks` with its own placement, style, forward-lock/absolute flags and raw metadata. Runtime emits discrete WASD edges, forward lock holds LControl, supports one pointer per joystick and matches JoystickView 1.14 radii/lock center/knob positions. Drawn underneath imported buttons like Pojav view order. |
| **Special actions** | `-1` keyboard, `-2` toggle controls, `-3/-4/-6` mouse buttons, `-5` virtual mouse, `-7/-8` scroll on release, `-9` app menu | All mapped. `-1` toggles the Android IME (hide if active, otherwise show); `-2` hides/shows controls while keeping `-2`/`-5` buttons reachable; `-5` toggles virtual mouse; `-7/-8` fire on release; `-9` opens the in-game floating menu. |
| **Visibility** | `displayInGame`/`displayInMenu`, global `setControlVisible` | Imported buttons/joysticks honor both flags (drawer children inherit the drawer main's flags). Global hide is runtime state `controls_hidden`. |
| **Device metrics** | Pojav evaluates on the current display in px/dp | Android import/export use `display_size_px()` (landscape `max×min`), `display_density()`, `preferred_scale = 100`, `margin_dp = 2` via `documents::pojav_layout_options()`. |
| **Export UI** | `CustomControls.save()` writes v8 JSON | Settings > Controls has "Export PojavControl Profile"; it loads `horizon-touch.json` and writes v8 JSON using `export_layout` + device options. Unchanged controls, drawers, joysticks and top-level extras round-trip from their raw JSON; edited fields are rewritten without clamps. |

---

## 6. Implementation map

- **Schema / import / export:** `crates/horizon-client-render/src/touch/pojav.rs`, `touch/pojav/keys.rs`, `touch/pojav/expr.rs`.
- **Settings metadata:** `touch/layout.rs`: `PojavStyle { enabled, corner_percent }` on `Placement`; `PojavLayoutMeta`, `PojavControlSnapshot`, `PojavButtonMeta`, `PojavJoystickMeta`, `PojavJoystick` on `Settings`. Pojav placements bypass normal geometry clamping in `Placement::sanitize` and `TouchControls::fit_placement`.
- **Runtime:** `touch/custom.rs` (Pojav buttons, drawers, all joysticks, slide-through, specials) and `touch.rs` (finger state, hit testing, clearing).
- **Rendering:** `crates/horizon-client/src/touch_ui.rs` (`draw_pojav_button`, `draw_pojav_joystick`, `wrap_pojav_label`) and `ui_theme.rs` (`text_line_plain`, `android_dpi`).
- **Editor:** extra buttons are unlimited; openness/roundness slider edits update `pojav.corner_percent`; imported joysticks are shown for reference and edited through their own Pojav fields/export.
- **Action dispatch:** `game/android_input.rs`, `game/startup_menu.rs`, `game.rs` handle `action:pojav.keyboard`, `action:pojav.toggle_controls` and `action:pojav.app_menu`.

---

## 7. Known deviations

- Missing v8 fields use Pojav constructor-style defaults (`opacity=1`, `bgColor=0x4D000000`, white stroke, `displayInGame/Menu=true`, `width/height=50`) instead of raw Gson zero/null values. Real layouts written by Pojav include all fields, so exported files are unaffected.
- Imported button labels use Galaxy Launcher's bundled Monocraft Regular face (covers the layout symbols) rather than Android's system Roboto with fallback fonts.
- Placements are stored normalized to the importing viewport. On the same device sizing is exact; changing resolution/orientation does not re-evaluate the original `${...}` expressions until the control is edited and exported (then it is regenerated from the current placement).
- Slide-through matches `ControlLayout.onTouch` order and swipeable behavior, but only considers currently visible/swipeable controls rather than GONE Android views.
- Open non-FREE drawer sub-buttons are interactive in Galaxy Launcher; upstream Pojav's `ControlSubButton.onTouchEvent` currently only routes non-FREE sub-buttons to long-click.
- `controls_hidden` is runtime-only (as in Pojav, it is not written to the layout file).
- `-9` opens Galaxy Launcher's floating menu rather than Pojav's navigation drawer.
