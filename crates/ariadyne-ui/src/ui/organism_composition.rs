//! Six distinct compositions built from persistent native components with organic assembly and
//! optional Canvas 2D assembly particles.
//!
//! Exports [`OrganismComposition`], [`ProfileCard`], [`WorkSidePanel`], [`ActionDock`],
//! [`ConversationPanel`], [`FocusSession`], [`InviteCard`], and deprecated alias
//! [`CompactDashboard`], along with supporting state/action types and pure focus/particle helpers.
//!
//! Upstream resolves `OrganismItem.icon` by string name at runtime; here it is a typed
//! [`IconData`] constant so icons tree-shake without linking the full icon table.
//! Upstream's `lib/assembly-particles.tsx` Canvas 2D driver lives in this module and runs on the
//! shared motion frame loop rather than its own `requestAnimationFrame` loop.
//!
//! In [`OrganismKind::Focus`], the reset `IconButton` is a true `44x44` circle (`r = 22px`).
//! Upstream's `use-morph.ts` reads `parseFloat("50%") === 50 < 200` and caches `r = 20px` from
//! `--ctl-md: 40px` before Framer Motion writes the inline `44px` dimensions.

pub use super::assembly_part::AssemblyPartFrame;
use super::assembly_part::{AssemblyPoseTable, OrganismKind as GeometryKind};
use crate::{
    attributes::{Slot, merge, style},
    motion::{
        BROWSER, FlowKind, FlowOptions,
        animation::Transition,
        browser::{
            dom::{self, StyleExt},
            flow_group::{self, FlowGroup},
            frame,
            lane::LiveLane,
            timer,
        },
        choreography, use_choreography, use_motion_visibility,
    },
    ui::{
        AnimatedIcon, AssemblyContour, AssemblyGeometryOptions, AssemblyPart, AssemblyPartId,
        AssemblyPartTone, AssemblyRect, Avatar, AvatarFallback, AvatarVariant, Badge, BadgeVariant,
        Bubble, BubbleContent, BubbleContentVariant, BubbleRow, BubbleRowVariant, Button,
        ButtonSize, ButtonVariant, Card, CardContent, CardDescription, CardHeader, CardTitle,
        CardVariant, Icon, IconButton, IconButtonSize, IconButtonVariant, IconData, IconMotion,
        IconSize, InputGroup, InputGroupButton, InputGroupInput, Item, ItemContent,
        ItemDescription, ItemTitle, ItemVariant, MessageScroller, Meta, MotionPresence,
        MotionSurface, PresencePreset, Progress, ScrollAreaType, Shape, ShapeName,
        floating_contour, icons, organism_geometry,
    },
};
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;
use std::{
    cell::{Cell, RefCell},
    collections::BTreeMap,
    f64::consts::TAU,
    rc::Rc,
};
use wasm_bindgen::JsCast;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, HtmlElement};

const FALLBACK_PALETTE: [&str; 4] = ["#c98a9d", "#8c9568", "#7393a8", "#d9b85f"];
const TONES: [AssemblyPartTone; 4] = [
    AssemblyPartTone::Blue,
    AssemblyPartTone::Yellow,
    AssemblyPartTone::Pink,
    AssemblyPartTone::Olive,
];

/// Composition variant rendered by [`OrganismComposition`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum OrganismKind {
    /// Profile card with optional expandable note composer.
    #[default]
    Profile,
    /// Compact project task panel with progress and reset action.
    SidePanel,
    /// Compact action dock with shared gliding selection surface.
    Dock,
    /// Local studio conversation thread with scrolling bubbles and composer.
    Chat,
    /// Local elapsed-time focus timer with pause, resume, and reset controls.
    Focus,
    /// Event invitation card with local RSVP state and participant stack.
    Invite,
    /// Historical catalogue alias matching [`OrganismKind::SidePanel`].
    Dashboard,
}

impl OrganismKind {
    /// Returns the upstream `data-kind` string value.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Profile => "profile",
            Self::SidePanel => "side-panel",
            Self::Dock => "dock",
            Self::Chat => "chat",
            Self::Focus => "focus",
            Self::Invite => "invite",
            Self::Dashboard => "dashboard",
        }
    }

    const fn default_title(self) -> &'static str {
        match self {
            Self::Profile => "Alex Rivera",
            Self::SidePanel | Self::Dashboard => "Small things,\nbig momentum.",
            Self::Dock => "A place for everything.",
            Self::Chat => "Studio chat",
            Self::Focus => "One good thing.",
            Self::Invite => "A little studio time.",
        }
    }

    const fn to_geometry_kind(self) -> GeometryKind {
        match self {
            Self::Profile => GeometryKind::Profile,
            Self::SidePanel => GeometryKind::SidePanel,
            Self::Dock => GeometryKind::Dock,
            Self::Chat => GeometryKind::Chat,
            Self::Focus => GeometryKind::Focus,
            Self::Invite => GeometryKind::Invite,
            Self::Dashboard => GeometryKind::Dashboard,
        }
    }
}

/// Task or dock destination entry displayed inside an [`OrganismComposition`].
#[derive(Clone, Debug, PartialEq)]
pub struct OrganismItem {
    /// Stable identifier used for completion or selection state.
    pub id: String,
    /// Visible title or accessible label.
    pub label: String,
    /// Optional supporting copy.
    pub description: Option<String>,
    /// Optional icon constant. Defaults to [`icons::CIRCLE`] when omitted.
    pub icon: Option<IconData>,
}

impl OrganismItem {
    /// Creates an item with an identifier and label.
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            description: None,
            icon: None,
        }
    }

    /// Adds supporting copy to the item.
    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Sets the item icon.
    pub fn with_icon(mut self, icon: IconData) -> Self {
        self.icon = Some(icon);
        self
    }
}

/// Sender role for a message inside [`OrganismKind::Chat`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum OrganismMessageFrom {
    /// Message authored by the studio/agent.
    #[default]
    Agent,
    /// Message authored by the user.
    User,
}

/// Single conversation message inside [`OrganismKind::Chat`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OrganismMessage {
    /// Stable key for presence transitions.
    pub id: String,
    /// Message body text.
    pub text: String,
    /// Message sender.
    pub from: OrganismMessageFrom,
}

impl OrganismMessage {
    /// Creates a new message.
    pub fn new(id: impl Into<String>, from: OrganismMessageFrom, text: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            text: text.into(),
            from,
        }
    }
}

/// RSVP choice recorded locally by [`OrganismKind::Invite`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OrganismRsvp {
    /// Attending.
    Yes,
    /// Declining for now.
    No,
}

impl OrganismRsvp {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Yes => "yes",
            Self::No => "no",
        }
    }
}

/// Participant displayed in the avatar stack of [`OrganismKind::Invite`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OrganismParticipant {
    /// Full display name used for tooltip and `aria-label`.
    pub name: String,
    /// Short initials shown inside the avatar fallback.
    pub initials: String,
}

impl OrganismParticipant {
    /// Creates a participant with name and initials.
    pub fn new(name: impl Into<String>, initials: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            initials: initials.into(),
        }
    }
}

/// Interactive state shared across all [`OrganismComposition`] kinds.
#[derive(Clone, Debug, PartialEq)]
pub struct OrganismState {
    /// Current draft text in the profile or chat composer.
    pub draft: String,
    /// Follow toggle on [`OrganismKind::Profile`].
    pub following: bool,
    /// Saved bookmark toggle on [`OrganismKind::Profile`].
    pub saved: bool,
    /// Completed task IDs on [`OrganismKind::SidePanel`] / [`OrganismKind::Dashboard`].
    pub completed: Vec<String>,
    /// Selected tool ID on [`OrganismKind::Dock`].
    pub selected: String,
    /// Messages rendered in [`OrganismKind::Chat`].
    pub messages: Vec<OrganismMessage>,
    /// Live status notice text.
    pub notice: String,
    /// Composition kind that emitted `notice`.
    pub notice_kind: Option<OrganismKind>,
    /// Whether the expandable profile note composer is open.
    pub profile_composer: bool,
    /// Remaining focus timer seconds.
    pub focus_remaining_seconds: Option<u32>,
    /// Whether the focus timer is currently counting down.
    pub focus_running: bool,
    /// Wall-clock deadline in epoch milliseconds while running.
    pub focus_ends_at: Option<f64>,
    /// Local RSVP selection on [`OrganismKind::Invite`].
    pub rsvp: Option<OrganismRsvp>,
}

impl Default for OrganismState {
    fn default() -> Self {
        Self {
            draft: String::new(),
            following: false,
            saved: false,
            completed: vec!["brief".to_owned()],
            selected: "home".to_owned(),
            messages: sample_messages(),
            notice: String::new(),
            notice_kind: None,
            profile_composer: false,
            focus_remaining_seconds: None,
            focus_running: false,
            focus_ends_at: None,
            rsvp: None,
        }
    }
}

/// Action type emitted by [`OrganismComposition`] via `on_action`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OrganismActionKind {
    /// Submitted a note or message.
    Send,
    /// Toggled the profile follow button.
    Follow,
    /// Toggled the profile bookmark button.
    Save,
    /// Toggled completion of a task item.
    Toggle,
    /// Selected a dock destination.
    Select,
    /// Cleared chat messages or completed tasks.
    Clear,
    /// Triggered a suggestion action.
    Suggest,
    /// Toggled the profile note composer.
    Message,
    /// Started or resumed the focus timer.
    Start,
    /// Paused the focus timer.
    Pause,
    /// Reset the focus timer.
    Reset,
    /// Focus timer reached zero.
    Complete,
    /// Updated the invite RSVP choice.
    Rsvp,
}

/// Payload delivered to `on_action`.
#[derive(Clone, Debug, PartialEq)]
pub struct OrganismAction {
    /// Active composition kind when the action occurred.
    pub kind: OrganismKind,
    /// Action performed by the user or timer.
    pub action: OrganismActionKind,
    /// Optional string payload (message text or RSVP value).
    pub value: Option<String>,
    /// Optional task or dock item affected by the action.
    pub item: Option<OrganismItem>,
    /// Optional boolean payload (toggle/checked/yes state).
    pub checked: Option<bool>,
}

/// Deterministic orbit/edge seed for a single assembly particle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AssemblyParticleSeed {
    /// Edge index in `0..=3` (top, right, bottom, left).
    pub edge: u8,
    /// Normalized position along the edge in `0.08..=0.92`.
    pub edge_position: f64,
    /// Starting orbit phase angle in radians.
    pub phase: f64,
    /// Orbit distance offset in pixels.
    pub orbit: f64,
    /// Angular speed in radians per second.
    pub speed: f64,
}

/// Position, velocity, and opacity state for a single assembly particle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AssemblyParticleMotion {
    /// Horizontal position in stage pixels.
    pub x: f64,
    /// Vertical position in stage pixels.
    pub y: f64,
    /// Horizontal velocity in pixels per second.
    pub vx: f64,
    /// Vertical velocity in pixels per second.
    pub vy: f64,
    /// Opacity in `0.0..=1.0`.
    pub alpha: f64,
}

