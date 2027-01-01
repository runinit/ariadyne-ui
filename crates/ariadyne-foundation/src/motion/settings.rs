//! What the user chose: motion on or off, the travelling surface's character and the morph profile.
//!
//! Saved in the browser under upstream's keys and format, so both libraries read the same choice.

use serde_json::{Map, Value, json};
use std::{cell::RefCell, rc::Rc};

#[doc(hidden)]
#[allow(missing_docs)]
pub const MOTION_KEY: &str = "v-motion";
#[doc(hidden)]
#[allow(missing_docs)]
pub const MORPH_KEY: &str = "v-morph-cfg-v3";
#[doc(hidden)]
#[allow(missing_docs)]
pub const FLOW_KEY: &str = "v-flow-v1";
/// Keys of earlier releases, removed on load.
const RETIRED: [&str; 4] = [
    "v-alive-settings",
    "v-morph-cfg",
    "v-morph-cfg-v2",
    "v-motion-cfg",
];

/// Declares a settings enum with the name each value has in storage and markup.
macro_rules! named {
    ($(#[$meta:meta])* $vis:vis enum $name:ident { $($(#[$doc:meta])* $variant:ident = $text:literal,)* }) => {
        $(#[$meta])*
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
        $vis enum $name { $($(#[$doc])* $variant,)* }

        impl $name {
            /// Every value, in declaration order.
            pub const ALL: &[Self] = &[$(Self::$variant),*];

            /// The name used in storage and markup.
            pub fn as_str(self) -> &'static str {
                match self { $(Self::$variant => $text),* }
            }

            /// The value with this name.
            pub fn parse(name: &str) -> Option<Self> {
                Self::ALL.iter().copied().find(|value| value.as_str() == name)
            }
        }
    };
}

named! {
    /// Whether components move at all. The system's reduced motion setting always wins.
    pub enum MotionMode {
        /// Every change is instant.
        Off = "off",
        /// Bodies react to pointer, press and selection.
        #[default]
        Subtle = "subtle",
    }
}

named! {
    /// Groups of components whose outline morphs. The first five can be switched by the user.
    pub enum MorphCategory {
        /// Buttons and button-like triggers.
        #[default]
        Buttons = "buttons",
        /// Icon buttons and discs.
        Icons = "icons",
        /// Badges and other small labels.
        Pills = "pills",
        /// Cards and card-like panels.
        Cards = "cards",
        /// Loading placeholders.
        Skeleton = "skeleton",
        /// Navigation items.
        Nav = "nav",
        /// Text fields.
        Inputs = "inputs",
        /// Checkboxes, switches and sliders.
        Controls = "controls",
        /// Dialogs, menus and other raised surfaces.
        Surfaces = "surfaces",
    }
}

/// The categories a user can switch, which are the ones saved.
pub const PRODUCT_CATEGORIES: &[MorphCategory] = &[
    MorphCategory::Buttons,
    MorphCategory::Icons,
    MorphCategory::Pills,
    MorphCategory::Cards,
    MorphCategory::Skeleton,
];

/// Motion on or off, and which outlines morph.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MotionSettings {
    /// Whether components move at all.
    pub mode: MotionMode,
    categories: [bool; 9],
}

impl Default for MotionSettings {
    fn default() -> Self {
        use MorphCategory::*;
        let mut settings = Self {
            mode: MotionMode::default(),
            categories: [false; 9],
        };
        for category in [Buttons, Icons, Pills, Skeleton] {
            settings.set_category(category, true);
        }
        settings
    }
}

impl MotionSettings {
    /// Whether outlines in this category morph.
    pub fn category(&self, category: MorphCategory) -> bool {
        self.categories[category as usize]
    }

    fn set_category(&mut self, category: MorphCategory, on: bool) {
        self.categories[category as usize] = on;
    }

    fn load(saved: &Value) -> Self {
        let mut settings = Self::default();
        if let Some(mode) = saved["mode"].as_str().and_then(MotionMode::parse) {
            settings.mode = mode;
        }
        if saved["v"] == json!(3) {
            for category in PRODUCT_CATEGORIES {
                if let Some(on) = saved["cats"][category.as_str()].as_bool() {
                    settings.set_category(*category, on);
                }
            }
        }
        settings
    }

    fn save(&self) -> Value {
        let categories: Map<_, _> = PRODUCT_CATEGORIES
            .iter()
            .map(|c| (c.as_str().to_string(), self.category(*c).into()))
            .collect();
        json!({ "v": 3, "mode": self.mode.as_str(), "cats": categories })
    }
}

named! {
    /// How the selection surface travels between items of a group.
    pub enum FlowVariant {
        /// Slides, and nothing more.
        #[default]
        Glide = "glide",
        /// Reaches the new item before it lets go of the old one.
        Stretch = "stretch",
        /// Wobbles on arrival.
        Jelly = "jelly",
        /// Leaves a fading trail.
        Comet = "comet",
        /// Gathers into a drop, shoots across and spreads.
        Drop = "drop",
        /// Its leading edge pulls the rest along.
        Rubber = "rubber",
        /// Leans into the landing.
        Pebble = "pebble",
        /// Lands with a ring.
        Ripple = "ripple",
        /// Lands with a glow.
        Halo = "halo",
        /// Does not travel.
        Off = "off",
    }
}

/// Seconds, easing, landing animation and glow of a character, as the stylesheet names them.
#[doc(hidden)]
#[allow(missing_docs)]
pub struct Character {
    pub duration: f64,
    pub ease: &'static str,
    pub land: &'static str,
    pub glow: &'static str,
}

impl FlowVariant {
    #[doc(hidden)]
    #[allow(missing_docs)]
    pub fn character(self) -> Character {
        let (duration, ease, land, glow) = match self {
            Self::Glide => (0.24, "cubic-bezier(.2,.8,.2,1)", "none", "none"),
            Self::Stretch => (0.3, "cubic-bezier(.3,1.15,.4,1)", "vf-land", "none"),
            Self::Jelly => (0.5, "cubic-bezier(.3,1.3,.45,1)", "vf-jellyx", "none"),
            Self::Comet => (0.34, "cubic-bezier(.2,.8,.2,1)", "vf-land", "none"),
            Self::Drop => (0.3, "cubic-bezier(.3,1.25,.4,1)", "vf-bloom", "none"),
            Self::Rubber => (0.36, "cubic-bezier(.3,1.3,.4,1)", "vf-land", "none"),
            Self::Pebble => (0.46, "cubic-bezier(.32,1.25,.42,1)", "vf-lean", "none"),
            Self::Ripple => (0.36, "cubic-bezier(.2,.8,.2,1)", "vf-land", "vf-ring"),
            Self::Halo => (0.4, "cubic-bezier(.3,1.2,.4,1)", "vf-land", "vf-glow"),
            Self::Off => (0.0, "linear", "none", "none"),
        };
        Character {
            duration,
            ease,
            land,
            glow,
        }
    }
}

/// The travelling selection surface.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FlowSettings {
    /// How it moves.
    pub variant: FlowVariant,
    /// Whether it previews the item under the pointer.
    pub hover: bool,
    /// 1 is the authored speed; at least 0.25.
    pub speed: f64,
    /// How far jelly, pebble, ripple and halo overshoot.
    pub intensity: f64,
    /// Opacity of the hover preview.
    pub hover_strength: f64,
}

impl Default for FlowSettings {
    fn default() -> Self {
        Self {
            variant: FlowVariant::default(),
            hover: true,
            speed: 1.0,
            intensity: 1.0,
            hover_strength: 1.0,
        }
    }
}

impl FlowSettings {
    fn bounded(self) -> Self {
        let bound = |v: f64, low: f64| if v.is_finite() { v.max(low) } else { 1.0 };
        Self {
            speed: bound(self.speed, 0.25),
            intensity: bound(self.intensity, 0.0),
            hover_strength: bound(self.hover_strength, 0.0),
            ..self
        }
    }

    fn load(saved: &Value) -> Self {
        let number = |key: &str| saved[key].as_f64().unwrap_or(1.0);
        Self {
            variant: saved["variant"]
                .as_str()
                .and_then(FlowVariant::parse)
                .unwrap_or_default(),
            hover: saved["hover"].as_bool().unwrap_or(true),
            speed: number("speed"),
            intensity: number("intensity"),
            hover_strength: number("hoverStrength"),
        }
        .bounded()
    }

    fn save(&self) -> Value {
        json!({
            "variant": self.variant.as_str(),
            "hover": self.hover,
            "speed": self.speed,
            "intensity": self.intensity,
            "hoverStrength": self.hover_strength,
        })
    }
}

/// Values that fit in a morph profile.
trait Field: Sized {
    fn read(value: &Value) -> Option<Self>;
    fn write(&self) -> Value;
}
impl Field for f64 {
    fn read(value: &Value) -> Option<Self> {
        value.as_f64().filter(|v| v.is_finite())
    }
    fn write(&self) -> Value {
        json!(self)
    }
}
impl Field for bool {
    fn read(value: &Value) -> Option<Self> {
        value.as_bool()
    }
    fn write(&self) -> Value {
        json!(self)
    }
}

/// Declares a profile record with each field's name in the exported JSON.
macro_rules! record {
    ($(#[$meta:meta])* pub struct $name:ident { $($(#[$doc:meta])* $field:ident: $type:ty = $json:literal,)* }) => {
        $(#[$meta])*
        #[derive(Clone, Copy, Debug, PartialEq)]
        pub struct $name { $($(#[$doc])* pub $field: $type,)* }

        impl $name {
            /// Copies the known fields. `strict` rejects a field of the wrong type instead of skipping it.
            fn merge(&mut self, saved: &Value, path: &str, strict: bool) -> Result<(), ProfileError> {
                $(if let Some(value) = saved.get($json) {
                    match <$type>::read(value) {
                        Some(value) => self.$field = value,
                        None if strict => return Err(ProfileError(format!("{path}.{} has the wrong type.", $json))),
                        None => {}
                    }
                })*
                Ok(())
            }

            fn save(&self) -> Value {
                let mut map = Map::new();
                $(map.insert($json.to_string(), self.$field.write());)*
                map.into()
            }
        }
    };
}

record! {
    /// Springs, texture and switches shared by every morphing outline.
    pub struct MorphConfig {
        /// Pixels between outline samples.
        quality: f64 = "quality",
        /// Opacity of the grain on lively surfaces.
        grain: f64 = "grain",
        /// Opacity of the sheen on lively surfaces.
        sheen: f64 = "sheen",
        /// How sharply reach grows as the pointer comes closer.
        curve: f64 = "curve",
        /// Stiffness of the reach towards the pointer.
        lobe_k: f64 = "lobeK",
        /// Damping of the reach towards the pointer.
        lobe_z: f64 = "lobeZ",
        /// Damping just after the pointer enters.
        merge_z: f64 = "mergeZ",
        /// Stiffness of the travel around the outline.
        arc_k: f64 = "arcK",
        /// Stiffness of the swelling under the pointer.
        hold_k: f64 = "holdK",
        /// Stiffness of the recovery from a press.
        press_k: f64 = "pressK",
        /// Strength of the shake when the pointer leaves.
        jiggle: f64 = "jiggle",
        /// How fast that shake fades.
        jiggle_decay: f64 = "jiggleDecay",
        /// Speed of the breathing at rest.
        rest_speed: f64 = "restSpeed",
        /// Speed at which blob lobes wander.
        drift: f64 = "drift",
        /// Breathe at rest.
        rest: bool = "rest",
        /// Reach for a nearby pointer.
        reach: bool = "reach",
        /// Soften when the pointer enters.
        merge: bool = "merge",
        /// Swell under the pointer.
        hold: bool = "hold",
        /// Shake when the pointer leaves.
        jiggle_on: bool = "jiggleOn",
        /// Give way to a press.
        press: bool = "press",
        /// Draw a second, larger outline.
        echo: bool = "echo",
        /// Offset of that outline in pixels.
        echo_off: f64 = "echoOff",
        /// Size of that outline.
        echo_scale: f64 = "echoScale",
        /// Number of dots around the outline.
        dots: f64 = "dots",
    }
}

record! {
    /// How strongly one kind of outline reacts.
    pub struct Tier {
        /// Breathing, as a share of the shorter side.
        amp: f64 = "amp",
        /// Pixels it reaches out.
        reach: f64 = "reach",
        /// Pixels it swells under the pointer.
        inside: f64 = "inside",
        /// Width of the affected stretch of outline.
        sigma: f64 = "sig",
        /// Distance at which it notices the pointer.
        range: f64 = "R",
        /// Depth of a press, as a share of the shorter side.
        press: f64 = "press",
        /// Number of blob lobes.
        lobes: f64 = "lobes",
        /// Depth of the lobes.
        depth: f64 = "depth",
        /// Unevenness of the lobes.
        asym: f64 = "asym",
        /// Width of the lobes.
        spread: f64 = "spread",
    }
}

const fn tier(amp: f64, reach: f64, inside: f64, sigma: f64, range: f64, press: f64) -> Tier {
    Tier {
        amp,
        reach,
        inside,
        sigma,
        range,
        press,
        lobes: 0.0,
        depth: 0.0,
        asym: 0.0,
        spread: 0.55,
    }
}

/// Values a saved profile falls back to. A new visitor gets the calmer [`MorphProfile::default`].
const FACTORY_CONFIG: MorphConfig = MorphConfig {
    quality: 2.5,
    grain: 0.12,
    sheen: 1.0,
    curve: 1.0,
    lobe_k: 90.0,
    lobe_z: 0.9,
    merge_z: 0.62,
    arc_k: 26.0,
    hold_k: 55.0,
    press_k: 140.0,
    jiggle: 0.45,
    jiggle_decay: 1.35,
    rest_speed: 1.0,
    drift: 1.0,
    rest: true,
    reach: true,
    merge: true,
    hold: true,
    jiggle_on: true,
    press: true,
    echo: false,
    echo_off: 6.0,
    echo_scale: 1.04,
    dots: 0.0,
};
#[doc(hidden)]
#[allow(missing_docs)]
pub const FACTORY_TIERS: [Tier; 6] = [
    tier(0.008, 4.0, 2.0, 24.0, 80.0, 0.03),
    tier(0.008, 3.5, 1.6, 18.0, 64.0, 0.035),
    tier(0.0006, 3.0, 1.2, 24.0, 64.0, 0.010),
    tier(0.0003, 2.5, 0.9, 44.0, 56.0, 0.004),
    tier(0.012, 4.0, 1.8, 22.0, 64.0, 0.05),
    tier(0.14, 0.0, 0.0, 1.0, 0.0, 0.0),
];

named! {
    /// Kinds of morphing outline.
    pub enum TierName {
        /// Buttons.
        #[default]
        Pill = "pill",
        /// Icon buttons and small controls.
        Tile = "tile",
        /// Navigation items and fields.
        Nav = "nav",
        /// Cards and surfaces.
        Card = "card",
        /// Free shapes.
        Blob = "blob",
        /// Progress indicators.
        Spinner = "spinner",
    }
}

/// The complete feel of the morphing outlines.
#[derive(Clone, Debug, PartialEq)]
pub struct MorphProfile {
    /// Shared values.
    pub cfg: MorphConfig,
    tiers: [Tier; 6],
}

impl Default for MorphProfile {
    fn default() -> Self {
        let mut tiers = FACTORY_TIERS;
        let calm = [
            (0.0, 3.0, 1.2, 0.02),
            (0.0, 2.4, 1.0, 0.02),
            (0.0, 1.2, 0.5, 0.008),
            (0.0, 1.0, 0.4, 0.004),
            (0.006, 3.0, 1.2, 0.03),
        ];
        for (tier, (amp, reach, inside, press)) in tiers.iter_mut().zip(calm) {
            *tier = Tier {
                amp,
                reach,
                inside,
                press,
                ..*tier
            };
        }
        let cfg = MorphConfig {
            rest: false,
            grain: 0.08,
            sheen: 0.6,
            curve: 1.2,
            lobe_k: 130.0,
            lobe_z: 1.0,
            merge_z: 0.8,
            arc_k: 40.0,
            hold_k: 80.0,
            press_k: 170.0,
            jiggle: 0.35,
            jiggle_decay: 1.6,
            ..FACTORY_CONFIG
        };
        Self { cfg, tiers }
    }
}

impl MorphProfile {
    /// The values for one kind of outline.
    pub fn tier(&self, name: TierName) -> &Tier {
        &self.tiers[name as usize]
    }

    /// The values for one kind of outline, to change.
    pub fn tier_mut(&mut self, name: TierName) -> &mut Tier {
        &mut self.tiers[name as usize]
    }

    fn merge(&mut self, saved: &Value, strict: bool) -> Result<(), ProfileError> {
        if !saved["cfg"].is_object() && !saved["TIER"].is_object() {
            return Err(ProfileError(
                "Profile must contain a cfg or TIER object.".into(),
            ));
        }
        let mut next = self.clone();
        next.cfg.merge(&saved["cfg"], "cfg", strict)?;
        for name in TierName::ALL {
            next.tier_mut(*name).merge(
                &saved["TIER"][name.as_str()],
                &format!("TIER.{}", name.as_str()),
                strict,
            )?;
        }
        *self = next;
        Ok(())
    }

    fn save(&self) -> Value {
        let tiers: Map<_, _> = TierName::ALL
            .iter()
            .map(|n| (n.as_str().to_string(), self.tier(*n).save()))
            .collect();
        json!({ "cfg": self.cfg.save(), "TIER": tiers })
    }
}

/// Why a morph profile could not be imported. The current profile is unchanged.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProfileError(String);

impl std::fmt::Display for ProfileError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for ProfileError {}

/// Everything the user chose.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Settings {
    /// Motion on or off, and which outlines morph.
    pub motion: MotionSettings,
    /// The travelling selection surface.
    pub flow: FlowSettings,
    /// The feel of the outlines.
    pub profile: MorphProfile,
    /// The profile was edited or imported rather than being the default.
    pub authored: bool,
}

/// What the store needs from its surroundings.
#[doc(hidden)]
#[allow(missing_docs)]
pub trait Host {
    fn read(&self, key: &str) -> Option<String>;
    fn write(&self, key: &str, value: &str);
    fn remove(&self, key: &str);
    /// Tells other code on the page that a setting was changed here.
    fn announce(&self, event: &str);
    /// Shows the settings on the document element, for the stylesheet.
    fn apply(&self, settings: &Settings);
}

type Listener = Rc<dyn Fn()>;

/// The current settings, saved through a [`Host`] and shared with listeners.
#[doc(hidden)]
#[allow(missing_docs)]
pub struct Store<H> {
    pub host: H,
    snapshot: RefCell<Rc<Settings>>,
    listeners: RefCell<Vec<(u64, Listener)>>,
    next: RefCell<u64>,
}

impl<H: Host> Store<H> {
    pub fn new(host: H) -> Self {
        let store = Self {
            host,
            snapshot: RefCell::default(),
            listeners: RefCell::default(),
            next: RefCell::new(0),
        };
        store.reload();
        store
    }

    pub fn snapshot(&self) -> Rc<Settings> {
        self.snapshot.borrow().clone()
    }

    pub fn subscribe(&self, listener: impl Fn() + 'static) -> u64 {
        let mut next = self.next.borrow_mut();
        *next += 1;
        self.listeners.borrow_mut().push((*next, Rc::new(listener)));
        *next
    }

    pub fn unsubscribe(&self, id: u64) {
        let mut removed = Vec::new();
        {
            let mut listeners = self.listeners.borrow_mut();
            let mut i = 0;
            while i < listeners.len() {
                if listeners[i].0 == id {
                    removed.push(listeners.swap_remove(i));
                } else {
                    i += 1;
                }
            }
        }
        drop(removed);
    }

    fn load(&self, key: &str) -> Value {
        self.host
            .read(key)
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or(Value::Null)
    }

    /// Reads storage again, after another tab or script changed it.
    pub fn reload(&self) {
        let mut next = Settings {
            motion: MotionSettings::load(&self.load(MOTION_KEY)),
            flow: FlowSettings::load(&self.load(FLOW_KEY)),
            ..Settings::default()
        };
        let mut profile = MorphProfile {
            cfg: FACTORY_CONFIG,
            tiers: FACTORY_TIERS,
        };
        // Damaged data keeps the default profile.
        if profile.merge(&self.load(MORPH_KEY), false).is_ok() {
            (next.profile, next.authored) = (profile, true);
        }
        for key in RETIRED {
            self.host.remove(key);
        }
        self.publish(next);
    }

    fn publish(&self, next: Settings) {
        self.host.apply(&next);
        if **self.snapshot.borrow() == next {
            return;
        }
        *self.snapshot.borrow_mut() = Rc::new(next);
        // A listener may subscribe or unsubscribe others.
        let listeners: Vec<_> = self
            .listeners
            .borrow()
            .iter()
            .map(|(_, listener)| listener.clone())
            .collect();
        for listener in listeners {
            listener();
        }
    }

    pub fn update_motion(&self, change: impl FnOnce(&mut MotionSettings)) {
        let mut next = (*self.snapshot()).clone();
        change(&mut next.motion);
        self.host.write(MOTION_KEY, &next.motion.save().to_string());
        self.publish(next);
        self.host.announce("v-motion-change");
    }

    pub fn set_category(&self, category: MorphCategory, on: bool) {
        self.update_motion(|motion| motion.set_category(category, on));
    }

    pub fn update_flow(&self, change: impl FnOnce(&mut FlowSettings)) {
        let mut next = (*self.snapshot()).clone();
        change(&mut next.flow);
        next.flow = next.flow.bounded();
        self.host.write(FLOW_KEY, &next.flow.save().to_string());
        self.publish(next);
        self.host.announce("v-flow");
    }

    pub fn update_profile(&self, change: impl FnOnce(&mut MorphProfile)) {
        let mut next = (*self.snapshot()).clone();
        change(&mut next.profile);
        next.authored = true;
        self.host.write(MORPH_KEY, &next.profile.save().to_string());
        self.publish(next);
    }

    pub fn reset_profile(&self) {
        self.host.remove(MORPH_KEY);
        self.publish(Settings {
            profile: MorphProfile::default(),
            authored: false,
            ..(*self.snapshot()).clone()
        });
    }

    pub fn export_profile(&self) -> String {
        let mut value = self.snapshot().profile.save();
        value["version"] = json!(4);
        value.to_string()
    }

    pub fn import_profile(&self, text: &str) -> Result<(), ProfileError> {
        let saved = serde_json::from_str(text).map_err(|error| {
            ProfileError(format!(
                "Invalid JSON: {error}. Paste an exported morph profile."
            ))
        })?;
        let mut profile = self.snapshot().profile.clone();
        profile.merge(&saved, true)?;
        self.update_profile(|current| *current = profile);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{cell::Cell, collections::HashMap};

    #[derive(Default)]
    struct Memory {
        values: RefCell<HashMap<String, String>>,
        events: RefCell<Vec<String>>,
    }
    impl Host for Memory {
        fn read(&self, key: &str) -> Option<String> {
            self.values.borrow().get(key).cloned()
        }
        fn write(&self, key: &str, value: &str) {
            self.values.borrow_mut().insert(key.into(), value.into());
        }
        fn remove(&self, key: &str) {
            self.values.borrow_mut().remove(key);
        }
        fn announce(&self, event: &str) {
            self.events.borrow_mut().push(event.into());
        }
        fn apply(&self, _: &Settings) {}
    }

    fn store() -> Store<Memory> {
        Store::new(Memory::default())
    }
    fn saved(store: &Store<Memory>, key: &str) -> Value {
        store.load(key)
    }

    // The tests below split upstream's one `settings.test.ts` case and keep its values.

    #[test]
    fn starts_from_the_defaults() {
        let settings = store().snapshot();
        assert!(!settings.authored);
        assert_eq!(settings.motion.mode, MotionMode::Subtle);
        assert!(!settings.motion.category(MorphCategory::Cards));
        assert_eq!(settings.flow, FlowSettings::default());
        assert_eq!(settings.profile.cfg.lobe_k, 130.0);
    }

    #[test]
    fn migrates_an_old_version_and_leaves_other_keys_alone() {
        let store = store();
        for key in RETIRED.into_iter().chain(["v-authoring-v1", "unrelated"]) {
            store.host.write(key, "preserved");
        }
        store.host.write(
            MOTION_KEY,
            r#"{"v":2,"mode":"off","cats":{"cards":true,"buttons":false}}"#,
        );
        store.reload();
        let motion = store.snapshot().motion.clone();
        assert_eq!(motion.mode, MotionMode::Off);
        assert!(motion.category(MorphCategory::Buttons) && !motion.category(MorphCategory::Cards));
        assert!(RETIRED.iter().all(|key| store.host.read(key).is_none()));
        assert_eq!(
            store.host.read("v-authoring-v1").as_deref(),
            Some("preserved")
        );
        assert_eq!(store.host.read("unrelated").as_deref(), Some("preserved"));
    }

    #[test]
    fn saves_each_change_and_tells_every_listener() {
        let store = store();
        store.host.write(MOTION_KEY, r#"{"v":3,"mode":"off"}"#);
        store.reload();
        let calls = Rc::new(Cell::new((0, 0)));
        let (a, b) = (calls.clone(), calls.clone());
        store.subscribe(move || a.set((a.get().0 + 1, a.get().1)));
        let second = store.subscribe(move || b.set((b.get().0, b.get().1 + 1)));

        store.update_motion(|motion| motion.mode = MotionMode::Subtle);
        store.set_category(MorphCategory::Cards, true);
        assert_eq!(saved(&store, MOTION_KEY)["cats"]["cards"], json!(true));
        assert_eq!(
            saved(&store, MOTION_KEY)["cats"].as_object().unwrap().len(),
            PRODUCT_CATEGORIES.len()
        );
        store.update_flow(|flow| {
            *flow = FlowSettings {
                variant: FlowVariant::Drop,
                hover: false,
                speed: 0.1,
                intensity: 1.8,
                hover_strength: 2.4,
            }
        });
        assert_eq!(
            saved(&store, FLOW_KEY),
            json!({"variant":"drop","speed":0.25,"intensity":1.8,"hover":false,"hoverStrength":2.4})
        );
        store.update_profile(|profile| profile.cfg.lobe_k = 185.0);
        assert_eq!(saved(&store, MORPH_KEY)["cfg"]["lobeK"], json!(185.0));
        store.update_profile(|profile| profile.tier_mut(TierName::Spinner).amp = 0.15);
        assert_eq!(store.snapshot().profile.tier(TierName::Spinner).amp, 0.15);
        assert_eq!(calls.get(), (5, 5));
        assert_eq!(
            *store.host.events.borrow(),
            ["v-motion-change", "v-motion-change", "v-flow"]
        );

        store.unsubscribe(second);
        store.update_motion(|motion| motion.mode = MotionMode::Off);
        assert_eq!(calls.get(), (6, 5));
        store.update_motion(|motion| motion.mode = MotionMode::Off);
        assert_eq!(calls.get(), (6, 5), "an unchanged value is not news");
    }

    #[test]
    fn a_profile_survives_export_and_a_bad_import_changes_nothing() {
        let store = store();
        store
            .import_profile(
                r#"{"cfg":{"lobeK":215},"TIER":{"blob":{"reach":18},"spinner":{"amp":0.14}}}"#,
            )
            .unwrap();
        store.reload();
        let settings = store.snapshot();
        assert!(settings.authored);
        assert_eq!(settings.profile.cfg.lobe_k, 215.0);
        assert_eq!(settings.profile.tier(TierName::Blob).reach, 18.0);
        assert_eq!(settings.profile.tier(TierName::Spinner).amp, 0.14);
        let exported = store.export_profile();
        assert_eq!(
            serde_json::from_str::<Value>(&exported).unwrap()["version"],
            json!(4)
        );
        store.import_profile(&exported).unwrap();
        assert_eq!(store.snapshot().profile, settings.profile);
        for invalid in ["{not json", "{}", r#"{"cfg":{"lobeK":"wrong"}}"#] {
            assert!(store.import_profile(invalid).is_err(), "{invalid}");
            assert_eq!(store.snapshot().profile, settings.profile);
        }
    }

    #[test]
    fn follows_storage_written_elsewhere() {
        let store = store();
        store.host.write(
            MOTION_KEY,
            r#"{"v":3,"mode":"off","cats":{"buttons":false}}"#,
        );
        store.host.write(
            FLOW_KEY,
            r#"{"variant":"invalid","speed":3,"intensity":-1,"hoverStrength":4,"hover":true}"#,
        );
        store.host.write(
            MORPH_KEY,
            r#"{"cfg":{"lobeK":230},"TIER":{"spinner":{"amp":0.14}}}"#,
        );
        store.reload();
        let settings = store.snapshot();
        assert_eq!(settings.motion.mode, MotionMode::Off);
        assert_eq!(
            settings.flow,
            FlowSettings {
                variant: FlowVariant::Glide,
                hover: true,
                speed: 3.0,
                intensity: 0.0,
                hover_strength: 4.0
            }
        );
        assert_eq!(settings.profile.cfg.lobe_k, 230.0);
        assert!(
            store.host.events.borrow().is_empty(),
            "reading is not a change made here"
        );
    }

    #[test]
    fn resets_are_independent() {
        let store = store();
        store.update_flow(|flow| flow.variant = FlowVariant::Halo);
        store.update_profile(|profile| profile.cfg.lobe_k = 190.0);
        let flow = store.host.read(FLOW_KEY);
        store.reset_profile();
        assert_eq!(store.host.read(MORPH_KEY), None);
        assert_eq!(store.host.read(FLOW_KEY), flow);
        let settings = store.snapshot();
        assert_eq!(
            (
                settings.authored,
                settings.profile.cfg.lobe_k,
                settings.flow.variant
            ),
            (false, 130.0, FlowVariant::Halo)
        );
        store.update_flow(|flow| *flow = FlowSettings::default());
        assert_eq!(store.snapshot().flow, FlowSettings::default());
    }
}