#[derive(Clone, Debug)]
struct Particle {
    seed: AssemblyParticleSeed,
    motion: AssemblyParticleMotion,
    part_id: String,
    part_index: usize,
    pose_slot: Option<usize>,
    radius: f64,
    color: usize,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct StagedParticle {
    bucket_key: u16,
    x: f64,
    y: f64,
    radius: f64,
}

fn quantize_particle_alpha(alpha: f64) -> Option<u8> {
    if !alpha.is_finite() || alpha <= 0.006 {
        return None;
    }
    Some((alpha * 50.0).round().clamp(1.0, 50.0) as u8)
}

fn stage_bucket_key(alpha_bucket: u8, color_idx: usize) -> u16 {
    (u16::from(alpha_bucket) << 8) | (color_idx as u16 & 0xff)
}

fn sort_staged_particles(staged: &mut [StagedParticle]) {
    staged.sort_unstable_by_key(|p| p.bucket_key);
}

#[cfg(test)]
fn count_staged_batches(staged: &[StagedParticle]) -> usize {
    let mut count = 0;
    let mut last = None;
    for p in staged {
        if last != Some(p.bucket_key) {
            last = Some(p.bucket_key);
            count += 1;
        }
    }
    count
}

fn parse_inline_frame(part: &HtmlElement) -> Option<AssemblyPartFrame> {
    let style = part.style();
    let parse = |prop: &str| {
        style.get_property_value(prop).ok().and_then(|v| {
            let trimmed = v.trim();
            let end = trimmed
                .find(|c: char| !matches!(c, '0'..='9' | '-' | '+' | '.'))
                .unwrap_or(trimmed.len());
            trimmed[..end].parse::<f64>().ok()
        })
    };
    let (Some(x), Some(y), Some(width), Some(height)) =
        (parse("left"), parse("top"), parse("width"), parse("height"))
    else {
        return None;
    };
    if ![x, y, width, height].iter().all(|v| v.is_finite()) {
        return None;
    }
    let rotation = parse("--assembly-rotation")
        .filter(|v| v.is_finite())
        .unwrap_or(0.0);
    Some(AssemblyPartFrame {
        x,
        y,
        width,
        height,
        rotation,
    })
}

fn hash(value: &str) -> u32 {
    let mut result: u32 = 2_166_136_261;
    for unit in value.encode_utf16() {
        result ^= u32::from(unit);
        result = result.wrapping_mul(16_777_619);
    }
    result
}

fn unit(value: &str) -> f64 {
    f64::from(hash(value)) / 4_294_967_295.0
}

/// Clamps and scales decorative particle density for desktop and narrow viewports.
pub fn assembly_particle_count(count: f64, width: f64) -> usize {
    let raw = if count.is_finite() { count } else { 140.0 };
    let bounded = raw.round().clamp(24.0, 200.0);
    if width <= 480.0 {
        (bounded * 0.58).round().max(24.0) as usize
    } else {
        bounded as usize
    }
}

/// Computes a deterministic particle seed tied to a part identity and index.
pub fn assembly_particle_seed(part_id: &str, index: usize) -> AssemblyParticleSeed {
    let key = format!("{part_id}:{index}");
    AssemblyParticleSeed {
        edge: (hash(&format!("{key}:edge")) % 4) as u8,
        edge_position: 0.08 + unit(&format!("{key}:position")) * 0.84,
        phase: unit(&format!("{key}:phase")) * TAU,
        orbit: 8.0 + unit(&format!("{key}:orbit")) * 22.0,
        speed: 0.16 + unit(&format!("{key}:speed")) * 0.3,
    }
}

/// Computes the target point for a particle either along a part edge or orbiting it.
pub fn assembly_particle_target(
    seed: &AssemblyParticleSeed,
    frame: &AssemblyPartFrame,
    time: f64,
    gathered: bool,
) -> (f64, f64) {
    let center_x = frame.x + frame.width / 2.0;
    let center_y = frame.y + frame.height / 2.0;

    if gathered {
        let across = (seed.edge_position - 0.5)
            * if seed.edge % 2 == 1 {
                frame.height
            } else {
                frame.width
            };
        let depth = if seed.edge % 2 == 1 {
            frame.width / 2.0
        } else {
            frame.height / 2.0
        };
        let local_x = match seed.edge {
            1 => depth,
            3 => -depth,
            _ => across,
        };
        let local_y = match seed.edge {
            2 => depth,
            0 => -depth,
            _ => across,
        };
        let rotation = frame.rotation.to_radians();
        let cos = rotation.cos();
        let sin = rotation.sin();
        (
            center_x + local_x * cos - local_y * sin,
            center_y + local_x * sin + local_y * cos,
        )
    } else {
        let angle = seed.phase + time * seed.speed + frame.rotation.to_radians();
        let breath = (time * 0.9 + seed.phase).sin() * 3.0;
        let local_x = angle.cos() * (frame.width * 0.54 + seed.orbit + breath);
        let local_y = angle.sin() * (frame.height * 0.54 + seed.orbit * 0.7 + breath);
        (center_x + local_x, center_y + local_y)
    }
}

/// Advances a particle with damped spring motion and bounded frame delta.
pub fn advance_assembly_particle(
    state: &AssemblyParticleMotion,
    target: (f64, f64, f64),
    dt: f64,
    gathered: bool,
) -> AssemblyParticleMotion {
    let step = dt.clamp(0.0, 0.034);
    let spring = if gathered { 34.0 } else { 14.0 };
    let damping = (-(if gathered { 8.5 } else { 5.0 }) * step).exp();
    let vx = (state.vx + (target.0 - state.x) * spring * step) * damping;
    let vy = (state.vy + (target.1 - state.y) * spring * step) * damping;
    let fade = (step * if gathered { 5.0 } else { 3.0 }).min(1.0);
    AssemblyParticleMotion {
        x: state.x + vx * step,
        y: state.y + vy * step,
        vx,
        vy,
        alpha: state.alpha + (target.2 - state.alpha) * fade,
    }
}

const DEFAULT_STAGE_WIDTH: f64 = 360.0;
const STAGE_WIDTH_TIERS: [f64; 11] = [
    240.0, 280.0, 320.0, 356.0, 360.0, 400.0, 440.0, 480.0, 560.0, 640.0, 680.0,
];

/// Buckets observed container width to layout breakpoint tiers matching `organism_geometry`.
fn bucket_stage_width(raw: f64) -> f64 {
    if !raw.is_finite() {
        return DEFAULT_STAGE_WIDTH;
    }
    if raw <= STAGE_WIDTH_TIERS[0] {
        return STAGE_WIDTH_TIERS[0];
    }
    STAGE_WIDTH_TIERS
        .iter()
        .copied()
        .rev()
        .find(|&tier| tier <= raw)
        .unwrap_or(STAGE_WIDTH_TIERS[0])
}

/// Clamps focus session duration to `1..=86400` seconds, defaulting non-finite values to `1500`.
pub fn normalize_focus_duration(value: f64) -> u32 {
    if value.is_finite() {
        value.round().clamp(1.0, 86_400.0) as u32
    } else {
        1500
    }
}

/// Returns remaining whole seconds until `deadline` using elapsed wall time.
pub fn focus_seconds_remaining(deadline: f64, now: f64) -> u32 {
    if deadline.is_finite() && now.is_finite() {
        ((deadline - now) / 1000.0).ceil().max(0.0) as u32
    } else {
        0
    }
}

fn sample_messages() -> Vec<OrganismMessage> {
    vec![
        OrganismMessage::new(
            "sample-1",
            OrganismMessageFrom::Agent,
            "A little space for a good idea. What are we making?",
        ),
        OrganismMessage::new(
            "sample-2",
            OrganismMessageFrom::User,
            "Something useful, with a little personality.",
        ),
        OrganismMessage::new(
            "sample-3",
            OrganismMessageFrom::Agent,
            "That sounds like our kind of project. ✳",
        ),
    ]
}

fn default_tasks() -> Vec<OrganismItem> {
    vec![
        OrganismItem::new("brief", "Find the feeling")
            .with_description("Collect three good references")
            .with_icon(icons::COMPASS),
        OrganismItem::new("assets", "Make the first sketch")
            .with_description("Keep it loose. Keep it yours.")
            .with_icon(icons::PENCIL),
        OrganismItem::new("share", "Share a little progress")
            .with_description("A first draft is enough")
            .with_icon(icons::SEND),
    ]
}

fn default_destinations() -> Vec<OrganismItem> {
    vec![
        OrganismItem::new("home", "Home")
            .with_description("Your place to begin")
            .with_icon(icons::HOUSE),
        OrganismItem::new("files", "Files")
            .with_description("The useful things, together")
            .with_icon(icons::FOLDER),
        OrganismItem::new("inbox", "Inbox")
            .with_description("A little room for new ideas")
            .with_icon(icons::INBOX),
    ]
}

fn default_participants() -> Vec<OrganismParticipant> {
    vec![
        OrganismParticipant::new("Mia Kim", "MK"),
        OrganismParticipant::new("Noor Ali", "NA"),
        OrganismParticipant::new("You", "Y"),
    ]
}

const fn tone_to_avatar_variant(tone: AssemblyPartTone) -> AvatarVariant {
    match tone {
        AssemblyPartTone::Blue => AvatarVariant::Blue,
        AssemblyPartTone::Yellow => AvatarVariant::Yellow,
        AssemblyPartTone::Pink => AvatarVariant::Pink,
        AssemblyPartTone::Olive => AvatarVariant::Olive,
    }
}

fn epoch_now_ms() -> f64 {
    #[cfg(target_arch = "wasm32")]
    {
        js_sys::Date::now()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        0.0
    }
}

struct ParticleRuntimeInner {
    host: HtmlElement,
    canvas: HtmlCanvasElement,
    context: CanvasRenderingContext2d,
    width: f64,
    height: f64,
    last_pixel_ratio: Option<f64>,
    count: usize,
    assembled: bool,
    settled: bool,
    playing: bool,
    previous_time: f64,
    parts: Vec<(String, HtmlElement)>,
    part_slots: Vec<Option<usize>>,
    fallback_frames: Vec<Option<AssemblyPartFrame>>,
    pose_table: AssemblyPoseTable,
    last_topology_version: u64,
    particles: Vec<Particle>,
    staged: Vec<StagedParticle>,
    palette: Vec<String>,
    ticker: Rc<RefCell<Option<frame::Ticker>>>,
}

impl ParticleRuntimeInner {
    fn sync_pose_bindings(&mut self) {
        self.last_topology_version = self.pose_table.topology_version();
        self.part_slots.clear();
        self.fallback_frames.clear();
        for (id, el) in &self.parts {
            let slot = self.pose_table.find_slot(id);
            let fallback = if slot.is_none() {
                parse_inline_frame(el)
            } else {
                None
            };
            self.part_slots.push(slot);
            self.fallback_frames.push(fallback);
        }
        for particle in &mut self.particles {
            particle.pose_slot = self.part_slots.get(particle.part_index).copied().flatten();
        }
    }

    fn refresh_parts(&mut self) {
        let mut next = Vec::new();
        if let Ok(list) = self
            .host
            .query_selector_all(":scope > [data-assembly-part]")
        {
            for index in 0..list.length() {
                if let Some(node) = list.item(index)
                    && let Ok(el) = node.dyn_into::<HtmlElement>()
                {
                    let id = el
                        .get_attribute("data-assembly-part")
                        .filter(|s| !s.is_empty())
                        .unwrap_or_else(|| "part".to_owned());
                    next.push((id, el));
                }
            }
        }
        next.sort_by(|(left, _), (right, _)| left.cmp(right));
        self.parts = next;
        let part_count = self.parts.len().max(1);
        for (index, particle) in self.particles.iter_mut().enumerate() {
            let part_index = index % part_count;
            particle.part_index = part_index;
            let part_id = self
                .parts
                .get(part_index)
                .map_or("host", |(id, _)| id.as_str());
            if part_id != particle.part_id {
                particle.seed = assembly_particle_seed(part_id, index);
                particle.part_id = part_id.to_owned();
            }
        }
        self.sync_pose_bindings();
    }

    fn sync_particles(&mut self) {
        let desired = assembly_particle_count(self.count as f64, self.width);
        if self.particles.len() > desired {
            self.particles.truncate(desired);
        }
        let palette_len = self.palette.len().max(1);
        let part_count = self.parts.len().max(1);
        while self.particles.len() < desired {
            let index = self.particles.len();
            let part_index = index % part_count;
            let part_id = self
                .parts
                .get(part_index)
                .map_or("host", |(id, _)| id.as_str())
                .to_owned();
            let pose_slot = self.part_slots.get(part_index).copied().flatten();
            let seed = assembly_particle_seed(&part_id, index);
            let motion = AssemblyParticleMotion {
                x: self.width / 2.0 + seed.phase.cos() * seed.orbit,
                y: self.height / 2.0 + seed.phase.sin() * seed.orbit,
                vx: (seed.phase + std::f64::consts::FRAC_PI_2).cos() * 4.0,
                vy: (seed.phase + std::f64::consts::FRAC_PI_2).sin() * 4.0,
                alpha: 0.0,
            };
            let radius = 0.7 + unit(&format!("{part_id}:radius:{index}")) * 1.5;
            let color = hash(&format!("{part_id}:color:{index}")) as usize % palette_len;
            self.particles.push(Particle {
                seed,
                motion,
                part_id,
                part_index,
                pose_slot,
                radius,
                color,
            });
        }
        if self.staged.capacity() < desired {
            self.staged.reserve(desired - self.staged.capacity());
        }
    }

    fn read_palette(&mut self) {
        let Some(window) = dom::window() else { return };
        let Ok(Some(styles)) = window.get_computed_style(self.host.as_ref()) else {
            return;
        };
        let tokens = ["--v-pink", "--v-olive", "--v-blue", "--v-yellow"];
        self.palette = tokens
            .iter()
            .enumerate()
            .map(|(index, token)| {
                let value = styles
                    .get_property_value(token)
                    .unwrap_or_default()
                    .trim()
                    .to_owned();
                if value.is_empty() {
                    FALLBACK_PALETTE[index].to_owned()
                } else {
                    value
                }
            })
            .collect();
    }

    fn resize(&mut self) {
        self.width = f64::from(self.host.client_width()).max(1.0);
        self.height = f64::from(self.host.client_height()).max(1.0);
        let pixel_ratio = dom::window().map_or(1.0, |w| w.device_pixel_ratio().clamp(1.0, 2.0));
        let next_w = (self.width * pixel_ratio).round() as u32;
        let next_h = (self.height * pixel_ratio).round() as u32;
        let ratio_changed = self.last_pixel_ratio.replace(pixel_ratio) != Some(pixel_ratio);
        if self.canvas.width() != next_w || self.canvas.height() != next_h || ratio_changed {
            self.canvas.set_width(next_w);
            self.canvas.set_height(next_h);
            let _ = self
                .context
                .set_transform(pixel_ratio, 0.0, 0.0, pixel_ratio, 0.0, 0.0);
        }
        let previous_count = self.particles.len();
        self.sync_particles();
        self.sync_pose_bindings();
        let now_seconds = dom::now() / 1000.0;
        let fallback_frames = &self.fallback_frames;
        let particles = &mut self.particles;
        self.pose_table.with_slots(|slots| {
            for particle in particles.iter_mut().skip(previous_count) {
                let frame = particle
                    .pose_slot
                    .and_then(|idx| slots.get(idx))
                    .and_then(Option::as_ref)
                    .map(|slot| &slot.pose)
                    .or_else(|| {
                        fallback_frames
                            .get(particle.part_index)
                            .and_then(Option::as_ref)
                    });
                if let Some(frame) = frame {
                    let (x, y) =
                        assembly_particle_target(&particle.seed, frame, now_seconds, false);
                    particle.motion.x = x;
                    particle.motion.y = y;
                }
            }
        });
    }

    fn draw(&mut self, time_ms: f64) -> bool {
        let dt = ((time_ms - self.previous_time) / 1000.0).clamp(0.0, 0.034);
        self.previous_time = time_ms;
        if self.pose_table.topology_version() != self.last_topology_version {
            self.sync_pose_bindings();
        }
        let gathered = self.assembled;
        let target_alpha = if gathered && self.settled {
            0.0
        } else if gathered {
            0.5
        } else {
            0.82
        };

        let stage_fallback = AssemblyPartFrame {
            x: self.width / 2.0,
            y: self.height / 2.0,
            width: 1.0,
            height: 1.0,
            rotation: 0.0,
        };
        let time_s = time_ms / 1000.0;
        self.staged.clear();
        {
            let fallback_frames = &self.fallback_frames;
            let particles = &mut self.particles;
            let staged = &mut self.staged;
            self.pose_table.with_slots(|slots| {
                for particle in particles.iter_mut() {
                    let part_frame = particle
                        .pose_slot
                        .and_then(|idx| slots.get(idx))
                        .and_then(Option::as_ref)
                        .map(|slot| &slot.pose)
                        .or_else(|| {
                            fallback_frames
                                .get(particle.part_index)
                                .and_then(Option::as_ref)
                        })
                        .unwrap_or(&stage_fallback);
                    let (tx, ty) =
                        assembly_particle_target(&particle.seed, part_frame, time_s, gathered);
                    particle.motion = advance_assembly_particle(
                        &particle.motion,
                        (tx, ty, target_alpha),
                        dt,
                        gathered,
                    );
                    if let Some(alpha_bucket) = quantize_particle_alpha(particle.motion.alpha) {
                        staged.push(StagedParticle {
                            bucket_key: stage_bucket_key(alpha_bucket, particle.color),
                            x: particle.motion.x,
                            y: particle.motion.y,
                            radius: particle.radius,
                        });
                    }
                }
            });
        }

        self.context.clear_rect(0.0, 0.0, self.width, self.height);
        if !self.staged.is_empty() {
            sort_staged_particles(&mut self.staged);
            let mut current_alpha: Option<u8> = None;
            let mut current_bucket: Option<u16> = None;
            let mut path_open = false;
            for p in &self.staged {
                let bucket = p.bucket_key;
                if current_bucket != Some(bucket) {
                    if path_open {
                        self.context.fill();
                    }
                    current_bucket = Some(bucket);
                    let alpha_bucket = (bucket >> 8) as u8;
                    if current_alpha != Some(alpha_bucket) {
                        current_alpha = Some(alpha_bucket);
                        self.context
                            .set_global_alpha(f64::from(alpha_bucket) * 0.02);
                    }
                    let color_idx = (bucket & 0xff) as usize;
                    if let Some(color) = self.palette.get(color_idx) {
                        self.context.set_fill_style_str(color);
                    }
                    self.context.begin_path();
                    path_open = true;
                }
                self.context.move_to(p.x + p.radius, p.y);
                let _ = self.context.arc(p.x, p.y, p.radius, 0.0, TAU);
            }
            if path_open {
                self.context.fill();
            }
            self.context.set_global_alpha(1.0);
        }

        self.playing && (!(gathered && self.settled) || !self.staged.is_empty())
    }

    fn clear(&self) {
        self.context.clear_rect(0.0, 0.0, self.width, self.height);
    }
}

struct ParticleRuntime {
    inner: Rc<RefCell<ParticleRuntimeInner>>,
    _resize: Option<dom::Resizes>,
    _parts: Option<dom::Mutations>,
    _theme: Option<dom::Mutations>,
}

impl ParticleRuntime {
    fn new(
        host: HtmlElement,
        canvas: HtmlCanvasElement,
        count: usize,
        pose_table: AssemblyPoseTable,
    ) -> Option<Self> {
        let context = canvas
            .get_context("2d")
            .ok()??
            .dyn_into::<CanvasRenderingContext2d>()
            .ok()?;
        let ticker = Rc::new(RefCell::new(None::<frame::Ticker>));
        let last_topology_version = pose_table.topology_version();
        let inner = Rc::new(RefCell::new(ParticleRuntimeInner {
            host: host.clone(),
            canvas,
            context,
            width: 1.0,
            height: 1.0,
            last_pixel_ratio: None,
            count,
            assembled: true,
            settled: false,
            playing: false,
            previous_time: dom::now(),
            parts: Vec::new(),
            part_slots: Vec::new(),
            fallback_frames: Vec::new(),
            pose_table,
            last_topology_version,
            particles: Vec::new(),
            staged: Vec::new(),
            palette: FALLBACK_PALETTE.iter().map(|s| (*s).to_owned()).collect(),
            ticker,
        }));
        {
            let mut guard = inner.borrow_mut();
            guard.refresh_parts();
            guard.read_palette();
            guard.resize();
        }

        let resize = dom::Resizes::new({
            let inner = inner.clone();
            move |_| {
                if let Ok(mut guard) = inner.try_borrow_mut() {
                    guard.resize();
                }
            }
        });
        if let Some(observer) = &resize {
            observer.observe(host.as_ref());
        }

        let parts = dom::Mutations::new({
            let inner = inner.clone();
            move |_| {
                let should_wake = if let Ok(mut guard) = inner.try_borrow_mut() {
                    guard.refresh_parts();
                    guard.sync_particles();
                    guard.playing
                } else {
                    false
                };
                if should_wake {
                    wake_runtime(&inner);
                }
            }
        });
        if let Some(observer) = &parts {
            observer.children(host.as_ref());
        }

        let theme = dom::Mutations::new({
            let inner = inner.clone();
            move |_| {
                let should_wake = if let Ok(mut guard) = inner.try_borrow_mut() {
                    guard.read_palette();
                    guard.playing
                } else {
                    false
                };
                if should_wake {
                    wake_runtime(&inner);
                }
            }
        });
        if let (Some(observer), Some(root)) = (&theme, dom::root()) {
            observer.attributes(root.as_ref(), &["data-mode", "data-skin", "style"]);
        }

        Some(Self {
            inner,
            _resize: resize,
            _parts: parts,
            _theme: theme,
        })
    }

    fn set_state(&self, assembled: bool, settled: bool) {
        let should_wake = {
            let mut guard = self.inner.borrow_mut();
            guard.assembled = assembled;
            guard.settled = settled;
            guard.playing
        };
        if should_wake {
            wake_runtime(&self.inner);
        }
    }

    fn set_playing(&self, playing: bool, clear: bool) {
        let ticker_slot = {
            let mut guard = self.inner.borrow_mut();
            guard.playing = playing;
            if clear {
                guard.clear();
            }
            guard.ticker.clone()
        };
        if playing {
            wake_runtime(&self.inner);
        } else {
            ticker_slot.borrow_mut().take();
        }
    }
}

impl Drop for ParticleRuntime {
    fn drop(&mut self) {
        if let Ok(mut guard) = self.inner.try_borrow_mut() {
            guard.playing = false;
            guard.ticker.borrow_mut().take();
            guard.canvas.set_width(1);
            guard.canvas.set_height(1);
        }
    }
}

fn wake_runtime(inner: &Rc<RefCell<ParticleRuntimeInner>>) {
    let ticker_slot = {
        let mut guard = inner.borrow_mut();
        if !guard.playing || guard.ticker.borrow().is_some() {
            return;
        }
        guard.previous_time = dom::now();
        guard.ticker.clone()
    };
    let loop_inner = inner.clone();
    let ticker = frame::repeat_late(move |time| {
        let keep_going = loop_inner
            .try_borrow_mut()
            .is_ok_and(|mut guard| guard.draw(time));
        if !keep_going && let Ok(guard) = loop_inner.try_borrow() {
            guard.ticker.borrow_mut().take();
        }
    });
    *ticker_slot.borrow_mut() = Some(ticker);
}

#[component]
fn AssemblyParticles(
    host: ReadSignal<Option<HtmlElement>>,
    assembled: ReadSignal<bool>,
    settled: ReadSignal<bool>,
    count: ReadSignal<usize>,
    stage_active: ReadSignal<bool>,
    pose_table: AssemblyPoseTable,
) -> Element {
    let mut canvas_el = use_signal(|| None::<HtmlCanvasElement>);
    let runtime: Rc<RefCell<Option<ParticleRuntime>>> = use_hook(|| Rc::new(RefCell::new(None)));
    let timing = use_choreography();

    let runtime_for_drop = Rc::clone(&runtime);
    use_drop(move || {
        let _ = runtime_for_drop.borrow_mut().take();
    });

    let runtime_for_create = Rc::clone(&runtime);
    use_effect(move || {
        let _ = runtime_for_create.borrow_mut().take();
        if !BROWSER {
            return;
        }
        let (Some(host_el), Some(canvas)) = (host(), canvas_el()) else {
            return;
        };
        let desired_count = count();
        let created = ParticleRuntime::new(host_el, canvas, desired_count, pose_table.clone());
        if let Some(ref active) = created {
            active.set_state(*assembled.peek(), *settled.peek());
            let quiet = timing.peek().quiet;
            active.set_playing(*stage_active.peek() && !quiet, quiet);
        }
        *runtime_for_create.borrow_mut() = created;
    });

    let runtime_for_state = Rc::clone(&runtime);
    use_effect(move || {
        let is_assembled = assembled();
        let is_settled = settled();
        if let Some(active) = runtime_for_state.borrow().as_ref() {
            active.set_state(is_assembled, is_settled);
        }
    });

    let runtime_for_play = Rc::clone(&runtime);
    use_effect(move || {
        let playing = stage_active() && !timing().quiet;
        let quiet = timing().quiet;
        if let Some(active) = runtime_for_play.borrow().as_ref() {
            active.set_playing(playing, quiet);
        }
    });

    let mount = use_callback(move |event: MountedEvent| {
        if !BROWSER {
            return;
        }
        let element = event
            .data()
            .downcast::<web_sys::Element>()
            .and_then(|el| el.clone().dyn_into::<HtmlCanvasElement>().ok());
        canvas_el.set(element);
    });

    rsx! {
        canvas {
            class: "v-assembly-particles",
            "aria-hidden": "true",
            "data-slot": "assembly-particles",
            style: "height:100%;inset:0;pointer-events:none;position:absolute;width:100%",
            onmounted: mount,
        }
    }
}

struct FocusClockGuard {
    timer: Rc<RefCell<Option<timer::Timer>>>,
    _visibility: Option<dom::Listener>,
}

impl Drop for FocusClockGuard {
    fn drop(&mut self) {
        self.timer.borrow_mut().take();
    }
}

fn start_focus_clock(tick: Callback<()>) -> FocusClockGuard {
    let slot = Rc::new(RefCell::new(None::<timer::Timer>));
    schedule_focus_tick(slot.clone(), tick);
    let visibility = dom::document().map(|doc| {
        dom::listen(&doc, "visibilitychange", move |_: web_sys::Event| {
            tick.call(());
        })
    });
    tick.call(());
    FocusClockGuard {
        timer: slot,
        _visibility: visibility,
    }
}

fn schedule_focus_tick(slot: Rc<RefCell<Option<timer::Timer>>>, tick: Callback<()>) {
    let weak_slot = Rc::downgrade(&slot);
    let timer = timer::after(250.0, move || {
        tick.call(());
        if let Some(slot) = weak_slot.upgrade() {
            schedule_focus_tick(slot, tick);
        }
    });
    *slot.borrow_mut() = Some(timer);
}

struct HeightDriver {
    lane: LiveLane,
    last_target: Cell<Option<f64>>,
}

impl HeightDriver {
    fn new(node: HtmlElement, initial: f64) -> Self {
        let last_written = Rc::new(Cell::new(initial));
        let written = Rc::clone(&last_written);
        let lane = LiveLane::new(initial, move |value| {
            if (value - written.get()).abs() < 0.05 {
                return;
            }
            written.set(value);
            node.style_to("height", &format!("{value}px"));
        });
        Self {
            lane,
            last_target: Cell::new(Some(initial)),
        }
    }

    fn apply(&self, target: f64, settled: bool, quiet: bool) {
        if quiet {
            if self.last_target.get() != Some(target) || (self.lane.get() - target).abs() >= 0.05 {
                self.last_target.set(Some(target));
                self.lane.stop();
                self.lane.jump(target);
            }
            return;
        }
        // Expand before parts arrive; keep outgoing taller bounds until every root settles.
        if target < self.lane.get() && !settled {
            return;
        }
        if (self.lane.get() - target).abs() < 0.05 && self.last_target.get() == Some(target) {
            return;
        }
        if self.last_target.get() == Some(target) {
            return;
        }
        self.last_target.set(Some(target));
        self.lane.to(
            target,
            Transition::tween(0.55, choreography::ease::ENTER),
            || {},
        );
    }
}

/// Six distinct compositions; switching kinds keeps each composition's real native roots and state.
#[component]
pub fn OrganismComposition(
    /// Which composition layout to render.
    #[props(default)]
    kind: OrganismKind,
    /// When `false`, separates native roots into floating silhouettes. Quiet mode stays usable.
    #[props(default = true)]
    assembled: bool,
    /// Decorative particle seed count for an assembly scene. Zero leaves a plain composition.
    #[props(default)]
    particle_count: usize,
    /// Optional title override.
    #[props(into)]
    name: Option<String>,
    /// Optional description override.
    #[props(into)]
    description: Option<String>,
    /// Fallback initials for the profile avatar.
    #[props(default = "AR".to_owned(), into)]
    initials: String,
    /// Up to four task or dock items.
    items: Option<Vec<OrganismItem>>,
    /// Local focus session length, clamped to `1..=86400` seconds. Changing it resets the session.
    #[props(default = 1500.0)]
    duration_seconds: f64,
    /// Date label shown on [`OrganismKind::Invite`].
    #[props(default = "Friday, 18 September".to_owned(), into)]
    invite_date: String,
    /// Time label shown on [`OrganismKind::Invite`].
    #[props(default = "15:00–16:00".to_owned(), into)]
    invite_time: String,
    /// Location label shown on [`OrganismKind::Invite`].
    #[props(default = "The studio · online".to_owned(), into)]
    invite_location: String,
    /// Up to four participants shown on [`OrganismKind::Invite`].
    participants: Option<Vec<OrganismParticipant>>,
    /// Controlled composition state.
    #[props(default)]
    state: ReadSignal<Option<OrganismState>>,
    /// Initial state when uncontrolled.
    default_state: Option<OrganismState>,
    /// Called whenever local state changes.
    on_state_change: Option<EventHandler<OrganismState>>,
    /// Called for every user or timer action.
    on_action: Option<EventHandler<OrganismAction>>,
    /// Called whenever settled visibility changes.
    on_settled_change: Option<EventHandler<bool>>,
    #[props(extends = GlobalAttributes, extends = section)] attributes: Vec<Attribute>,
) -> Element {
    let pose_table = use_hook(AssemblyPoseTable::new);
    use_context_provider(|| pose_table.clone());
    let mut host = use_signal(|| None::<HtmlElement>);
    let mut composer_input = use_signal(|| None::<HtmlElement>);
    let mut width = use_signal(|| DEFAULT_STAGE_WIDTH);
    let mut local = use_signal(|| default_state.clone().unwrap_or_default());
    let mut serial = use_hook(|| CopyValue::new(0_u64));
    let mut focus_composer_pending = use_hook(|| CopyValue::new(false));
    let mut latest_state = use_hook(|| CopyValue::new(OrganismState::default()));
    let mut latest_controlled = use_hook(|| CopyValue::new(false));
    let mut latest_on_state_change = use_hook(|| CopyValue::new(on_state_change));
    let mut latest_on_action = use_hook(|| CopyValue::new(on_action));
    let mut latest_kind = use_hook(|| CopyValue::new(kind));
    let mut focus_complete_fired = use_hook(|| CopyValue::new(false));
    let mut message_prefix = use_hook(|| CopyValue::new(String::from("msg")));
    use_hook(|| {
        static NEXT_ID: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(1);
        let id = NEXT_ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        message_prefix.set(format!("organism-msg-{id}"));
    });

    let duration = normalize_focus_duration(duration_seconds);
    let mut previous_duration = use_hook(|| CopyValue::new(duration));

    let controlled_value = state();
    let current_state = match &controlled_value {
        Some(value) => value.clone(),
        None => local(),
    };
    latest_state.set(current_state.clone());
    latest_controlled.set(controlled_value.is_some());
    latest_on_state_change.set(on_state_change);
    latest_on_action.set(on_action);
    latest_kind.set(kind);

    let remaining = current_state
        .focus_remaining_seconds
        .unwrap_or(duration)
        .min(duration);

    let timing = use_choreography();
    let quiet = timing().quiet;
    let (vis_mount, stage) = use_motion_visibility();
    let stage_active = use_memo(move || {
        let s = stage();
        s.enabled && s.in_view
    });
    let scattered = !assembled && !quiet;

    let available: Vec<OrganismItem> = items
        .unwrap_or_else(|| {
            if kind == OrganismKind::Dock {
                default_destinations()
            } else {
                default_tasks()
            }
        })
        .into_iter()
        .take(4)
        .collect();

    let stage_width = width();
    let geometry_options = AssemblyGeometryOptions {
        profile_composer: current_state.profile_composer,
        item_count: Some(available.len() as f64),
    };
    let geo_kind = kind.to_geometry_kind();
    let geometry = organism_geometry(geo_kind, stage_width, scattered, geometry_options);
    let origins = organism_geometry(geo_kind, stage_width, true, geometry_options);
    let initial_height = use_hook(|| geometry.height);

    let ids: Vec<AssemblyPartId> = geometry.parts.iter().map(|(id, _)| *id).collect();
    let geometry_key = geometry
        .parts
        .iter()
        .map(|(id, rect)| {
            format!(
                "{id}:{:.2},{:.2},{:.2},{:.2},{:.2}",
                rect.x, rect.y, rect.width, rect.height, rect.rotate
            )
        })
        .collect::<Vec<_>>()
        .join(";");
    let target_sig = format!("{}|{stage_width}|{scattered}|{geometry_key}", kind.as_str());
    let mut last_target_sig = use_hook(|| CopyValue::new(String::new()));
    let mut target_version = use_hook(|| CopyValue::new(0_u64));
    let mut expected_ids = use_hook(|| CopyValue::new(Vec::<String>::new()));
    let mut rested = use_hook(|| CopyValue::new(BTreeMap::<String, u64>::new()));
    let mut settled_version = use_signal(|| 0_u64);
    let mut settle_frame = use_hook(|| CopyValue::new(None::<frame::Ticker>));
    let mut latest_quiet = use_hook(|| CopyValue::new(quiet));
    let mut latest_stage_active = use_hook(|| CopyValue::new(false));
    latest_quiet.set(quiet);
    latest_stage_active.set(stage_active());

    use_drop(move || {
        settle_frame.set(None);
    });

    if *last_target_sig.peek() != target_sig {
        last_target_sig.set(target_sig);
        let next = *target_version.peek() + 1;
        target_version.set(next);
        expected_ids.set(ids.iter().map(ToString::to_string).collect());
        settle_frame.set(None);
    }
    let version = *target_version.peek();

    let settled = quiet || settled_version() == version;
    let visible = !scattered && settled;

    let apply_state = use_callback(move |next: OrganismState| {
        latest_state.set(next.clone());
        if !*latest_controlled.peek() {
            local.set(next.clone());
        }
        if let Some(handler) = *latest_on_state_change.peek() {
            handler.call(next);
        }
    });

    let emit_action = use_callback(move |action: OrganismAction| {
        if let Some(handler) = *latest_on_action.peek() {
            handler.call(action);
        }
    });

    // Reset focus session when duration_seconds changes.
    use_effect(use_reactive((&duration,), move |(next_duration,)| {
        if *previous_duration.peek() == next_duration {
            return;
        }
        previous_duration.set(next_duration);
        let mut next = latest_state.peek().clone();
        next.focus_remaining_seconds = Some(next_duration);
        next.focus_running = false;
        next.focus_ends_at = None;
        apply_state.call(next);
    }));

    // Elapsed-time focus timer running only while kind == Focus and focus_running == true.
    let mut focus_guard = use_hook(|| CopyValue::new(None::<FocusClockGuard>));
    let focus_running = current_state.focus_running;
    let focus_ends_at = current_state.focus_ends_at;
    let focus_tick = use_callback(move |()| {
        let current = latest_state.peek().clone();
        if *latest_kind.peek() != OrganismKind::Focus || !current.focus_running {
            return;
        }
        let Some(deadline) = current.focus_ends_at else {
            return;
        };
        let seconds = focus_seconds_remaining(deadline, epoch_now_ms());
        if seconds == 0 {
            if *focus_complete_fired.peek() {
                return;
            }
            focus_complete_fired.set(true);
            let mut next = current;
            next.focus_remaining_seconds = Some(0);
            next.focus_running = false;
            next.focus_ends_at = None;
            next.notice = "Focus session complete.".to_owned();
            next.notice_kind = Some(OrganismKind::Focus);
            apply_state.call(next);
            emit_action.call(OrganismAction {
                kind: OrganismKind::Focus,
                action: OrganismActionKind::Complete,
                value: None,
                item: None,
                checked: None,
            });
        } else if current.focus_remaining_seconds != Some(seconds) {
            let mut next = current;
            next.focus_remaining_seconds = Some(seconds);
            apply_state.call(next);
        }
    });

    use_effect(use_reactive(
        (&kind, &focus_running, &focus_ends_at, &duration),
        move |(active_kind, running, ends_at, dur)| {
            focus_guard.set(None);
            if !BROWSER || active_kind != OrganismKind::Focus || !running {
                return;
            }
            focus_complete_fired.set(false);
            if ends_at.is_none() {
                let mut next = latest_state.peek().clone();
                let secs = next.focus_remaining_seconds.unwrap_or(dur);
                next.focus_ends_at = Some(epoch_now_ms() + f64::from(secs) * 1000.0);
                apply_state.call(next);
                return;
            }
            focus_guard.set(Some(start_focus_clock(focus_tick)));
        },
    ));

    // Stage height lane matching upstream's stageHeight MotionValue.
    let mut height_driver = use_hook(|| CopyValue::new(None::<HeightDriver>));
    let target_height = geometry.height;
    use_effect(use_reactive(
        (&target_height, &settled, &quiet),
        move |(next_height, is_settled, is_quiet)| {
            if !BROWSER {
                return;
            }
            let Some(el) = host() else { return };
            let mut guard = height_driver.write();
            let driver = guard.get_or_insert_with(|| HeightDriver::new(el, initial_height));
            driver.apply(next_height, is_settled, is_quiet);
        },
    ));

    // ResizeObserver for responsive container width.
    let mut resize_guard = use_hook(|| CopyValue::new(None::<dom::Resizes>));
    use_effect(move || {
        resize_guard.set(None);
        if !BROWSER {
            return;
        }
        let Some(el) = host() else { return };
        let observer = dom::Resizes::new(move |entries| {
            if let Some(&(w, _)) = entries.first()
                && w.is_finite()
                && w > 0.0
            {
                let bucketed = bucket_stage_width(w);
                if (*width.peek() - bucketed).abs() > 0.0 {
                    width.set(bucketed);
                }
            }
        });
        if let Some(observer) = observer {
            observer.observe(el.as_ref());
            resize_guard.set(Some(observer));
        }
    });

    // Shared gliding pill surface owns dock selection once settled.
    let mut dock_flow = use_hook(|| CopyValue::new(None::<FlowGroup>));
    use_effect(use_reactive(
        (&kind, &visible),
        move |(active_kind, is_visible)| {
            dock_flow.set(None);
            if !BROWSER || active_kind != OrganismKind::Dock || !is_visible {
                return;
            }
            let Some(el) = host() else { return };
            let group = flow_group::mount(
                el,
                FlowOptions {
                    kind: Some(FlowKind::Pill),
                    items: Some(r#"[data-assembly-part^="tool-"]"#),
                    active: Some(r#"[aria-pressed="true"]"#),
                },
            );
            dock_flow.set(group);
        },
    ));

    // Notify on_settled_change whenever settled visibility flips.
    let mut last_notified_visible = use_hook(|| CopyValue::new(None::<bool>));
    use_effect(use_reactive((&visible,), move |(is_visible,)| {
        if *last_notified_visible.peek() == Some(is_visible) {
            return;
        }
        last_notified_visible.set(Some(is_visible));
        if let Some(handler) = on_settled_change {
            handler.call(is_visible);
        }
    }));

    // Move focus to the profile note input once the expanded composer settles.
    let profile_composer_open = current_state.profile_composer;
    use_effect(use_reactive(
        (&visible, &profile_composer_open),
        move |(is_visible, is_open)| {
            if BROWSER
                && is_visible
                && is_open
                && *focus_composer_pending.peek()
                && let Some(input_el) = composer_input()
            {
                focus_composer_pending.set(false);
                let _ = input_el.focus();
            }
        },
    ));

    let section_mount = use_callback(move |event: MountedEvent| {
        vis_mount.call(event.clone());
        if !BROWSER {
            return;
        }
        let element = event
            .data()
            .downcast::<web_sys::Element>()
            .map(|el| el.clone().unchecked_into::<HtmlElement>());
        host.set(element);
    });

    let title = name
        .clone()
        .unwrap_or_else(|| kind.default_title().to_owned());
    let participant_list = participants.unwrap_or_else(default_participants);
    let complete_count = available
        .iter()
        .filter(|item| current_state.completed.contains(&item.id))
        .count();
    let progress_pct = if available.is_empty() {
        0
    } else {
        ((complete_count as f64 / available.len() as f64) * 100.0).round() as u32
    };

    let send_message = use_callback(move |()| {
        let active_kind = *latest_kind.peek();
        let current = latest_state.peek().clone();
        let text = current.draft.trim().to_owned();
        if text.is_empty() {
            return;
        }
        let next_serial = *serial.peek() + 1;
        serial.set(next_serial);
        let msg_id = format!("{}-{next_serial}", message_prefix.peek());
        let mut next = current;
        next.draft.clear();
        next.messages.push(OrganismMessage::new(
            msg_id,
            OrganismMessageFrom::User,
            text.clone(),
        ));
        next.notice = if active_kind == OrganismKind::Profile {
            "Note saved".to_owned()
        } else {
            "Message added to this page.".to_owned()
        };
        next.notice_kind = Some(active_kind);
        apply_state.call(next);
        emit_action.call(OrganismAction {
            kind: active_kind,
            action: OrganismActionKind::Send,
            value: Some(text),
            item: None,
            checked: None,
        });
    });

    let handle_focus_action = use_callback(move |action: OrganismActionKind| {
        let current = latest_state.peek().clone();
        let current_remaining = current
            .focus_remaining_seconds
            .unwrap_or(duration)
            .min(duration);
        let mut next = current;
        match action {
            OrganismActionKind::Start => {
                let secs = if current_remaining == 0 {
                    duration
                } else {
                    current_remaining
                };
                next.focus_running = true;
                next.focus_remaining_seconds = Some(secs);
                next.focus_ends_at = Some(epoch_now_ms() + f64::from(secs) * 1000.0);
                next.notice.clear();
                next.notice_kind = Some(OrganismKind::Focus);
            }
            OrganismActionKind::Pause => {
                next.focus_running = false;
                let left = next.focus_ends_at.map_or(current_remaining, |deadline| {
                    focus_seconds_remaining(deadline, epoch_now_ms())
                });
                next.focus_remaining_seconds = Some(left);
                next.focus_ends_at = None;
            }
            OrganismActionKind::Reset => {
                next.focus_running = false;
                next.focus_remaining_seconds = Some(duration);
                next.focus_ends_at = None;
                next.notice.clear();
                next.notice_kind = Some(OrganismKind::Focus);
            }
            _ => return,
        }
        apply_state.call(next);
        emit_action.call(OrganismAction {
            kind: OrganismKind::Focus,
            action,
            value: None,
            item: None,
            checked: None,
        });
    });

    let handle_rsvp = use_callback(move |choice: OrganismRsvp| {
        let mut next = latest_state.peek().clone();
        next.rsvp = Some(choice);
        next.notice = match choice {
            OrganismRsvp::Yes => "RSVP: yes. Kept on this page.".to_owned(),
            OrganismRsvp::No => "RSVP: no. Kept on this page.".to_owned(),
        };
        next.notice_kind = Some(OrganismKind::Invite);
        apply_state.call(next);
        emit_action.call(OrganismAction {
            kind: OrganismKind::Invite,
            action: OrganismActionKind::Rsvp,
            value: Some(choice.as_str().to_owned()),
            item: None,
            checked: Some(choice == OrganismRsvp::Yes),
        });
    });

    let part_meta = |id: AssemblyPartId| -> Option<(
        AssemblyRect,
        Option<AssemblyRect>,
        usize,
        bool,
        AssemblyPartTone,
    )> {
        let rect = *geometry.get(id)?;
        let from = (!quiet).then(|| origins.get(id).copied()).flatten();
        let idx = ids.iter().position(|part_id| *part_id == id).unwrap_or(0);
        let ready = !scattered && settled;
        let tone = TONES[idx % TONES.len()];
        Some((rect, from, idx, ready, tone))
    };

    let make_on_rest = |id: AssemblyPartId| {
        let key = id.to_string();
        move |()| {
            let active_version = *target_version.peek();
            if *settled_version.peek() == active_version {
                return;
            }
            let all_rested = {
                let mut map = rested.write();
                if map.get(&key) == Some(&active_version) {
                    return;
                }
                map.insert(key.clone(), active_version);
                expected_ids
                    .peek()
                    .iter()
                    .all(|part_id| map.get(part_id) == Some(&active_version))
            };
            if !all_rested {
                return;
            }
            // Wait one animation frame when settling live motion on-screen so each part's cleared
            // `transform: none` commits under `data-assembly-released="false"` (`transition: none`)
            // without forcing synchronous `getComputedStyle` flushes during the gather tail.
            if !BROWSER || *latest_quiet.peek() || !*latest_stage_active.peek() {
                settle_frame.set(None);
                settled_version.set(active_version);
                return;
            }
            let ticker = frame::repeat_clock(move |_| {
                let mut settle_frame = settle_frame;
                let mut settled_version = settled_version;
                if let Ok(mut slot) = settle_frame.try_write() {
                    *slot = None;
                }
                if *target_version.peek() == active_version
                    && *settled_version.peek() != active_version
                    && let Ok(mut sv) = settled_version.try_write()
                {
                    *sv = active_version;
                }
            });
            settle_frame.set(Some(ticker));
        }
    };

    let contour_for = |id: AssemblyPartId| -> AssemblyContour {
        if scattered {
            floating_contour(&id.to_string())
        } else if id == AssemblyPartId::Avatar {
            AssemblyContour::Circle
        } else {
            AssemblyContour::Rounded
        }
    };

    let radius_for = |id: AssemblyPartId| -> f64 {
        if matches!(id, AssemblyPartId::Badge | AssemblyPartId::Composer) {
            24.0
        } else {
            18.0
        }
    };

    let delay_for = |idx: usize| -> f64 { if scattered { 0.0 } else { idx as f64 * 0.035 } };

    let send_confirmed = kind == OrganismKind::Chat
        && current_state.notice_kind == Some(OrganismKind::Chat)
        && current_state.notice == "Message added to this page.";

    let render_composer = || -> Element {
        let Some((rect, from, idx, ready, tone)) = part_meta(AssemblyPartId::Composer) else {
            return VNode::empty();
        };
        let id = AssemblyPartId::Composer;
        let is_profile = kind == OrganismKind::Profile;
        let draft_value = current_state.draft.clone();
        let send_disabled = draft_value.trim().is_empty();
        let aria_label = if is_profile {
            "Write a note"
        } else {
            "Your message"
        };
        let placeholder = if is_profile {
            "A little hello…"
        } else {
            "Add your thought…"
        };
        let button_label = if is_profile {
            "Save note"
        } else {
            "Send message"
        };
        let floating = scattered && stage_active();
        let immediate = quiet || !stage_active();

        rsx! {
            AssemblyPart {
                identity: id.to_string(),
                transition_key: version.to_string(),
                rect,
                from,
                from_contour: floating_contour(&id.to_string()),
                contour: contour_for(id),
                radius: radius_for(id),
                tone,
                delay: delay_for(idx),
                reveal: ready,
                interactive: ready,
                release: ready,
                floating,
                immediate,
                on_rest: make_on_rest(id),
                r#as: move |slot: Slot| {
                    rsx! {
                        InputGroup {
                            class: "v-organism__composer",
                            attributes: slot.attributes,
                            {slot.children}
                        }
                    }
                },
                InputGroupInput {
                    class: "v-assembly-content",
                    "aria-label": aria_label,
                    placeholder,
                    value: draft_value,
                    attributes: attributes!(input {
                        onmounted: move |event: MountedEvent| {
                            if !BROWSER {
                                return;
                            }
                            let el = event
                                .data()
                                .downcast::<web_sys::Element>()
                                .map(|node| node.clone().unchecked_into::<HtmlElement>());
                            composer_input.set(el);
                        },
                    }),
                    oninput: move |event: FormEvent| {
                        let mut next = latest_state.peek().clone();
                        next.draft = event.value();
                        if *latest_kind.peek() == OrganismKind::Chat {
                            next.notice.clear();
                        }
                        apply_state.call(next);
                    },
                    onkeydown: move |event: KeyboardEvent| {
                        if event.key() == Key::Enter && !event.is_composing() {
                            event.prevent_default();
                            send_message.call(());
                        }
                    },
                }
                InputGroupButton {
                    class: "v-assembly-content",
                    "aria-label": button_label,
                    disabled: send_disabled,
                    onclick: move |_| send_message.call(()),
                    if kind == OrganismKind::Chat {
                        AnimatedIcon {
                            icon: if send_confirmed {
                                icons::CHECK
                            } else {
                                icons::ARROW_UP
                            },
                            preset: if send_confirmed {
                                IconMotion::Validation
                            } else {
                                IconMotion::Draw
                            },
                        }
                    } else {
                        Icon { icon: icons::ARROW_UP }
                    }
                }
            }
        }
    };

    let floating_now = scattered && stage_active();
    let immediate_now = quiet || !stage_active();

    let surface_part = part_meta(AssemblyPartId::Surface).map(|(rect, from, idx, ready, tone)| {
        let id = AssemblyPartId::Surface;
        rsx! {
            AssemblyPart {
                identity: id.to_string(),
                transition_key: version.to_string(),
                rect,
                from,
                from_contour: floating_contour(&id.to_string()),
                contour: contour_for(id),
                radius: radius_for(id),
                tone,
                delay: delay_for(idx),
                reveal: ready,
                interactive: false,
                release: ready,
                floating: floating_now,
                immediate: immediate_now,
                on_rest: make_on_rest(id),
                r#as: move |slot: Slot| {
                    rsx! {
                        Card {
                            class: "v-organism__surface",
                            "aria-hidden": "true",
                            attributes: slot.attributes,
                            {slot.children}
                        }
                    }
                },
            }
        }
    });

    let section_class = if kind == OrganismKind::Dock {
        "v-organism v-seg"
    } else {
        "v-organism"
    };
    let mut base = attributes!(section {
        class: section_class,
        "data-slot": "organism-composition",
        "data-kind": kind.as_str(),
        "data-particle-count": particle_count.to_string(),
        "data-assembled": if scattered { "false" } else { "true" },
        "data-settled": if settled { "true" } else { "false" },
        "aria-label": title.clone(),
        onmounted: section_mount,
    });
    base.push(style("height", format!("{initial_height}px")));

    let notice_text = if current_state.notice_kind == Some(kind) {
        current_state.notice.as_str()
    } else {
        ""
    };

    let section_attrs = merge(vec![base, attributes]);

    rsx! {
        section { ..section_attrs,
            {surface_part}

            match kind {
                OrganismKind::Profile => rsx! {
                    if let Some((rect, from, idx, ready, tone)) = part_meta(AssemblyPartId::Cover) {
                        AssemblyPart {
                            identity: "cover",
                            transition_key: version.to_string(),
                            rect,
                            from,
                            from_contour: floating_contour("cover"),
                            contour: contour_for(AssemblyPartId::Cover),
                            radius: radius_for(AssemblyPartId::Cover),
                            tone,
                            delay: delay_for(idx),
                            reveal: ready,
                            interactive: false,
                            release: ready,
                            floating: floating_now,
                            immediate: immediate_now,
                            on_rest: make_on_rest(AssemblyPartId::Cover),
                            r#as: move |slot: Slot| rsx! {
                                Card {
                                    variant: CardVariant::Blue,
                                    class: "v-organism__cover",
                                    "aria-hidden": "true",
                                    attributes: slot.attributes,
                                    {slot.children}
                                }
                            },
                            CardContent { class: "v-assembly-content v-organism__cover-art",
                                Shape { name: ShapeName::Daisy12 }
                                Shape { name: ShapeName::RibbonSoft }
                                Shape { name: ShapeName::CloverSoft }
                            }
                        }
                    }
                    if let Some((rect, from, idx, ready, tone)) = part_meta(AssemblyPartId::Avatar) {
                        AssemblyPart {
                            identity: "avatar",
                            transition_key: version.to_string(),
                            rect,
                            from,
                            from_contour: floating_contour("avatar"),
                            contour: contour_for(AssemblyPartId::Avatar),
                            radius: radius_for(AssemblyPartId::Avatar),
                            tone,
                            delay: delay_for(idx),
                            reveal: ready,
                            interactive: ready,
                            release: ready,
                            floating: floating_now,
                            immediate: immediate_now,
                            on_rest: make_on_rest(AssemblyPartId::Avatar),
                            r#as: move |slot: Slot| rsx! {
                                Avatar {
                                    variant: AvatarVariant::Yellow,
                                    class: "v-organism__avatar",
                                    attributes: slot.attributes,
                                    {slot.children}
                                }
                            },
                            AvatarFallback { class: "v-assembly-content", "{initials}" }
                        }
                    }
                    if let Some((rect, from, idx, ready, tone)) = part_meta(AssemblyPartId::Badge) {
                        AssemblyPart {
                            identity: "badge",
                            transition_key: version.to_string(),
                            rect,
                            from,
                            from_contour: floating_contour("badge"),
                            contour: contour_for(AssemblyPartId::Badge),
                            radius: radius_for(AssemblyPartId::Badge),
                            tone,
                            delay: delay_for(idx),
                            reveal: ready,
                            interactive: ready,
                            release: ready,
                            floating: floating_now,
                            immediate: immediate_now,
                            on_rest: make_on_rest(AssemblyPartId::Badge),
                            r#as: move |slot: Slot| rsx! {
                                Badge {
                                    variant: BadgeVariant::Olive,
                                    attributes: slot.attributes,
                                    {slot.children}
                                }
                            },
                            span { class: "v-assembly-content", "Independent" }
                        }
                    }
                    if let Some((rect, from, idx, ready, tone)) = part_meta(AssemblyPartId::Identity) {
                        AssemblyPart {
                            identity: "identity",
                            transition_key: version.to_string(),
                            rect,
                            from,
                            from_contour: floating_contour("identity"),
                            contour: contour_for(AssemblyPartId::Identity),
                            radius: radius_for(AssemblyPartId::Identity),
                            tone,
                            delay: delay_for(idx),
                            reveal: ready,
                            interactive: ready,
                            release: ready,
                            floating: floating_now,
                            immediate: immediate_now,
                            on_rest: make_on_rest(AssemblyPartId::Identity),
                            r#as: move |slot: Slot| rsx! {
                                CardHeader {
                                    class: "v-organism__identity",
                                    attributes: slot.attributes,
                                    {slot.children}
                                }
                            },
                            CardContent { class: "v-assembly-content",
                                CardTitle { "{title}" }
                                CardDescription {
                                    "{description.clone().unwrap_or_else(|| \"Making useful things feel human.\".to_owned())}"
                                }
                            }
                        }
                    }
                    if let Some((rect, from, idx, ready, tone)) = part_meta(AssemblyPartId::Stats) {
                        AssemblyPart {
                            identity: "stats",
                            transition_key: version.to_string(),
                            rect,
                            from,
                            from_contour: floating_contour("stats"),
                            contour: contour_for(AssemblyPartId::Stats),
                            radius: radius_for(AssemblyPartId::Stats),
                            tone,
                            delay: delay_for(idx),
                            reveal: ready,
                            interactive: ready,
                            release: ready,
                            floating: floating_now,
                            immediate: immediate_now,
                            on_rest: make_on_rest(AssemblyPartId::Stats),
                            r#as: move |slot: Slot| rsx! {
                                CardContent {
                                    class: "v-organism__stats",
                                    attributes: slot.attributes,
                                    {slot.children}
                                }
                            },
                            span { class: "v-assembly-content",
                                b { "12" }
                                Meta { "collections" }
                            }
                            span { class: "v-assembly-content",
                                b { "08" }
                                Meta { "projects" }
                            }
                            span { class: "v-assembly-content",
                                Icon { icon: icons::COMPASS }
                                Meta { "Everywhere" }
                            }
                        }
                    }
                    if let Some((rect, from, idx, ready, tone)) = part_meta(AssemblyPartId::Primary) {
                        AssemblyPart {
                            identity: "primary",
                            transition_key: version.to_string(),
                            rect,
                            from,
                            from_contour: floating_contour("primary"),
                            contour: contour_for(AssemblyPartId::Primary),
                            radius: radius_for(AssemblyPartId::Primary),
                            tone,
                            delay: delay_for(idx),
                            reveal: ready,
                            interactive: ready,
                            release: ready,
                            floating: floating_now,
                            immediate: immediate_now,
                            on_rest: make_on_rest(AssemblyPartId::Primary),
                            r#as: move |slot: Slot| {
                                let mut attrs = slot.attributes;
                                attrs.push(Attribute::new(
                                    "aria-pressed",
                                    if current_state.following { "true" } else { "false" },
                                    None,
                                    false,
                                ));
                                rsx! {
                                    Button {
                                        variant: ButtonVariant::Accent,
                                        onclick: move |_| {
                                            let mut next = latest_state.peek().clone();
                                            let checked = !next.following;
                                            next.following = checked;
                                            apply_state.call(next);
                                            emit_action.call(OrganismAction {
                                                kind: OrganismKind::Profile,
                                                action: OrganismActionKind::Follow,
                                                value: None,
                                                item: None,
                                                checked: Some(checked),
                                            });
                                        },
                                        attributes: attrs,
                                        {slot.children}
                                    }
                                }
                            },
                            span { class: "v-assembly-content v-organism__button-label",
                                Icon {
                                    icon: if current_state.following {
                                        icons::CHECK
                                    } else {
                                        icons::PLUS
                                    },
                                }
                                if current_state.following { "Following" } else { "Follow" }
                            }
                        }
                    }
                    if let Some((rect, from, idx, ready, tone)) = part_meta(AssemblyPartId::Secondary) {
                        AssemblyPart {
                            identity: "secondary",
                            transition_key: version.to_string(),
                            rect,
                            from,
                            from_contour: floating_contour("secondary"),
                            contour: contour_for(AssemblyPartId::Secondary),
                            radius: radius_for(AssemblyPartId::Secondary),
                            tone,
                            delay: delay_for(idx),
                            reveal: ready,
                            interactive: ready,
                            release: ready,
                            floating: floating_now,
                            immediate: immediate_now,
                            on_rest: make_on_rest(AssemblyPartId::Secondary),
                            r#as: move |slot: Slot| {
                                let mut attrs = slot.attributes;
                                attrs.push(Attribute::new(
                                    "aria-expanded",
                                    if current_state.profile_composer { "true" } else { "false" },
                                    None,
                                    false,
                                ));
                                rsx! {
                                    Button {
                                        variant: ButtonVariant::Secondary,
                                        onclick: move |_| {
                                            let mut next = latest_state.peek().clone();
                                            let checked = !next.profile_composer;
                                            focus_composer_pending.set(checked);
                                            next.profile_composer = checked;
                                            apply_state.call(next);
                                            emit_action.call(OrganismAction {
                                                kind: OrganismKind::Profile,
                                                action: OrganismActionKind::Message,
                                                value: None,
                                                item: None,
                                                checked: Some(checked),
                                            });
                                        },
                                        attributes: attrs,
                                        {slot.children}
                                    }
                                }
                            },
                            span { class: "v-assembly-content v-organism__button-label",
                                Icon { icon: icons::MESSAGE_CIRCLE }
                                "Message"
                            }
                        }
                    }
                    if let Some((rect, from, idx, ready, tone)) = part_meta(AssemblyPartId::Save) {
                        AssemblyPart {
                            identity: "save",
                            transition_key: version.to_string(),
                            rect,
                            from,
                            from_contour: floating_contour("save"),
                            contour: contour_for(AssemblyPartId::Save),
                            radius: radius_for(AssemblyPartId::Save),
                            tone,
                            delay: delay_for(idx),
                            reveal: ready,
                            interactive: ready,
                            release: ready,
                            floating: floating_now,
                            immediate: immediate_now,
                            on_rest: make_on_rest(AssemblyPartId::Save),
                            r#as: move |slot: Slot| {
                                let mut attrs = slot.attributes;
                                attrs.push(Attribute::new("aria-label", "Save profile", None, false));
                                attrs.push(Attribute::new(
                                    "aria-pressed",
                                    if current_state.saved { "true" } else { "false" },
                                    None,
                                    false,
                                ));
                                rsx! {
                                    IconButton {
                                        variant: IconButtonVariant::Cream,
                                        size: IconButtonSize::Sm,
                                        onclick: move |_| {
                                            let mut next = latest_state.peek().clone();
                                            let checked = !next.saved;
                                            next.saved = checked;
                                            apply_state.call(next);
                                            emit_action.call(OrganismAction {
                                                kind: OrganismKind::Profile,
                                                action: OrganismActionKind::Save,
                                                value: None,
                                                item: None,
                                                checked: Some(checked),
                                            });
                                        },
                                        attributes: attrs,
                                        {slot.children}
                                    }
                                }
                            },
                            Icon {
                                class: "v-assembly-content",
                                icon: if current_state.saved {
                                    icons::CHECK
                                } else {
                                    icons::BOOKMARK
                                },
                            }
                        }
                    }
                    if current_state.profile_composer {
                        {render_composer()}
                    }
                },
                OrganismKind::Dock => {
                    let caption_text = available
                        .iter()
                        .find(|item| item.id == current_state.selected)
                        .map(|item| {
                            item.description
                                .clone()
                                .unwrap_or_else(|| item.label.clone())
                        })
                        .unwrap_or_else(|| "Choose a tool to make it yours.".to_owned());
                    rsx! {
                        if let Some((rect, from, idx, ready, tone)) = part_meta(AssemblyPartId::Identity) {
                            AssemblyPart {
                                identity: "identity",
                                transition_key: version.to_string(),
                                rect,
                                from,
                                from_contour: floating_contour("identity"),
                                contour: contour_for(AssemblyPartId::Identity),
                                radius: radius_for(AssemblyPartId::Identity),
                                tone,
                                delay: delay_for(idx),
                                reveal: ready,
                                interactive: ready,
                                release: ready,
                                floating: floating_now,
                                immediate: immediate_now,
                                on_rest: make_on_rest(AssemblyPartId::Identity),
                                r#as: move |slot: Slot| rsx! {
                                    CardContent {
                                        class: "v-organism__dock-heading",
                                        attributes: slot.attributes,
                                        {slot.children}
                                    }
                                },
                                Meta { class: "v-assembly-content",
                                    "{name.clone().unwrap_or_else(|| \"YOUR EVERYDAY TOOLS\".to_owned())}"
                                }
                            }
                        }
                        if let Some((rect, from, idx, ready, tone)) = part_meta(AssemblyPartId::Avatar) {
                            AssemblyPart {
                                identity: "avatar",
                                transition_key: version.to_string(),
                                rect,
                                from,
                                from_contour: floating_contour("avatar"),
                                contour: contour_for(AssemblyPartId::Avatar),
                                radius: radius_for(AssemblyPartId::Avatar),
                                tone,
                                delay: delay_for(idx),
                                reveal: ready,
                                interactive: ready,
                                release: ready,
                                floating: floating_now,
                                immediate: immediate_now,
                                on_rest: make_on_rest(AssemblyPartId::Avatar),
                                r#as: move |slot: Slot| rsx! {
                                    Avatar {
                                        variant: AvatarVariant::Yellow,
                                        class: "v-organism__dock-spark",
                                        attributes: slot.attributes,
                                        {slot.children}
                                    }
                                },
                                AvatarFallback { class: "v-assembly-content",
                                    Shape { name: ShapeName::CloverSoft }
                                }
                            }
                        }
                        for (index, item) in available.iter().enumerate() {
                            if let Some((rect, from, idx, ready, tone)) = part_meta(AssemblyPartId::Tool(index)) {
                                {
                                    let id = AssemblyPartId::Tool(index);
                                    let id_str = id.to_string();
                                    let is_selected = current_state.selected == item.id;
                                    let item_for_click = item.clone();
                                    let label = item.label.clone();
                                    let icon = item.icon.unwrap_or(icons::CIRCLE);
                                    rsx! {
                                        AssemblyPart {
                                            key: "{id_str}",
                                            identity: id_str.clone(),
                                            transition_key: version.to_string(),
                                            rect,
                                            from,
                                            from_contour: floating_contour(&id_str),
                                            contour: contour_for(id),
                                            radius: radius_for(id),
                                            tone,
                                            delay: delay_for(idx),
                                            reveal: ready,
                                            interactive: ready,
                                            release: ready,
                                            floating: floating_now,
                                            immediate: immediate_now,
                                            on_rest: make_on_rest(id),
                                            r#as: move |slot: Slot| {
                                                let item_click = item_for_click.clone();
                                                let mut attrs = slot.attributes;
                                                attrs.push(Attribute::new("data-morph", "fill", None, false));
                                                attrs.push(Attribute::new("data-r", "19", None, false));
                                                attrs.push(Attribute::new("aria-label", label.clone(), None, false));
                                                attrs.push(Attribute::new(
                                                    "aria-pressed",
                                                    if is_selected { "true" } else { "false" },
                                                    None,
                                                    false,
                                                ));
                                                rsx! {
                                                    Button {
                                                        variant: if is_selected {
                                                            ButtonVariant::Secondary
                                                        } else {
                                                            ButtonVariant::Ghost
                                                        },
                                                        class: "v-organism__dock-tool",
                                                        onclick: move |_| {
                                                            let mut next = latest_state.peek().clone();
                                                            next.selected = item_click.id.clone();
                                                            apply_state.call(next);
                                                            emit_action.call(OrganismAction {
                                                                kind: OrganismKind::Dock,
                                                                action: OrganismActionKind::Select,
                                                                value: None,
                                                                item: Some(item_click.clone()),
                                                                checked: None,
                                                            });
                                                        },
                                                        attributes: attrs,
                                                        {slot.children}
                                                    }
                                                }
                                            },
                                            span { class: "v-assembly-content",
                                                AnimatedIcon { icon, size: IconSize::Lg }
                                                span {
                                                    class: "v-organism__tool-name",
                                                    title: "{item.label}",
                                                    "{item.label}"
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        if let Some((rect, from, idx, ready, tone)) = part_meta(AssemblyPartId::Caption) {
                            AssemblyPart {
                                identity: "caption",
                                transition_key: version.to_string(),
                                rect,
                                from,
                                from_contour: floating_contour("caption"),
                                contour: contour_for(AssemblyPartId::Caption),
                                radius: radius_for(AssemblyPartId::Caption),
                                tone,
                                delay: delay_for(idx),
                                reveal: ready,
                                interactive: ready,
                                release: ready,
                                floating: floating_now,
                                immediate: immediate_now,
                                on_rest: make_on_rest(AssemblyPartId::Caption),
                                r#as: move |slot: Slot| {
                                    let mut attrs = slot.attributes;
                                    attrs.push(Attribute::new("role", "status", None, false));
                                    rsx! {
                                        CardContent {
                                            class: "v-organism__dock-caption",
                                            attributes: attrs,
                                            {slot.children}
                                        }
                                    }
                                },
                                Meta { class: "v-assembly-content", "{caption_text}" }
                            }
                        }
                    }
                }
                OrganismKind::Chat => rsx! {
                    if let Some((rect, from, idx, ready, tone)) = part_meta(AssemblyPartId::Avatar) {
                        AssemblyPart {
                            identity: "avatar",
                            transition_key: version.to_string(),
                            rect,
                            from,
                            from_contour: floating_contour("avatar"),
                            contour: contour_for(AssemblyPartId::Avatar),
                            radius: radius_for(AssemblyPartId::Avatar),
                            tone,
                            delay: delay_for(idx),
                            reveal: ready,
                            interactive: ready,
                            release: ready,
                            floating: floating_now,
                            immediate: immediate_now,
                            on_rest: make_on_rest(AssemblyPartId::Avatar),
                            r#as: move |slot: Slot| rsx! {
                                Avatar {
                                    variant: AvatarVariant::Pink,
                                    class: "v-organism__chat-avatar",
                                    attributes: slot.attributes,
                                    {slot.children}
                                }
                            },
                            AvatarFallback { class: "v-assembly-content", "SJ" }
                        }
                    }
                    if let Some((rect, from, idx, ready, tone)) = part_meta(AssemblyPartId::Identity) {
                        AssemblyPart {
                            identity: "identity",
                            transition_key: version.to_string(),
                            rect,
                            from,
                            from_contour: floating_contour("identity"),
                            contour: contour_for(AssemblyPartId::Identity),
                            radius: radius_for(AssemblyPartId::Identity),
                            tone,
                            delay: delay_for(idx),
                            reveal: ready,
                            interactive: ready,
                            release: ready,
                            floating: floating_now,
                            immediate: immediate_now,
                            on_rest: make_on_rest(AssemblyPartId::Identity),
                            r#as: move |slot: Slot| rsx! {
                                CardHeader {
                                    class: "v-organism__identity v-organism__identity--chat",
                                    attributes: slot.attributes,
                                    {slot.children}
                                }
                            },
                            CardContent { class: "v-assembly-content",
                                CardTitle { "{title}" }
                                Meta {
                                    Shape { name: ShapeName::PebbleSoft }
                                    "Here for a good idea"
                                }
                            }
                        }
                    }
                    if let Some((rect, from, idx, ready, tone)) = part_meta(AssemblyPartId::Save) {
                        AssemblyPart {
                            identity: "save",
                            transition_key: version.to_string(),
                            rect,
                            from,
                            from_contour: floating_contour("save"),
                            contour: contour_for(AssemblyPartId::Save),
                            radius: radius_for(AssemblyPartId::Save),
                            tone,
                            delay: delay_for(idx),
                            reveal: ready,
                            interactive: ready,
                            release: ready,
                            floating: floating_now,
                            immediate: immediate_now,
                            on_rest: make_on_rest(AssemblyPartId::Save),
                            r#as: move |slot: Slot| {
                                let mut attrs = slot.attributes;
                                attrs.push(Attribute::new("aria-label", "Clear conversation", None, false));
                                rsx! {
                                    IconButton {
                                        variant: IconButtonVariant::Cream,
                                        size: IconButtonSize::Sm,
                                        onclick: move |_| {
                                            let mut next = latest_state.peek().clone();
                                            next.messages.clear();
                                            next.notice.clear();
                                            apply_state.call(next);
                                            emit_action.call(OrganismAction {
                                                kind: OrganismKind::Chat,
                                                action: OrganismActionKind::Clear,
                                                value: None,
                                                item: None,
                                                checked: None,
                                            });
                                        },
                                        attributes: attrs,
                                        {slot.children}
                                    }
                                }
                            },
                            span { class: "v-assembly-content",
                                AnimatedIcon { icon: icons::TRASH_2 }
                            }
                        }
                    }
                    if let Some((rect, from, idx, ready, tone)) = part_meta(AssemblyPartId::Badge) {
                        AssemblyPart {
                            identity: "badge",
                            transition_key: version.to_string(),
                            rect,
                            from,
                            from_contour: floating_contour("badge"),
                            contour: contour_for(AssemblyPartId::Badge),
                            radius: radius_for(AssemblyPartId::Badge),
                            tone,
                            delay: delay_for(idx),
                            reveal: ready,
                            interactive: ready,
                            release: ready,
                            floating: floating_now,
                            immediate: immediate_now,
                            on_rest: make_on_rest(AssemblyPartId::Badge),
                            r#as: move |slot: Slot| rsx! {
                                CardContent {
                                    class: "v-organism__chat-date",
                                    attributes: slot.attributes,
                                    {slot.children}
                                }
                            },
                            Meta { class: "v-assembly-content",
                                "{description.clone().unwrap_or_else(|| \"A conversation, just for this page\".to_owned())}"
                            }
                        }
                    }
                    if let Some((rect, from, idx, ready, tone)) = part_meta(AssemblyPartId::Thread) {
                        AssemblyPart {
                            identity: "thread",
                            transition_key: version.to_string(),
                            rect,
                            from,
                            from_contour: floating_contour("thread"),
                            contour: contour_for(AssemblyPartId::Thread),
                            radius: radius_for(AssemblyPartId::Thread),
                            tone,
                            delay: delay_for(idx),
                            reveal: ready,
                            interactive: ready,
                            release: ready,
                            floating: floating_now,
                            immediate: immediate_now,
                            on_rest: make_on_rest(AssemblyPartId::Thread),
                            r#as: move |slot: Slot| rsx! {
                                CardContent {
                                    class: "v-organism__thread",
                                    attributes: slot.attributes,
                                    {slot.children}
                                }
                            },
                            CardContent { class: "v-assembly-content v-organism__thread-content",
                                MessageScroller {
                                    scrollbar_type: ScrollAreaType::Auto,
                                    style: "--h:100%",
                                    "aria-label": "Studio conversation",
                                    role: "log",
                                    Bubble { class: "v-organism__conversation",
                                        MotionPresence { present: true, initial: false,
                                            for message in current_state.messages.iter() {
                                                {
                                                    let is_user = message.from == OrganismMessageFrom::User;
                                                    let text = message.text.clone();
                                                    rsx! {
                                                        MotionSurface {
                                                            key: "{message.id}",
                                                            preset: PresencePreset::Rise,
                                                            r#as: move |slot: Slot| rsx! {
                                                                BubbleRow {
                                                                    variant: if is_user {
                                                                        BubbleRowVariant::Me
                                                                    } else {
                                                                        BubbleRowVariant::Default
                                                                    },
                                                                    class: "v-organism__message",
                                                                    attributes: slot.attributes,
                                                                    {slot.children}
                                                                }
                                                            },
                                                            BubbleContent {
                                                                "data-morph": "fill",
                                                                class: "v-organism__bubble",
                                                                variant: if is_user {
                                                                    BubbleContentVariant::Me
                                                                } else {
                                                                    BubbleContentVariant::Tail
                                                                },
                                                                span { class: "sr-only",
                                                                    if is_user { "You: " } else { "Studio: " }
                                                                }
                                                                "{text}"
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                        if current_state.messages.is_empty() {
                                            Meta { class: "v-organism__empty",
                                                "A fresh page."
                                                br {}
                                                "What shall we make of it?"
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    {render_composer()}
                    if let Some((rect, from, idx, ready, tone)) = part_meta(AssemblyPartId::Caption) {
                        AssemblyPart {
                            identity: "caption",
                            transition_key: version.to_string(),
                            rect,
                            from,
                            from_contour: floating_contour("caption"),
                            contour: contour_for(AssemblyPartId::Caption),
                            radius: radius_for(AssemblyPartId::Caption),
                            tone,
                            delay: delay_for(idx),
                            reveal: ready,
                            interactive: ready,
                            release: ready,
                            floating: floating_now,
                            immediate: immediate_now,
                            on_rest: make_on_rest(AssemblyPartId::Caption),
                            r#as: move |slot: Slot| rsx! {
                                Meta {
                                    class: "v-organism__local-note",
                                    attributes: slot.attributes,
                                    {slot.children}
                                }
                            },
                            span { class: "v-assembly-content",
                                "Local notes · no messages leave this page"
                            }
                        }
                    }
                },
                OrganismKind::Focus => {
                    let minutes = remaining / 60;
                    let seconds = remaining % 60;
                    let mm = format!("{minutes:02}");
                    let ss = format!("{seconds:02}");
                    let status_line = if remaining == 0 {
                        "A good little stretch of focus."
                    } else if current_state.focus_running {
                        "One thing at a time."
                    } else if remaining < duration {
                        "Take your time. Come back ready."
                    } else {
                        "Ready when you are."
                    };
                    let primary_label = if current_state.focus_running {
                        "Pause"
                    } else if remaining == 0 {
                        "Start again"
                    } else if remaining < duration {
                        "Resume"
                    } else {
                        "Start focusing"
                    };
                    let progress_val = (duration - remaining) as f64 / duration as f64 * 100.0;
                    let running = current_state.focus_running;
                    rsx! {
                        if let Some((rect, from, idx, ready, tone)) = part_meta(AssemblyPartId::Identity) {
                            AssemblyPart {
                                identity: "identity",
                                transition_key: version.to_string(),
                                rect,
                                from,
                                from_contour: floating_contour("identity"),
                                contour: contour_for(AssemblyPartId::Identity),
                                radius: radius_for(AssemblyPartId::Identity),
                                tone,
                                delay: delay_for(idx),
                                reveal: ready,
                                interactive: ready,
                                release: ready,
                                floating: floating_now,
                                immediate: immediate_now,
                                on_rest: make_on_rest(AssemblyPartId::Identity),
                                r#as: move |slot: Slot| rsx! {
                                    CardHeader {
                                        class: "v-organism__identity v-organism__focus-heading",
                                        attributes: slot.attributes,
                                        {slot.children}
                                    }
                                },
                                CardContent { class: "v-assembly-content",
                                    Meta { "A LITTLE ROOM TO FOCUS" }
                                    CardTitle { "{title}" }
                                }
                            }
                        }
                        if let Some((rect, from, idx, ready, tone)) = part_meta(AssemblyPartId::Cover) {
                            AssemblyPart {
                                identity: "cover",
                                transition_key: version.to_string(),
                                rect,
                                from,
                                from_contour: floating_contour("cover"),
                                contour: contour_for(AssemblyPartId::Cover),
                                radius: radius_for(AssemblyPartId::Cover),
                                tone,
                                delay: delay_for(idx),
                                reveal: ready,
                                interactive: false,
                                release: ready,
                                floating: floating_now,
                                immediate: immediate_now,
                                on_rest: make_on_rest(AssemblyPartId::Cover),
                                r#as: move |slot: Slot| rsx! {
                                    CardContent {
                                        class: "v-organism__focus-art",
                                        "aria-hidden": "true",
                                        attributes: slot.attributes,
                                        {slot.children}
                                    }
                                },
                                Shape { class: "v-assembly-content", name: ShapeName::Daisy12 }
                            }
                        }
                        if let Some((rect, from, idx, ready, tone)) = part_meta(AssemblyPartId::Stats) {
                            AssemblyPart {
                                identity: "stats",
                                transition_key: version.to_string(),
                                rect,
                                from,
                                from_contour: floating_contour("stats"),
                                contour: contour_for(AssemblyPartId::Stats),
                                radius: radius_for(AssemblyPartId::Stats),
                                tone,
                                delay: delay_for(idx),
                                reveal: ready,
                                interactive: ready,
                                release: ready,
                                floating: floating_now,
                                immediate: immediate_now,
                                on_rest: make_on_rest(AssemblyPartId::Stats),
                                r#as: move |slot: Slot| rsx! {
                                    CardContent {
                                        class: "v-organism__clock",
                                        attributes: slot.attributes,
                                        {slot.children}
                                    }
                                },
                                Meta {
                                    class: "v-assembly-content",
                                    role: "timer",
                                    "aria-live": "off",
                                    "aria-label": "{minutes} minutes {seconds} seconds remaining",
                                    "{mm}"
                                    span { ":" }
                                    "{ss}"
                                }
                                Meta { class: "v-assembly-content", "{status_line}" }
                            }
                        }
                        if let Some((rect, from, idx, ready, tone)) = part_meta(AssemblyPartId::Progress) {
                            AssemblyPart {
                                identity: "progress",
                                transition_key: version.to_string(),
                                rect,
                                from,
                                from_contour: floating_contour("progress"),
                                contour: contour_for(AssemblyPartId::Progress),
                                radius: radius_for(AssemblyPartId::Progress),
                                tone,
                                delay: delay_for(idx),
                                reveal: ready,
                                interactive: ready,
                                release: ready,
                                floating: floating_now,
                                immediate: immediate_now,
                                on_rest: make_on_rest(AssemblyPartId::Progress),
                                r#as: move |slot: Slot| rsx! {
                                    CardContent {
                                        class: "v-organism__progress",
                                        attributes: slot.attributes,
                                        {slot.children}
                                    }
                                },
                                Progress {
                                    class: "v-assembly-content",
                                    value: Some(progress_val),
                                    "aria-label": "Focus session progress",
                                }
                            }
                        }
                        if let Some((rect, from, idx, ready, tone)) = part_meta(AssemblyPartId::Badge) {
                            AssemblyPart {
                                identity: "badge",
                                transition_key: version.to_string(),
                                rect,
                                from,
                                from_contour: floating_contour("badge"),
                                contour: contour_for(AssemblyPartId::Badge),
                                radius: radius_for(AssemblyPartId::Badge),
                                tone,
                                delay: delay_for(idx),
                                reveal: ready,
                                interactive: ready,
                                release: ready,
                                floating: floating_now,
                                immediate: immediate_now,
                                on_rest: make_on_rest(AssemblyPartId::Badge),
                                r#as: move |slot: Slot| rsx! {
                                    Meta {
                                        class: "v-organism__focus-description",
                                        attributes: slot.attributes,
                                        {slot.children}
                                    }
                                },
                                span { class: "v-assembly-content",
                                    "{description.clone().unwrap_or_else(|| \"No rush. Just a little uninterrupted time.\".to_owned())}"
                                }
                            }
                        }
                        if let Some((rect, from, idx, ready, tone)) = part_meta(AssemblyPartId::Primary) {
                            AssemblyPart {
                                identity: "primary",
                                transition_key: version.to_string(),
                                rect,
                                from,
                                from_contour: floating_contour("primary"),
                                contour: contour_for(AssemblyPartId::Primary),
                                radius: radius_for(AssemblyPartId::Primary),
                                tone,
                                delay: delay_for(idx),
                                reveal: ready,
                                interactive: ready,
                                release: ready,
                                floating: floating_now,
                                immediate: immediate_now,
                                on_rest: make_on_rest(AssemblyPartId::Primary),
                                r#as: move |slot: Slot| rsx! {
                                    Button {
                                        variant: ButtonVariant::Accent,
                                        onclick: move |_| {
                                            let action = if latest_state.peek().focus_running {
                                                OrganismActionKind::Pause
                                            } else {
                                                OrganismActionKind::Start
                                            };
                                            handle_focus_action.call(action);
                                        },
                                        attributes: slot.attributes,
                                        {slot.children}
                                    }
                                },
                                span { class: "v-assembly-content v-organism__button-label",
                                    AnimatedIcon {
                                        icon: if running { icons::PAUSE } else { icons::PLAY },
                                    }
                                    "{primary_label}"
                                }
                            }
                        }
                        if let Some((rect, from, idx, ready, tone)) = part_meta(AssemblyPartId::Secondary) {
                            AssemblyPart {
                                identity: "secondary",
                                transition_key: version.to_string(),
                                rect,
                                from,
                                from_contour: floating_contour("secondary"),
                                contour: contour_for(AssemblyPartId::Secondary),
                                radius: radius_for(AssemblyPartId::Secondary),
                                tone,
                                delay: delay_for(idx),
                                reveal: ready,
                                interactive: ready,
                                release: ready,
                                floating: floating_now,
                                immediate: immediate_now,
                                on_rest: make_on_rest(AssemblyPartId::Secondary),
                                r#as: move |slot: Slot| {
                                    let mut attrs = slot.attributes;
                                    attrs.push(Attribute::new("aria-label", "Reset focus session", None, false));
                                    rsx! {
                                        IconButton {
                                            variant: IconButtonVariant::Cream,
                                            onclick: move |_| handle_focus_action.call(OrganismActionKind::Reset),
                                            attributes: attrs,
                                            {slot.children}
                                        }
                                    }
                                },
                                span { class: "v-assembly-content",
                                    AnimatedIcon { icon: icons::REFRESH_CW }
                                }
                            }
                        }
                        if let Some((rect, from, idx, ready, tone)) = part_meta(AssemblyPartId::Caption) {
                            AssemblyPart {
                                identity: "caption",
                                transition_key: version.to_string(),
                                rect,
                                from,
                                from_contour: floating_contour("caption"),
                                contour: contour_for(AssemblyPartId::Caption),
                                radius: radius_for(AssemblyPartId::Caption),
                                tone,
                                delay: delay_for(idx),
                                reveal: ready,
                                interactive: ready,
                                release: ready,
                                floating: floating_now,
                                immediate: immediate_now,
                                on_rest: make_on_rest(AssemblyPartId::Caption),
                                r#as: move |slot: Slot| rsx! {
                                    Meta {
                                        class: "v-organism__local-note",
                                        attributes: slot.attributes,
                                        {slot.children}
                                    }
                                },
                                span { class: "v-assembly-content",
                                    "A local timer. No sound, no notifications."
                                }
                            }
                        }
                    }
                }
                OrganismKind::Invite => {
                    let rsvp_yes = current_state.rsvp == Some(OrganismRsvp::Yes);
                    let rsvp_no = current_state.rsvp == Some(OrganismRsvp::No);
                    let rsvp_note = match current_state.rsvp {
                        Some(OrganismRsvp::Yes) => "You're in · saved on this page.",
                        Some(OrganismRsvp::No) => "Maybe next time · saved on this page.",
                        None => "Your RSVP stays on this page.",
                    };
                    let has_participants = !participant_list.is_empty();
                    rsx! {
                        if let Some((rect, from, idx, ready, tone)) = part_meta(AssemblyPartId::Cover) {
                            AssemblyPart {
                                identity: "cover",
                                transition_key: version.to_string(),
                                rect,
                                from,
                                from_contour: floating_contour("cover"),
                                contour: contour_for(AssemblyPartId::Cover),
                                radius: radius_for(AssemblyPartId::Cover),
                                tone,
                                delay: delay_for(idx),
                                reveal: ready,
                                interactive: false,
                                release: ready,
                                floating: floating_now,
                                immediate: immediate_now,
                                on_rest: make_on_rest(AssemblyPartId::Cover),
                                r#as: move |slot: Slot| rsx! {
                                    Card {
                                        variant: CardVariant::Olive,
                                        class: "v-organism__invite-cover",
                                        "aria-hidden": "true",
                                        attributes: slot.attributes,
                                        {slot.children}
                                    }
                                },
                                CardContent { class: "v-assembly-content",
                                    Shape { name: ShapeName::Daisy12 }
                                    Shape { name: ShapeName::SeedWing }
                                    Meta {
                                        "GOOD COMPANY."
                                        br {}
                                        "BETTER IDEAS."
                                    }
                                }
                            }
                        }
                        if let Some((rect, from, idx, ready, tone)) = part_meta(AssemblyPartId::Identity) {
                            AssemblyPart {
                                identity: "identity",
                                transition_key: version.to_string(),
                                rect,
                                from,
                                from_contour: floating_contour("identity"),
                                contour: contour_for(AssemblyPartId::Identity),
                                radius: radius_for(AssemblyPartId::Identity),
                                tone,
                                delay: delay_for(idx),
                                reveal: ready,
                                interactive: ready,
                                release: ready,
                                floating: floating_now,
                                immediate: immediate_now,
                                on_rest: make_on_rest(AssemblyPartId::Identity),
                                r#as: move |slot: Slot| rsx! {
                                    CardHeader {
                                        class: "v-organism__identity v-organism__invite-heading",
                                        attributes: slot.attributes,
                                        {slot.children}
                                    }
                                },
                                CardContent { class: "v-assembly-content",
                                    CardTitle { "{title}" }
                                    CardDescription {
                                        "{description.clone().unwrap_or_else(|| \"Bring a small idea. Leave with a little momentum.\".to_owned())}"
                                    }
                                }
                            }
                        }
                        if let Some((rect, from, idx, ready, tone)) = part_meta(AssemblyPartId::Stats) {
                            AssemblyPart {
                                identity: "stats",
                                transition_key: version.to_string(),
                                rect,
                                from,
                                from_contour: floating_contour("stats"),
                                contour: contour_for(AssemblyPartId::Stats),
                                radius: radius_for(AssemblyPartId::Stats),
                                tone,
                                delay: delay_for(idx),
                                reveal: ready,
                                interactive: ready,
                                release: ready,
                                floating: floating_now,
                                immediate: immediate_now,
                                on_rest: make_on_rest(AssemblyPartId::Stats),
                                r#as: move |slot: Slot| rsx! {
                                    CardContent {
                                        class: "v-organism__event-details",
                                        attributes: slot.attributes,
                                        {slot.children}
                                    }
                                },
                                Meta { class: "v-assembly-content",
                                    Icon { icon: icons::CALENDAR }
                                    span {
                                        "{invite_date}"
                                        " · "
                                        "{invite_time}"
                                    }
                                }
                                Meta { class: "v-assembly-content",
                                    Icon { icon: icons::COMPASS }
                                    span { "{invite_location}" }
                                }
                            }
                        }
                        if let Some((rect, from, idx, ready, tone)) = part_meta(AssemblyPartId::Participants) {
                            AssemblyPart {
                                identity: "participants",
                                transition_key: version.to_string(),
                                rect,
                                from,
                                from_contour: floating_contour("participants"),
                                contour: contour_for(AssemblyPartId::Participants),
                                radius: radius_for(AssemblyPartId::Participants),
                                tone,
                                delay: delay_for(idx),
                                reveal: ready,
                                interactive: ready,
                                release: ready,
                                floating: floating_now,
                                immediate: immediate_now,
                                on_rest: make_on_rest(AssemblyPartId::Participants),
                                r#as: move |slot: Slot| rsx! {
                                    CardContent {
                                        class: "v-organism__participants",
                                        attributes: slot.attributes,
                                        {slot.children}
                                    }
                                },
                                span { class: "v-assembly-content v-organism__avatar-stack",
                                    for (index, person) in participant_list.iter().take(4).enumerate() {
                                        Avatar {
                                            key: "{person.name}-{index}",
                                            variant: tone_to_avatar_variant(TONES[index % TONES.len()]),
                                            title: "{person.name}",
                                            "aria-label": "{person.name}",
                                            AvatarFallback { "{person.initials}" }
                                        }
                                    }
                                }
                                Meta { class: "v-assembly-content",
                                    if has_participants {
                                        "A few good people."
                                    } else {
                                        "Room for good company."
                                    }
                                }
                            }
                        }
                        if let Some((rect, from, idx, ready, tone)) = part_meta(AssemblyPartId::Caption) {
                            AssemblyPart {
                                identity: "caption",
                                transition_key: version.to_string(),
                                rect,
                                from,
                                from_contour: floating_contour("caption"),
                                contour: contour_for(AssemblyPartId::Caption),
                                radius: radius_for(AssemblyPartId::Caption),
                                tone,
                                delay: delay_for(idx),
                                reveal: ready,
                                interactive: ready,
                                release: ready,
                                floating: floating_now,
                                immediate: immediate_now,
                                on_rest: make_on_rest(AssemblyPartId::Caption),
                                r#as: move |slot: Slot| rsx! {
                                    Meta {
                                        class: "v-organism__invite-status",
                                        attributes: slot.attributes,
                                        {slot.children}
                                    }
                                },
                                span { class: "v-assembly-content", "{rsvp_note}" }
                            }
                        }
                        if let Some((rect, from, idx, ready, tone)) = part_meta(AssemblyPartId::Primary) {
                            AssemblyPart {
                                identity: "primary",
                                transition_key: version.to_string(),
                                rect,
                                from,
                                from_contour: floating_contour("primary"),
                                contour: contour_for(AssemblyPartId::Primary),
                                radius: radius_for(AssemblyPartId::Primary),
                                tone,
                                delay: delay_for(idx),
                                reveal: ready,
                                interactive: ready,
                                release: ready,
                                floating: floating_now,
                                immediate: immediate_now,
                                on_rest: make_on_rest(AssemblyPartId::Primary),
                                r#as: move |slot: Slot| {
                                    let mut attrs = slot.attributes;
                                    attrs.push(Attribute::new(
                                        "aria-pressed",
                                        if rsvp_yes { "true" } else { "false" },
                                        None,
                                        false,
                                    ));
                                    rsx! {
                                        Button {
                                            variant: if rsvp_yes {
                                                ButtonVariant::Secondary
                                            } else {
                                                ButtonVariant::Accent
                                            },
                                            onclick: move |_| handle_rsvp.call(OrganismRsvp::Yes),
                                            attributes: attrs,
                                            {slot.children}
                                        }
                                    }
                                },
                                span { class: "v-assembly-content v-organism__button-label",
                                    AnimatedIcon {
                                        icon: if rsvp_yes { icons::CHECK } else { icons::PLUS },
                                    }
                                    if rsvp_yes { "Count me in" } else { "I'll be there" }
                                }
                            }
                        }
                        if let Some((rect, from, idx, ready, tone)) = part_meta(AssemblyPartId::Secondary) {
                            AssemblyPart {
                                identity: "secondary",
                                transition_key: version.to_string(),
                                rect,
                                from,
                                from_contour: floating_contour("secondary"),
                                contour: contour_for(AssemblyPartId::Secondary),
                                radius: radius_for(AssemblyPartId::Secondary),
                                tone,
                                delay: delay_for(idx),
                                reveal: ready,
                                interactive: ready,
                                release: ready,
                                floating: floating_now,
                                immediate: immediate_now,
                                on_rest: make_on_rest(AssemblyPartId::Secondary),
                                r#as: move |slot: Slot| {
                                    let mut attrs = slot.attributes;
                                    attrs.push(Attribute::new(
                                        "aria-pressed",
                                        if rsvp_no { "true" } else { "false" },
                                        None,
                                        false,
                                    ));
                                    rsx! {
                                        Button {
                                            variant: ButtonVariant::Ghost,
                                            onclick: move |_| handle_rsvp.call(OrganismRsvp::No),
                                            attributes: attrs,
                                            {slot.children}
                                        }
                                    }
                                },
                                span { class: "v-assembly-content",
                                    if rsvp_no { "Not this time ✓" } else { "Maybe next time" }
                                }
                            }
                        }
                    }
                }
                OrganismKind::SidePanel | OrganismKind::Dashboard => {
                    let summary_text = if available.is_empty() {
                        "Nothing queued. A little breathing room."
                    } else if complete_count == available.len() {
                        "Look at that. All done."
                    } else {
                        "A few good steps forward"
                    };
                    rsx! {
                        if let Some((rect, from, idx, ready, tone)) = part_meta(AssemblyPartId::Identity) {
                            AssemblyPart {
                                identity: "identity",
                                transition_key: version.to_string(),
                                rect,
                                from,
                                from_contour: floating_contour("identity"),
                                contour: contour_for(AssemblyPartId::Identity),
                                radius: radius_for(AssemblyPartId::Identity),
                                tone,
                                delay: delay_for(idx),
                                reveal: ready,
                                interactive: ready,
                                release: ready,
                                floating: floating_now,
                                immediate: immediate_now,
                                on_rest: make_on_rest(AssemblyPartId::Identity),
                                r#as: move |slot: Slot| rsx! {
                                    CardHeader {
                                        class: "v-organism__identity v-organism__panel-heading",
                                        attributes: slot.attributes,
                                        {slot.children}
                                    }
                                },
                                CardContent { class: "v-assembly-content",
                                    Meta {
                                        "{description.clone().unwrap_or_else(|| \"PROJECT / STUDIO REFRESH\".to_owned())}"
                                    }
                                    CardTitle { "{title}" }
                                }
                            }
                        }
                        if let Some((rect, from, idx, ready, tone)) = part_meta(AssemblyPartId::Cover) {
                            AssemblyPart {
                                identity: "cover",
                                transition_key: version.to_string(),
                                rect,
                                from,
                                from_contour: floating_contour("cover"),
                                contour: contour_for(AssemblyPartId::Cover),
                                radius: radius_for(AssemblyPartId::Cover),
                                tone,
                                delay: delay_for(idx),
                                reveal: ready,
                                interactive: false,
                                release: ready,
                                floating: floating_now,
                                immediate: immediate_now,
                                on_rest: make_on_rest(AssemblyPartId::Cover),
                                r#as: move |slot: Slot| rsx! {
                                    CardContent {
                                        class: "v-organism__panel-art",
                                        "aria-hidden": "true",
                                        attributes: slot.attributes,
                                        {slot.children}
                                    }
                                },
                                Shape { class: "v-assembly-content", name: ShapeName::SeedWing }
                                Shape { class: "v-assembly-content", name: ShapeName::CloverSoft }
                            }
                        }
                        if let Some((rect, from, idx, ready, tone)) = part_meta(AssemblyPartId::Badge) {
                            AssemblyPart {
                                identity: "badge",
                                transition_key: version.to_string(),
                                rect,
                                from,
                                from_contour: floating_contour("badge"),
                                contour: contour_for(AssemblyPartId::Badge),
                                radius: radius_for(AssemblyPartId::Badge),
                                tone,
                                delay: delay_for(idx),
                                reveal: ready,
                                interactive: ready,
                                release: ready,
                                floating: floating_now,
                                immediate: immediate_now,
                                on_rest: make_on_rest(AssemblyPartId::Badge),
                                r#as: move |slot: Slot| rsx! {
                                    CardContent {
                                        class: "v-organism__task-summary",
                                        attributes: slot.attributes,
                                        {slot.children}
                                    }
                                },
                                Badge { variant: BadgeVariant::Olive, class: "v-assembly-content",
                                    "{complete_count}"
                                    " / "
                                    "{available.len()}"
                                }
                                Meta { class: "v-assembly-content", "{summary_text}" }
                            }
                        }
                        for (index, item) in available.iter().enumerate() {
                            if let Some((rect, from, idx, ready, tone)) = part_meta(AssemblyPartId::Task(index)) {
                                {
                                    let id = AssemblyPartId::Task(index);
                                    let id_str = id.to_string();
                                    let done = current_state.completed.contains(&item.id);
                                    let item_for_click = item.clone();
                                    let icon = if done {
                                        icons::CHECK
                                    } else {
                                        item.icon.unwrap_or(icons::CIRCLE)
                                    };
                                    let num_label = format!("{:02}", index + 1);
                                    rsx! {
                                        AssemblyPart {
                                            key: "{id_str}",
                                            identity: id_str.clone(),
                                            transition_key: version.to_string(),
                                            rect,
                                            from,
                                            from_contour: floating_contour(&id_str),
                                            contour: contour_for(id),
                                            radius: radius_for(id),
                                            tone,
                                            delay: delay_for(idx),
                                            reveal: ready,
                                            interactive: ready,
                                            release: ready,
                                            floating: floating_now,
                                            immediate: immediate_now,
                                            on_rest: make_on_rest(id),
                                            r#as: move |slot: Slot| {
                                                let item_click = item_for_click.clone();
                                                let mut attrs = slot.attributes;
                                                attrs.push(Attribute::new(
                                                    "data-complete",
                                                    if done { "true" } else { "false" },
                                                    None,
                                                    false,
                                                ));
                                                attrs.push(Attribute::new(
                                                    "aria-pressed",
                                                    if done { "true" } else { "false" },
                                                    None,
                                                    false,
                                                ));
                                                rsx! {
                                                    Item {
                                                        variant: ItemVariant::Flat,
                                                        class: "v-organism__task",
                                                        onclick: move |_| {
                                                            let mut next = latest_state.peek().clone();
                                                            let checked = !next.completed.contains(&item_click.id);
                                                            if checked {
                                                                next.completed.push(item_click.id.clone());
                                                            } else {
                                                                next.completed.retain(|id| id != &item_click.id);
                                                            }
                                                            apply_state.call(next);
                                                            emit_action.call(OrganismAction {
                                                                kind: *latest_kind.peek(),
                                                                action: OrganismActionKind::Toggle,
                                                                value: None,
                                                                item: Some(item_click.clone()),
                                                                checked: Some(checked),
                                                            });
                                                        },
                                                        attributes: attrs,
                                                        {slot.children}
                                                    }
                                                }
                                            },
                                            span { class: "v-assembly-content v-organism__task-mark",
                                                Shape { name: ShapeName::PebbleSoft }
                                                AnimatedIcon { icon }
                                            }
                                            ItemContent { class: "v-assembly-content",
                                                ItemTitle { "{item.label}" }
                                                ItemDescription {
                                                    "{item.description.clone().unwrap_or_default()}"
                                                }
                                            }
                                            Meta { class: "v-assembly-content v-organism__task-number",
                                                "{num_label}"
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        if let Some((rect, from, idx, ready, tone)) = part_meta(AssemblyPartId::Progress) {
                            AssemblyPart {
                                identity: "progress",
                                transition_key: version.to_string(),
                                rect,
                                from,
                                from_contour: floating_contour("progress"),
                                contour: contour_for(AssemblyPartId::Progress),
                                radius: radius_for(AssemblyPartId::Progress),
                                tone,
                                delay: delay_for(idx),
                                reveal: ready,
                                interactive: ready,
                                release: ready,
                                floating: floating_now,
                                immediate: immediate_now,
                                on_rest: make_on_rest(AssemblyPartId::Progress),
                                r#as: move |slot: Slot| rsx! {
                                    CardContent {
                                        class: "v-organism__progress v-organism__panel-progress",
                                        attributes: slot.attributes,
                                        {slot.children}
                                    }
                                },
                                Progress {
                                    class: "v-assembly-content",
                                    value: Some(f64::from(progress_pct)),
                                    "aria-label": "Completed tasks",
                                }
                                Meta { class: "v-assembly-content",
                                    "{progress_pct}"
                                    "%"
                                }
                            }
                        }
                        if let Some((rect, from, idx, ready, tone)) = part_meta(AssemblyPartId::Secondary) {
                            AssemblyPart {
                                identity: "secondary",
                                transition_key: version.to_string(),
                                rect,
                                from,
                                from_contour: floating_contour("secondary"),
                                contour: contour_for(AssemblyPartId::Secondary),
                                radius: radius_for(AssemblyPartId::Secondary),
                                tone,
                                delay: delay_for(idx),
                                reveal: ready,
                                interactive: ready,
                                release: ready,
                                floating: floating_now,
                                immediate: immediate_now,
                                on_rest: make_on_rest(AssemblyPartId::Secondary),
                                r#as: move |slot: Slot| rsx! {
                                    Button {
                                        variant: ButtonVariant::Ghost,
                                        size: ButtonSize::Sm,
                                        onclick: move |_| {
                                            let mut next = latest_state.peek().clone();
                                            next.completed.clear();
                                            apply_state.call(next);
                                            emit_action.call(OrganismAction {
                                                kind: *latest_kind.peek(),
                                                action: OrganismActionKind::Clear,
                                                value: None,
                                                item: None,
                                                checked: None,
                                            });
                                        },
                                        attributes: slot.attributes,
                                        {slot.children}
                                    }
                                },
                                span { class: "v-assembly-content v-organism__button-label",
                                    AnimatedIcon { icon: icons::REFRESH_CW }
                                    "Start fresh"
                                }
                            }
                        }
                    }
                }
            }

            if particle_count > 0 {
                AssemblyParticles {
                    host,
                    assembled: !scattered,
                    settled,
                    count: particle_count,
                    stage_active,
                    pose_table: pose_table.clone(),
                }
            }

            span { class: "sr-only", role: "status", "{notice_text}" }
        }
    }
}

macro_rules! define_organism_alias {
    ($(#[$doc:meta])* $name:ident => $kind:expr) => {
        $(#[$doc])*
        #[component]
        pub fn $name(
            /// When `false`, separates native roots into floating silhouettes.
            #[props(default = true)]
            assembled: bool,
            /// Decorative particle seed count for an assembly scene.
            #[props(default)]
            particle_count: usize,
            /// Optional title override.
            #[props(into)]
            name: Option<String>,
            /// Optional description override.
            #[props(into)]
            description: Option<String>,
            /// Fallback initials for the profile avatar.
            #[props(default = "AR".to_owned(), into)]
            initials: String,
            /// Up to four task or dock items.
            items: Option<Vec<OrganismItem>>,
            /// Local focus session length, clamped to `1..=86400` seconds.
            #[props(default = 1500.0)]
            duration_seconds: f64,
            /// Date label shown on invite cards.
            #[props(default = "Friday, 18 September".to_owned(), into)]
            invite_date: String,
            /// Time label shown on invite cards.
            #[props(default = "15:00–16:00".to_owned(), into)]
            invite_time: String,
            /// Location label shown on invite cards.
            #[props(default = "The studio · online".to_owned(), into)]
            invite_location: String,
            /// Up to four participants shown on invite cards.
            participants: Option<Vec<OrganismParticipant>>,
            /// Controlled composition state.
            #[props(default)]
            state: ReadSignal<Option<OrganismState>>,
            /// Initial state when uncontrolled.
            default_state: Option<OrganismState>,
            /// Called whenever local state changes.
            on_state_change: Option<EventHandler<OrganismState>>,
            /// Called for every user or timer action.
            on_action: Option<EventHandler<OrganismAction>>,
            /// Called whenever settled visibility changes.
            on_settled_change: Option<EventHandler<bool>>,
            #[props(extends = GlobalAttributes, extends = section)] attributes: Vec<Attribute>,
        ) -> Element {
            rsx! {
                OrganismComposition {
                    kind: $kind,
                    assembled,
                    particle_count,
                    name,
                    description,
                    initials,
                    items,
                    duration_seconds,
                    invite_date,
                    invite_time,
                    invite_location,
                    participants,
                    state,
                    default_state,
                    on_state_change,
                    on_action,
                    on_settled_change,
                    attributes,
                }
            }
        }
    };
}

define_organism_alias!(
    /// Profile card composition with follow, save, and expandable note composer actions.
    ProfileCard => OrganismKind::Profile
);
define_organism_alias!(
    /// Compact project task panel composition with completion progress and reset action.
    WorkSidePanel => OrganismKind::SidePanel
);
define_organism_alias!(
    /// Compact action dock composition with shared gliding selection surface.
    ActionDock => OrganismKind::Dock
);
define_organism_alias!(
    /// Studio conversation composition with scrolling bubbles and local message composer.
    ConversationPanel => OrganismKind::Chat
);
define_organism_alias!(
    /// Local elapsed-time focus session composition with pause, resume, and reset controls.
    FocusSession => OrganismKind::Focus
);
define_organism_alias!(
    /// Event invitation composition with local RSVP state and participant avatar stack.
    InviteCard => OrganismKind::Invite
);
define_organism_alias!(
    /// Historical catalogue alias for [`WorkSidePanel`].
    #[deprecated(note = "Historical catalogue alias. Use WorkSidePanel for the compact task composition.")]
    CompactDashboard => OrganismKind::Dashboard
);

#[cfg(test)]
mod tests {
    use super::*;

    /// Upstream's `assembly-composition.test.ts`: focus clock math and clamping.
    #[test]
    fn focus_clock_uses_elapsed_time_and_clamps_duration() {
        let started = 1_000_000.0;
        let deadline = started + 25.0 * 60.0 * 1000.0;
        assert_eq!(focus_seconds_remaining(deadline, started), 1500);
        assert_eq!(
            focus_seconds_remaining(deadline, started + 10.0 * 60.0 * 1000.0),
            900
        );
        assert_eq!(focus_seconds_remaining(deadline, deadline + 60_000.0), 0);
        assert_eq!(focus_seconds_remaining(f64::NAN, started), 0);
        assert_eq!(normalize_focus_duration(f64::NAN), 1500);
        assert_eq!(normalize_focus_duration(0.0), 1);
        assert_eq!(normalize_focus_duration(100_000.0), 86_400);
    }

    /// Upstream's `assembly-particles.test.ts`: bounded count scaling for desktop and 480px.
    #[test]
    fn particle_count_stays_dense_on_desktop_and_lighter_at_480() {
        assert_eq!(assembly_particle_count(140.0, 680.0), 140);
        assert_eq!(assembly_particle_count(500.0, 680.0), 200);
        assert_eq!(assembly_particle_count(140.0, 480.0), 81);
        assert_eq!(assembly_particle_count(500.0, 360.0), 116);
        assert_eq!(assembly_particle_count(f64::NAN, 680.0), 140);
        assert_eq!(assembly_particle_count(1.0, 360.0), 24);
    }

    /// Upstream's `assembly-particles.test.ts`: deterministic per-part seeds.
    #[test]
    fn particle_seeds_repeat_for_same_part_and_differ_across_parts() {
        let first = assembly_particle_seed("avatar", 17);
        assert_eq!(assembly_particle_seed("avatar", 17), first);
        assert_ne!(assembly_particle_seed("surface", 17), first);
        assert!(first.edge <= 3);
        assert!((0.08..=0.92).contains(&first.edge_position));
    }

    /// Upstream's `assembly-particles.test.ts`: gathered targets follow rotated part edge.
    #[test]
    fn gather_targets_follow_moving_part_edge_and_rotation() {
        let seed = AssemblyParticleSeed {
            edge: 0,
            edge_position: 0.5,
            phase: 0.0,
            orbit: 20.0,
            speed: 0.2,
        };
        let frame = AssemblyPartFrame {
            x: 10.0,
            y: 20.0,
            width: 100.0,
            height: 40.0,
            rotation: 90.0,
        };
        let (x1, y1) = assembly_particle_target(&seed, &frame, 0.0, true);
        assert!((x1 - 80.0).abs() < 1e-9);
        assert!((y1 - 40.0).abs() < 1e-9);

        let moved = AssemblyPartFrame {
            x: 35.0,
            y: 12.0,
            ..frame
        };
        let (x2, y2) = assembly_particle_target(&seed, &moved, 0.0, true);
        assert!((x2 - 105.0).abs() < 1e-9);
        assert!((y2 - 32.0).abs() < 1e-9);
    }

    /// Upstream's `assembly-particles.test.ts`: damped retargeting and dt clamping.
    #[test]
    fn damped_retargeting_preserves_momentum_and_clamps_long_frames() {
        let moving = AssemblyParticleMotion {
            x: 12.0,
            y: 18.0,
            vx: 22.0,
            vy: -8.0,
            alpha: 0.9,
        };
        let gathered = advance_assembly_particle(&moving, (80.0, 35.0, 0.0), 0.016, true);
        let restarted = advance_assembly_particle(
            &AssemblyParticleMotion {
                vx: 0.0,
                vy: 0.0,
                ..moving
            },
            (80.0, 35.0, 0.0),
            0.016,
            true,
        );
        assert_ne!(gathered.x, 80.0, "retargeting does not teleport");
        assert_ne!(
            gathered.x, restarted.x,
            "incoming velocity remains part of the next frame"
        );
        assert!(
            gathered.alpha < moving.alpha && gathered.alpha > 0.0,
            "settling fades softly"
        );
        assert_eq!(
            advance_assembly_particle(&moving, (80.0, 35.0, 1.0), 1.0, false),
            advance_assembly_particle(&moving, (80.0, 35.0, 1.0), 0.034, false),
            "a stalled tab cannot inject an unbounded time step"
        );
    }

    #[test]
    fn particle_alpha_quantization_and_batch_grouping_collapse_draw_calls() {
        assert_eq!(quantize_particle_alpha(0.0), None);
        assert_eq!(quantize_particle_alpha(0.006), None);
        assert_eq!(quantize_particle_alpha(f64::NAN), None);
        assert_eq!(quantize_particle_alpha(0.50), Some(25));
        assert_eq!(quantize_particle_alpha(0.82), Some(41));
        assert_eq!(quantize_particle_alpha(1.0), Some(50));

        // 144 particles across 4 colours at uniform alpha collapse to exactly 4 batches.
        let mut uniform: Vec<_> = (0..144)
            .map(|i| StagedParticle {
                bucket_key: stage_bucket_key(quantize_particle_alpha(0.82).unwrap(), i % 4),
                x: i as f64,
                y: i as f64,
                radius: 1.5,
            })
            .collect();
        sort_staged_particles(&mut uniform);
        assert_eq!(count_staged_batches(&uniform), 4);

        // Two quantized alpha levels across 4 colours produce at most 8 batches.
        let mut two_levels: Vec<_> = (0..144)
            .map(|i| {
                let alpha = if (i / 4) % 2 == 0 { 0.50 } else { 0.82 };
                StagedParticle {
                    bucket_key: stage_bucket_key(quantize_particle_alpha(alpha).unwrap(), i % 4),
                    x: i as f64,
                    y: i as f64,
                    radius: 1.2,
                }
            })
            .collect();
        sort_staged_particles(&mut two_levels);
        assert_eq!(count_staged_batches(&two_levels), 8);
    }

    #[test]
    fn bucket_stage_width_clamps_hits_breakpoints_and_stabilizes_within_tiers() {
        assert!(STAGE_WIDTH_TIERS.contains(&DEFAULT_STAGE_WIDTH));
        assert_eq!(bucket_stage_width(DEFAULT_STAGE_WIDTH), DEFAULT_STAGE_WIDTH);
        assert_eq!(bucket_stage_width(f64::NAN), DEFAULT_STAGE_WIDTH);
        assert_eq!(bucket_stage_width(f64::INFINITY), DEFAULT_STAGE_WIDTH);
        assert_eq!(bucket_stage_width(f64::NEG_INFINITY), DEFAULT_STAGE_WIDTH);

        for below in [-10.0, 0.0, 120.0, 239.9, 240.0, 279.9] {
            assert_eq!(bucket_stage_width(below), 240.0, "width={below}");
        }
        assert_eq!(bucket_stage_width(280.0), 280.0);
        assert_eq!(bucket_stage_width(320.0), 320.0);
        assert_eq!(bucket_stage_width(356.0), 356.0);
        assert_eq!(bucket_stage_width(358.0), 356.0);
        for w in 360..=399 {
            assert_eq!(bucket_stage_width(f64::from(w)), 360.0, "width={w}");
        }
        assert_eq!(bucket_stage_width(400.0), 400.0);
        assert_eq!(bucket_stage_width(440.0), 440.0);
        assert_eq!(bucket_stage_width(479.0), 440.0);
        assert_eq!(bucket_stage_width(480.0), 480.0);
        for w in 490..=559 {
            assert_eq!(bucket_stage_width(f64::from(w)), 480.0, "width={w}");
        }
        assert_eq!(bucket_stage_width(560.0), 560.0);
        for w in 640..=679 {
            assert_eq!(bucket_stage_width(f64::from(w)), 640.0, "width={w}");
        }
        for above in [680.0, 681.0, 960.0, 1440.0] {
            assert_eq!(bucket_stage_width(above), 680.0, "width={above}");
        }
    }
}
