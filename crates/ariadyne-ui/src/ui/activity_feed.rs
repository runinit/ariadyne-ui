//! Ordered, date-grouped activity history in three presentations: a living thread, a dense ledger,
//! or gathered update bursts, with spring-driven arrivals, removals, and burst disclosures.
//!
//! Exports [`ActivityFeed`] along with its data types [`ActivityFeedVariant`], [`ActivityEntry`],
//! [`ActivityActor`], and [`ActivityBadge`]. The feed ports
//! `upstream/registry/cojeev/lib/activity-motion.tsx` internally and reuses
//! [`crate::ui::milestone_travel`] for the four-point brand star geometry.

use std::collections::{HashMap, HashSet};

use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;

use super::milestone_travel::{MarkShape, mark_path};
use super::{
    AnimatedIcon, Avatar, AvatarFallback, AvatarImage, AvatarSize, Badge, BadgeSize, BadgeVariant,
    BodySecondary, Button, ButtonSize, ButtonVariant, Empty, EmptyDescription, EmptyTitle,
    IconMotion, IconSize, ItemContent, ItemDescription, ItemTitle, Meta, Title, icons,
};
use crate::attributes::{Slot, merge};
use crate::motion::{BROWSER, use_choreography, use_motion_visibility};

const BURST_SPAN_MS: f64 = 30.0 * 60.0 * 1000.0;
#[cfg(target_arch = "wasm32")]
const UNFURL_MAX: usize = 3;

/// Visual presentation of an [`ActivityFeed`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ActivityFeedVariant {
    /// One row per entry on a living thread; arriving entries bloom from a seed into the star or avatar.
    #[default]
    Thread,
    /// Dense runs per actor within each group, with pinned group headings and an arrival wash.
    Ledger,
    /// One card per actor's consecutive updates within 30 minutes; two or more fold into a native disclosure.
    Bursts,
}

impl ActivityFeedVariant {
    fn as_str(self) -> &'static str {
        match self {
            Self::Thread => "thread",
            Self::Ledger => "ledger",
            Self::Bursts => "bursts",
        }
    }
}

/// Author or initiator of an [`ActivityEntry`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ActivityActor {
    /// Display name used for grouping (trimmed) and accessible entry text.
    pub name: String,
    /// Optional explicit initials for the fallback avatar.
    pub initials: Option<String>,
    /// Optional portrait image URL.
    pub avatar_src: Option<String>,
}

impl ActivityActor {
    /// Constructs an actor with only a display name.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            initials: None,
            avatar_src: None,
        }
    }
}

/// Optional status badge shown beside an [`ActivityEntry`] title.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActivityBadge {
    /// Badge text label.
    pub label: String,
    /// Visual variant of the badge; defaults to [`BadgeVariant::Cream`].
    pub variant: BadgeVariant,
}

impl ActivityBadge {
    /// Constructs a badge with the default cream variant.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            variant: BadgeVariant::Cream,
        }
    }

    /// Overrides the badge variant.
    pub fn with_variant(mut self, variant: BadgeVariant) -> Self {
        self.variant = variant;
        self
    }
}

/// One chronological item rendered inside an [`ActivityFeed`].
#[derive(Clone, Debug, PartialEq)]
pub struct ActivityEntry {
    /// Stable unique identifier owned by the caller.
    pub id: String,
    /// Primary heading for the update.
    pub title: String,
    /// Optional supporting copy.
    pub description: Option<String>,
    /// Optional actor; when omitted the entry represents the product itself and carries the brand star.
    pub actor: Option<ActivityActor>,
    /// Optional human-readable timestamp label.
    pub timestamp: Option<String>,
    /// Optional machine-readable ISO-8601 timestamp matching `timestamp`
    /// (`YYYY-MM-DD` or `YYYY-MM-DD[T|t| ]HH:MM[:SS[.fff]][Z|z|±HH[:MM]|±HHMM]`;
    /// omitted offsets are treated as UTC on both server and browser).
    pub date_time: Option<String>,
    /// Optional visible group heading shown where a consecutive group begins.
    pub group: Option<String>,
    /// Optional compact status badge.
    pub badge: Option<ActivityBadge>,
    /// Additional caller-supplied details or native actions kept in document flow.
    pub content: Option<Element>,
}

impl ActivityEntry {
    /// Constructs an entry with an id and title and all optional fields empty.
    pub fn new(id: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            description: None,
            actor: None,
            timestamp: None,
            date_time: None,
            group: None,
            badge: None,
            content: None,
        }
    }
}

/* ---------- pure grouping, keying, and geometry helpers ---------- */

fn actor_of(entry: &ActivityEntry) -> &str {
    entry.actor.as_ref().map_or("", |a| a.name.trim())
}

fn time_of(entry: &ActivityEntry) -> Option<f64> {
    parse_iso_ms(entry.date_time.as_deref()?)
}

fn parse_ascii_digits(s: &str) -> Option<i64> {
    if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    s.parse().ok()
}

/// Pure ISO-8601 / RFC-3339 timestamp parser shared across SSR and WebAssembly.
fn parse_iso_ms(input: &str) -> Option<f64> {
    let s = input.trim();
    let bytes = s.as_bytes();
    if bytes.len() < 10 || bytes[4] != b'-' || bytes[7] != b'-' {
        return None;
    }
    let year = parse_ascii_digits(s.get(0..4)?)?;
    let month = u32::try_from(parse_ascii_digits(s.get(5..7)?)?).ok()?;
    let day = u32::try_from(parse_ascii_digits(s.get(8..10)?)?).ok()?;
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    let days = days_from_civil(year, month, day)?;
    if bytes.len() == 10 {
        return Some(days as f64 * 86_400_000.0);
    }
    let sep = bytes[10];
    if sep != b'T' && sep != b't' && sep != b' ' {
        return None;
    }
    let rest = s.get(11..)?;
    if rest.len() < 5 || rest.as_bytes()[2] != b':' {
        return None;
    }
    let hour = parse_ascii_digits(rest.get(0..2)?)?;
    let minute = parse_ascii_digits(rest.get(3..5)?)?;
    if !(0..=23).contains(&hour) || !(0..=59).contains(&minute) {
        return None;
    }
    let mut idx = 5usize;
    let mut second: i64 = 0;
    let mut millis: f64 = 0.0;
    if rest.as_bytes().get(idx) == Some(&b':') {
        second = parse_ascii_digits(rest.get(idx + 1..idx + 3)?)?;
        if !(0..=60).contains(&second) {
            return None;
        }
        idx += 3;
        if rest.as_bytes().get(idx) == Some(&b'.') {
            idx += 1;
            let start = idx;
            while idx < rest.len() && rest.as_bytes()[idx].is_ascii_digit() {
                idx += 1;
            }
            if idx == start {
                return None;
            }
            let frac = &rest[start..idx];
            let mut value = 0.0_f64;
            let mut scale = 100.0_f64;
            for b in frac.bytes() {
                value += f64::from(b - b'0') * scale;
                scale /= 10.0;
            }
            millis = value;
        }
    }
    let tz_str = rest.get(idx..)?;
    let offset_ms: i64 = if tz_str.is_empty() || tz_str == "Z" || tz_str == "z" {
        0
    } else {
        let sign: i64 = match tz_str.as_bytes().first()? {
            b'+' => 1,
            b'-' => -1,
            _ => return None,
        };
        let tz = tz_str.get(1..)?;
        let (th, tm) = if tz.len() == 5 && tz.as_bytes()[2] == b':' {
            (
                parse_ascii_digits(tz.get(0..2)?)?,
                parse_ascii_digits(tz.get(3..5)?)?,
            )
        } else if tz.len() == 4 {
            (
                parse_ascii_digits(tz.get(0..2)?)?,
                parse_ascii_digits(tz.get(2..4)?)?,
            )
        } else if tz.len() == 2 {
            (parse_ascii_digits(tz)?, 0)
        } else {
            return None;
        };
        if !(0..=23).contains(&th) || !(0..=59).contains(&tm) {
            return None;
        }
        sign * (th * 3600 + tm * 60) * 1000
    };
    let local_ms = (days * 86_400 + hour * 3600 + minute * 60 + second) as f64 * 1000.0 + millis;
    Some(local_ms - offset_ms as f64)
}

fn days_from_civil(year: i64, month: u32, day: u32) -> Option<i64> {
    let is_leap = (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
    let max_day = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap => 29,
        2 => 28,
        _ => return None,
    };
    if day > max_day {
        return None;
    }
    let y = year - i64::from(month <= 2);
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let m = i64::from(month);
    let d = i64::from(day);
    let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Some(era * 146_097 + doe - 719_468)
}

fn joins(layout: ActivityFeedVariant, newer: &ActivityEntry, entry: &ActivityEntry) -> bool {
    if layout == ActivityFeedVariant::Thread || actor_of(newer) != actor_of(entry) {
        return false;
    }
    if layout == ActivityFeedVariant::Ledger {
        return true;
    }
    match (time_of(newer), time_of(entry)) {
        (Some(a), Some(b)) => (a - b).abs() <= BURST_SPAN_MS,
        _ => false,
    }
}

fn runs_ranges<T>(items: &[T], same: impl Fn(&T, &T) -> bool) -> Vec<std::ops::Range<usize>> {
    let mut out: Vec<std::ops::Range<usize>> = Vec::new();
    for i in 0..items.len() {
        if let Some(last) = out.last_mut()
            && same(&items[last.end - 1], &items[i])
        {
            last.end = i + 1;
        } else {
            out.push(i..i + 1);
        }
    }
    out
}

fn key_groups(
    groups: &[&[ActivityEntry]],
    previous: &HashMap<String, String>,
    prefix: &str,
) -> Vec<String> {
    let mut used = HashSet::new();
    let mut out = Vec::with_capacity(groups.len());
    for group in groups {
        let mut key = group
            .iter()
            .filter_map(|e| previous.get(&e.id))
            .find(|k| !used.contains(*k))
            .cloned();
        if key.is_none() {
            let mut candidate = format!("{prefix}{}", group[0].id);
            while used.contains(&candidate) {
                candidate.push('+');
            }
            key = Some(candidate);
        }
        let chosen = key.unwrap_or_default();
        used.insert(chosen.clone());
        out.push(chosen);
    }
    out
}

fn count_param(value: Option<usize>, fallback: usize) -> usize {
    value.map_or(fallback, |n| n.max(1))
}

fn count_prepended(previous_ids: &[String], next_ids: &[String]) -> usize {
    let Some(old_first) = previous_ids.first() else {
        return 0;
    };
    let Some(first_index) = next_ids.iter().position(|id| id == old_first) else {
        return 0;
    };
    if first_index == 0 {
        return 0;
    }
    let previous: HashSet<&str> = previous_ids.iter().map(String::as_str).collect();
    next_ids[..first_index]
        .iter()
        .filter(|id| !previous.contains(id.as_str()))
        .count()
}

fn initials_of(name: &str) -> String {
    name.split_whitespace()
        .take(2)
        .filter_map(|part| part.chars().next())
        .collect()
}

#[cfg(any(target_arch = "wasm32", test))]
fn hash_fnv1a(s: &str) -> u32 {
    let mut x: u32 = 2_166_136_261;
    for ch in s.chars() {
        let mut buf = [0u16; 2];
        for unit in ch.encode_utf16(&mut buf) {
            x ^= u32::from(*unit);
            x = x.wrapping_mul(16_777_619);
        }
    }
    x
}

#[cfg(any(target_arch = "wasm32", test))]
fn spine_path(x: f64, y0: f64, y1: f64, key: &str, up: bool) -> String {
    use crate::motion::geometry::push_fixed;
    let dist = y1 - y0;
    let w = if hash_fnv1a(key) & 1 != 0 { 1.0 } else { -1.0 } * (dist / 14.0).min(3.0);
    let s = if up { y1 } else { y0 };
    let d = if up { -dist } else { dist };
    let mut out = String::with_capacity(96);
    out.push('M');
    push_fixed(&mut out, x, 2);
    out.push(' ');
    push_fixed(&mut out, s, 2);
    out.push('C');
    push_fixed(&mut out, x, 2);
    out.push(' ');
    push_fixed(&mut out, s + 0.26 * d, 2);
    out.push(' ');
    push_fixed(&mut out, x + w, 2);
    out.push(' ');
    push_fixed(&mut out, s + 0.31 * d, 2);
    out.push(' ');
    push_fixed(&mut out, x, 2);
    out.push(' ');
    push_fixed(&mut out, s + 0.5 * d, 2);
    out.push('C');
    push_fixed(&mut out, x - w, 2);
    out.push(' ');
    push_fixed(&mut out, s + 0.69 * d, 2);
    out.push(' ');
    push_fixed(&mut out, x, 2);
    out.push(' ');
    push_fixed(&mut out, s + 0.75 * d, 2);
    out.push(' ');
    push_fixed(&mut out, x, 2);
    out.push(' ');
    push_fixed(&mut out, s + d, 2);
    out
}

#[cfg(any(target_arch = "wasm32", test))]
fn lerp_points(a: &[(f64, f64)], b: &[(f64, f64)], m: f64) -> Vec<(f64, f64)> {
    a.iter()
        .zip(b.iter())
        .map(|(&(ax, ay), &(bx, by))| (ax + (bx - ax) * m, ay + (by - ay) * m))
        .collect()
}

fn has_attr(attrs: &[Attribute], target: &str) -> bool {
    attrs
        .iter()
        .any(|attr| attr.name.eq_ignore_ascii_case(target))
}

#[derive(Clone, Copy, Debug)]
struct Place {
    first: bool,
    last: bool,
    day_end: bool,
    size: usize,
}

#[derive(Clone, Debug)]
struct WindowState {
    ids: Vec<String>,
    limit: usize,
}

#[derive(Clone, Debug)]
enum RenderItem {
    GroupLabel {
        key: String,
        label: String,
        leaving: bool,
    },
    Row {
        key: String,
        entry: Box<ActivityEntry>,
        place: Place,
        leaving: bool,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum SnapshotItem {
    GroupLabel(String),
    Row(String),
}

impl SnapshotItem {
    fn key(&self) -> &str {
        match self {
            Self::GroupLabel(key) | Self::Row(key) => key,
        }
    }
}

/// Inserts entries that are currently animating out back into the display order near their prior position.
fn merge_leaving_items(
    mut active: Vec<RenderItem>,
    prev_snapshot: &[SnapshotItem],
    leaving_entries: &HashMap<String, (ActivityEntry, Place)>,
    leaving_labels: &HashMap<String, String>,
    is_active: impl Fn(&SnapshotItem) -> bool,
) -> Vec<RenderItem> {
    if leaving_entries.is_empty() && leaving_labels.is_empty() {
        return active;
    }
    // Each run of exits shares its next surviving neighbor, even after a reorder.
    let mut pending = Vec::new();
    for prev in prev_snapshot {
        if is_active(prev) {
            if !pending.is_empty()
                && let Some(idx) = active.iter().position(|item| match item {
                    RenderItem::GroupLabel { key, .. } | RenderItem::Row { key, .. } => {
                        key == prev.key()
                    }
                })
            {
                active.splice(idx..idx, pending.drain(..));
            }
        } else {
            match prev {
                SnapshotItem::Row(id) => {
                    if let Some((entry, place)) = leaving_entries.get(id) {
                        pending.push(RenderItem::Row {
                            key: id.clone(),
                            entry: Box::new(entry.clone()),
                            place: *place,
                            leaving: true,
                        });
                    }
                }
                SnapshotItem::GroupLabel(key) => {
                    if let Some(label) = leaving_labels.get(key) {
                        pending.push(RenderItem::GroupLabel {
                            key: key.clone(),
                            label: label.clone(),
                            leaving: true,
                        });
                    }
                }
            }
        }
    }
    active.extend(pending);
    active
}

/* ---------- browser scene: heights, thread spine, seed bloom, wash, bursts ---------- */

#[cfg(target_arch = "wasm32")]
mod scene {
    use std::cell::{Cell, RefCell};
    use std::collections::{HashMap, HashSet};
    use std::rc::Rc;

    use wasm_bindgen::JsCast;
    use web_sys::{Element, HtmlElement, MouseEvent, SvgElement, SvgGeometryElement};

    use super::{ActivityFeedVariant, UNFURL_MAX, lerp_points, spine_path};
    use crate::motion::browser::{
        dom::{self, ElementExt, Listener, Resizes, StyleExt},
        frame::{self, Ticker},
        timer::{self, Timer},
    };
    use crate::motion::geometry::{Spring, path as outline};
    use crate::ui::milestone_travel::{MarkShape, mark_points};

    type Pair = (f64, f64);

    const GAP: f64 = 18.0;
    const MARK_SCALE: f64 = 30.0 / 36.0;
    const BLOOM_MORPH_AT_MS: f64 = 170.0;
    const UNFURL_STAGGER_MS: f64 = 70.0;
    const BREATH_FOR_MS: f64 = 45_000.0;
    const WAIT_MAX_S: f64 = 4.0;

    const SPR_REMOVE: Pair = (300.0, 1.0);
    const SPR_RESTORE: Pair = (260.0, 0.78);
    const SPR_MARK_IN: Pair = (320.0, 0.6);
    const SPR_MARK_OUT: Pair = (380.0, 0.8);
    const SPR_THREAD_ARRIVE: Pair = (210.0, 0.72);
    const SPR_THREAD_UP: Pair = (150.0, 0.95);
    const SPR_SEED: Pair = (320.0, 0.6);
    const SPR_MORPH: Pair = (220.0, 0.6);
    const SPR_STAR_GROW: Pair = (260.0, 0.5);
    const SPR_SPIN: Pair = (170.0, 0.5);
    const SPR_HANDOFF: Pair = (380.0, 1.0);
    const SPR_AVATAR_IN: Pair = (340.0, 0.5);
    const SPR_UNFURL: Pair = (240.0, 0.85);
    const SPR_THREAD_DOWN: Pair = (220.0, 1.0);
    const SPR_LEDGER_ARRIVE: Pair = (300.0, 1.0);
    const SPR_LEDGER_WASH: Pair = (150.0, 1.0);
    const SPR_LEDGER_UNFURL: Pair = (300.0, 1.0);
    const SPR_BURSTS_ARRIVE: Pair = (240.0, 0.58);
    const SPR_BURSTS_GULP: Pair = (260.0, 0.45);
    const SPR_BURSTS_UNFURL: Pair = (240.0, 0.62);
    const SPR_BURSTS_OPEN: Pair = (260.0, 0.62);
    const SPR_BURSTS_CLOSE: Pair = (320.0, 0.9);

    const ROW_SEL: &str = "[data-activity-entry]";
    const LIST_SEL: &str = ".v-activity-feed__list";

    fn make_spring((k, z): Pair, x: f64) -> Spring {
        Spring {
            x,
            v: 0.0,
            to: x,
            k,
            z,
        }
    }

    fn tune(s: &mut Spring, (k, z): Pair) -> &mut Spring {
        s.k = k;
        s.z = z;
        s
    }

    fn at_rest(s: &Spring) -> bool {
        s.x == s.to && s.v == 0.0
    }

    fn same_html(a: &HtmlElement, b: &HtmlElement) -> bool {
        let ae: &Element = a.as_ref();
        let be: &Element = b.as_ref();
        ae == be
    }

    fn same_el(a: &HtmlElement, b: &Element) -> bool {
        let ae: &Element = a.as_ref();
        ae == b
    }

    fn is_leaving(el: &Element) -> bool {
        el.has_attribute("data-leaving")
    }

    fn mark_of(row: &Element) -> Option<HtmlElement> {
        row.query_selector(".v-activity-feed__mark")
            .ok()?
            .and_then(|el| el.dyn_into().ok())
    }

    fn fold_of(row: &Element) -> Option<Element> {
        let children = row.children();
        for i in 0..children.length() {
            let Some(card) = children.item(i) else {
                continue;
            };
            if !card.class_list().contains("v-activity-feed__card") {
                continue;
            }
            let inner = card.children();
            for j in 0..inner.length() {
                if let Some(el) = inner.item(j)
                    && el.tag_name().eq_ignore_ascii_case("DETAILS")
                {
                    return Some(el);
                }
            }
        }
        None
    }

    fn details_is_open(details: &Element) -> bool {
        details.has_attribute("open")
    }

    fn details_set_open(details: &Element, open: bool) {
        if open {
            details.attr("open", "");
        } else {
            let _ = details.remove_attribute("open");
        }
    }

    fn beside(el: &Element, next: bool) -> Option<HtmlElement> {
        let mut cursor = if next {
            el.next_element_sibling()
        } else {
            el.previous_element_sibling()
        };
        while let Some(node) = cursor {
            if !is_leaving(&node) {
                return node.dyn_into().ok();
            }
            cursor = if next {
                node.next_element_sibling()
            } else {
                node.previous_element_sibling()
            };
        }
        None
    }

    fn group_of(row: &Element) -> Vec<HtmlElement> {
        let mut start: Element = row.clone();
        while !start.has_attribute("data-first") {
            let Some(up) = beside(&start, false) else {
                break;
            };
            if !up.is(ROW_SEL) {
                break;
            }
            start = up.into();
        }
        let mut out = Vec::new();
        let mut cursor: Option<Element> = Some(start);
        while let Some(r) = cursor {
            if !r.is(ROW_SEL) {
                break;
            }
            let is_last = r.has_attribute("data-last");
            if let Ok(html) = r.clone().dyn_into::<HtmlElement>() {
                out.push(html);
            }
            if is_last {
                break;
            }
            cursor = beside(&r, true).map(Into::into);
        }
        out
    }

    fn natural_height(el: &HtmlElement) -> f64 {
        let was = el.inline("height");
        if was.is_empty() {
            return el.get_bounding_client_rect().height();
        }
        el.style_to("height", "");
        let h = el.get_bounding_client_rect().height();
        el.style_to("height", &was);
        h
    }

    fn set_height(el: &HtmlElement, h: f64) {
        el.style_to(
            "height",
            &format!("{}px", crate::motion::geometry::fixed(h.max(0.0), 2)),
        );
    }

    type FrameCb = Rc<RefCell<dyn FnMut(f64)>>;
    type DoneCb = Box<dyn FnOnce()>;

    struct HeightSpec {
        from: Option<f64>,
        to: Option<f64>,
        k: Pair,
        kick: f64,
        on_frame: Option<FrameCb>,
        done: Option<DoneCb>,
    }

    struct HeightAnim {
        el: HtmlElement,
        s: Spring,
        start: f64,
        to: Option<f64>,
        on_frame: Option<FrameCb>,
        done: Option<DoneCb>,
    }

    struct GlideAnim {
        owner: Option<Element>,
        s: Spring,
        paint: Box<dyn FnMut(f64)>,
        done: Option<Box<dyn FnOnce()>>,
    }

    struct WaitCond {
        owner: Option<Element>,
        left: f64,
        when: Box<dyn FnMut() -> bool>,
        run: Box<dyn FnOnce()>,
    }

    struct Blob {
        row: HtmlElement,
        s: Spring,
        m: Spring,
        rot: Spring,
        av: Spring,
        morphing: bool,
        handoff_done: bool,
        is_brand: bool,
        fill_olive: bool,
        el: SvgElement,
    }

    pub(super) struct SyncInput {
        pub layout: ActivityFeedVariant,
        pub ids: Vec<String>,
        pub revealed: Vec<String>,
        pub brand: HashSet<String>,
        pub allowed: bool,
        pub breathe: bool,
        pub layer: Option<SvgElement>,
    }

    struct Inner {
        host: HtmlElement,
        layout: ActivityFeedVariant,
        layer: Option<SvgElement>,
        spine: Option<SvgElement>,
        seeds: Option<SvgElement>,
        segments: Vec<SvgElement>,
        generation: u64,
        ids: Vec<String>,
        brand: HashSet<String>,
        started: bool,
        allowed: bool,
        breathe_on: bool,
        breath_id: Option<String>,
        breath_timer: Option<Timer>,
        heights: Vec<HeightAnim>,
        glides: Vec<GlideAnim>,
        waits: Vec<WaitCond>,
        timers: Vec<(u64, Timer)>,
        next_timer_id: u64,
        grow: HashMap<String, Rc<Cell<f64>>>,
        grow_dir: HashMap<String, bool>,
        blobs: Vec<Blob>,
        mark_scale: Vec<(HtmlElement, f64)>,
        rest_heights: Vec<(Element, f64)>,
        known: Vec<Element>,
        gone: Vec<Element>,
        last_time: Option<f64>,
        ticker: Option<Ticker>,
    }

    impl Inner {
        fn is_gone(&self, el: &Element) -> bool {
            self.gone.iter().any(|g| g == el)
        }

        fn is_known(&self, el: &Element) -> bool {
            self.known.iter().any(|k| k == el)
        }

        fn mark_known(&mut self, el: &Element) {
            if !self.is_known(el) {
                self.known.push(el.clone());
            }
        }

        fn get_rest(&self, el: &Element) -> Option<f64> {
            self.rest_heights
                .iter()
                .find(|(e, _)| e == el)
                .map(|(_, h)| *h)
        }

        fn set_rest(&mut self, el: &Element, h: f64) {
            if let Some(entry) = self.rest_heights.iter_mut().find(|(e, _)| e == el) {
                entry.1 = h;
            } else {
                self.rest_heights.push((el.clone(), h));
            }
        }

        fn get_mark_scale(&self, row: &HtmlElement) -> f64 {
            self.mark_scale
                .iter()
                .find(|(e, _)| same_html(e, row))
                .map_or(1.0, |(_, s)| *s)
        }

        fn set_mark_scale_val(&mut self, row: &HtmlElement, scale: f64) {
            if let Some(entry) = self.mark_scale.iter_mut().find(|(e, _)| same_html(e, row)) {
                entry.1 = scale;
            } else {
                self.mark_scale.push((row.clone(), scale));
            }
        }

        fn remove_mark_scale(&mut self, row: &HtmlElement) {
            self.mark_scale.retain(|(e, _)| !same_html(e, row));
        }

        fn scale_mark_dom(row: &HtmlElement, scale: f64) {
            if let Some(m) = mark_of(row) {
                if (scale - 1.0).abs() < f64::EPSILON {
                    m.style_to("transform", "");
                } else {
                    m.style_to("transform", &format!("scale({scale:.3})"));
                }
            }
        }

        fn set_mark(&mut self, row: &HtmlElement, scale: f64) {
            if self.is_gone(row.as_ref()) {
                return;
            }
            self.set_mark_scale_val(row, scale);
            Self::scale_mark_dom(row, scale);
        }

        fn show_mark(&mut self, row: &HtmlElement) {
            let _ = row.remove_attribute("data-mark");
            Self::scale_mark_dom(row, 1.0);
            self.remove_mark_scale(row);
        }

        fn row_of(&self, id: &str) -> Option<HtmlElement> {
            let list = self.host.query_selector(LIST_SEL).ok()??;
            let children = list.children();
            for i in 0..children.length() {
                let Some(el) = children.item(i) else { continue };
                if !is_leaving(&el)
                    && el.get_attribute("data-activity-entry").as_deref() == Some(id)
                {
                    return el.dyn_into().ok();
                }
            }
            None
        }

        fn boxes(&self) -> Vec<HtmlElement> {
            let Some(list) = self.host.query_selector(LIST_SEL).ok().flatten() else {
                return Vec::new();
            };
            let children = list.children();
            let mut out = Vec::new();
            for i in 0..children.length() {
                if let Some(el) = children.item(i)
                    && !is_leaving(&el)
                    && let Ok(html) = el.dyn_into::<HtmlElement>()
                {
                    out.push(html);
                }
            }
            out
        }

        fn rest_of(&self, el: &HtmlElement) -> f64 {
            if let Some(a) = self.heights.iter().find(|h| same_html(&h.el, el))
                && let Some(target) = a.to
            {
                return target;
            }
            natural_height(el)
        }

        fn record(&mut self) {
            let els = self.boxes();
            for el in els {
                let h = self.rest_of(&el);
                self.set_rest(el.as_ref(), h);
            }
        }

        fn drift(&mut self, el: Option<HtmlElement>) -> f64 {
            let Some(el) = el else { return 0.0 };
            let was = self.get_rest(el.as_ref());
            let now = self.rest_of(&el);
            self.set_rest(el.as_ref(), now);
            match was {
                Some(w) if (w - now).abs() >= 0.5 => w - now,
                _ => 0.0,
            }
        }

        fn with_labels(&self, rows: &[HtmlElement]) -> Vec<HtmlElement> {
            let mut out: Vec<HtmlElement> = Vec::new();
            for row in rows {
                if let Some(label) = beside(row.as_ref(), false)
                    && !label.is(ROW_SEL)
                    && !self.is_known(label.as_ref())
                    && !out.iter().any(|e| same_html(e, &label))
                {
                    out.push(label);
                }
                out.push(row.clone());
            }
            out
        }

        fn starts_of(&mut self, set: &[HtmlElement]) -> Vec<f64> {
            let mut from = vec![0.0; set.len()];
            if let (Some(first), Some(last)) = (set.first(), set.last()) {
                let d_prev = self.drift(beside(first.as_ref(), false)).max(0.0);
                from[0] = d_prev;
                let d_next = self.drift(beside(last.as_ref(), true)).max(0.0);
                let last_idx = from.len() - 1;
                from[last_idx] += d_next;
            }
            from
        }

        fn anim_height(&mut self, el: HtmlElement, spec: HeightSpec) {
            let HeightSpec {
                from,
                to,
                k,
                kick,
                on_frame,
                done,
            } = spec;
            if let Some(a) = self.heights.iter_mut().find(|h| same_html(&h.el, &el)) {
                if let Some(f) = from {
                    a.s.x = f;
                }
                a.start = a.s.x;
                tune(&mut a.s, k).v += kick;
                a.to = to;
                a.on_frame = on_frame;
                a.done = done;
                let h = a.s.x;
                el.attr("data-moving", "");
                set_height(&el, h);
            } else {
                let x = from.unwrap_or_else(|| el.get_bounding_client_rect().height());
                let mut s = make_spring(k, x);
                s.v += kick;
                el.attr("data-moving", "");
                set_height(&el, x);
                self.heights.push(HeightAnim {
                    el,
                    s,
                    start: x,
                    to,
                    on_frame,
                    done,
                });
            }
        }

        fn hold(el: &HtmlElement, h: f64) {
            el.attr("data-moving", "");
            set_height(el, h);
        }

        fn release_el(&mut self, el: &HtmlElement) {
            self.heights.retain(|h| !same_html(&h.el, el));
            el.style_to("height", "");
            let _ = el.remove_attribute("data-moving");
        }

        fn add_glide(
            &mut self,
            owner: Option<Element>,
            (from, to): Pair,
            k: Pair,
            velocity: f64,
            mut paint: Box<dyn FnMut(f64)>,
            done: Option<Box<dyn FnOnce()>>,
        ) {
            let mut s = make_spring(k, from);
            s.to = to;
            s.v = velocity;
            paint(from);
            self.glides.push(GlideAnim {
                owner,
                s,
                paint,
                done,
            });
        }

        fn hold_thread(&mut self, key: String, dir_up: bool) -> Rc<Cell<f64>> {
            let cell = Rc::new(Cell::new(0.0));
            self.grow.insert(key.clone(), Rc::clone(&cell));
            self.grow_dir.insert(key, dir_up);
            cell
        }

        fn release_thread(&mut self, key: String, gr: Rc<Cell<f64>>, k: Pair) {
            let from = gr.get();
            let gr_paint = Rc::clone(&gr);
            self.add_glide(
                None,
                (from, 1.0),
                k,
                0.0,
                Box::new(move |x| gr_paint.set(x)),
                None,
            );
            // Clean up map entry once done via a wait condition
            let key_done = key.clone();
            let gr_done = Rc::clone(&gr);
            self.waits.push(WaitCond {
                owner: None,
                left: WAIT_MAX_S,
                when: Box::new(move || gr_done.get() >= 0.999),
                run: Box::new(|| {}),
            });
            let _ = key_done;
        }

        fn draw(&mut self) {
            let (Some(layer), Some(spine), Some(seeds)) =
                (self.layer.clone(), self.spine.clone(), self.seeds.clone())
            else {
                return;
            };
            if self.layout != ActivityFeedVariant::Thread {
                for p in &self.segments {
                    p.attr("display", "none");
                }
                return;
            }
            let bb = layer.get_bounding_client_rect();
            let mut pts: Vec<(String, f64, f64, f64)> = Vec::new();
            if let Ok(rows) = self
                .host
                .query_selector_all(&format!("{ROW_SEL}:not([data-leaving])"))
            {
                for i in 0..rows.length() {
                    let Some(node) = rows.item(i) else { continue };
                    let Ok(row) = node.dyn_into::<HtmlElement>() else {
                        continue;
                    };
                    let Some(m) = mark_of(&row) else { continue };
                    let rc = m.get_bounding_client_rect();
                    if rc.width() == 0.0 {
                        continue;
                    }
                    let key = row.get_attribute("data-activity-entry").unwrap_or_default();
                    let ms = self.get_mark_scale(&row).clamp(0.0, 1.0);
                    pts.push((
                        key,
                        rc.left() - bb.left() + rc.width() / 2.0,
                        rc.top() - bb.top() + rc.height() / 2.0,
                        ms,
                    ));
                }
            }
            let mut n = 0usize;
            for pair in pts.windows(2) {
                let (ak, ax, ay, ams) = &pair[0];
                let (bk, _bx, by, bms) = &pair[1];
                let y0 = ay + GAP * ams;
                let y1 = by - GAP * bms;
                if y1 - y0 < 3.0 {
                    continue;
                }
                let key = format!("{ak}>{bk}");
                let gr = self
                    .grow
                    .get(&key)
                    .map(|c| (c.get(), *self.grow_dir.get(&key).unwrap_or(&false)));
                let g = gr.map_or(1.0, |(x, _)| x.clamp(0.0, 1.0));
                if g <= 0.001 {
                    continue;
                }
                let p = if let Some(existing) = self.segments.get(n) {
                    existing.clone()
                } else if let Some(created) =
                    dom::svg("path", &[("class", "v-activity-feed__spine")])
                {
                    let _ = spine.append_child(&created);
                    self.segments.push(created.clone());
                    created
                } else {
                    continue;
                };
                n += 1;
                let up = gr.is_some_and(|(_, u)| u);
                let d = spine_path(*ax, y0, y1, &key, up);
                p.attr("d", &d);
                if gr.is_some() {
                    if let Ok(geom) = p.clone().dyn_into::<SvgGeometryElement>() {
                        let len = f64::from(geom.get_total_length());
                        p.attr("stroke-dasharray", &format!("{len:.2} {:.2}", len + 8.0));
                        p.attr("stroke-dashoffset", &format!("{:.2}", len * (1.0 - g)));
                    }
                } else {
                    let _ = p.remove_attribute("stroke-dasharray");
                    let _ = p.remove_attribute("stroke-dashoffset");
                }
                let _ = p.remove_attribute("display");
            }
            for seg in self.segments.iter().skip(n) {
                seg.attr("display", "none");
            }
            let pebble = mark_points(MarkShape::Pebble);
            let star = mark_points(MarkShape::Star);
            let _ = seeds;
            for b in &self.blobs {
                let Some(m) = mark_of(&b.row) else { continue };
                let rc = m.get_bounding_client_rect();
                let x = rc.left() - bb.left() + rc.width() / 2.0;
                let y = rc.top() - bb.top() + rc.height() / 2.0;
                let sc = MARK_SCALE * b.s.x.max(0.0);
                b.el.attr(
                    "transform",
                    &format!(
                        "translate({x:.2} {y:.2}) scale({sc:.3}) rotate({:.2})",
                        b.rot.x
                    ),
                );
                let pts_b = if b.morphing { star } else { pebble };
                let lerped = lerp_points(pebble, pts_b, b.m.x.clamp(-0.25, 1.25));
                b.el.attr("d", &outline(&lerped, true));
                b.el.attr("data-fill", if b.fill_olive { "olive" } else { "pink" });
            }
        }

        fn apply_breath(&mut self) {
            if let Ok(list) = self.host.query_selector_all("[data-breath]") {
                for i in 0..list.length() {
                    if let Some(Ok(el)) = list.item(i).map(|n| n.dyn_into::<Element>()) {
                        let _ = el.remove_attribute("data-breath");
                    }
                }
            }
            if !self.breathe_on {
                return;
            }
            let Some(ref id) = self.breath_id else {
                return;
            };
            if self.ids.first().map(String::as_str) != Some(id.as_str()) {
                return;
            }
            if let Some(row) = self.row_of(id) {
                row.attr("data-breath", "");
            }
        }

        fn adopt_cards(&self) {
            if self.layout != ActivityFeedVariant::Bursts {
                return;
            }
            let settle_card = |card: &mut Vec<HtmlElement>| {
                if let Some(model) = card.iter().find(|r| self.is_known(r.as_ref()))
                    && let Some(fold) = fold_of(model.as_ref())
                {
                    let open = details_is_open(&fold) && !fold.has_attribute("data-closing");
                    for r in card.iter() {
                        if let Some(d) = fold_of(r.as_ref())
                            && !d.has_attribute("data-closing")
                            && details_is_open(&d) != open
                        {
                            details_set_open(&d, open);
                        }
                    }
                }
                card.clear();
            };
            let mut card: Vec<HtmlElement> = Vec::new();
            for el in self.boxes() {
                if !el.is(ROW_SEL) {
                    continue;
                }
                if el.has_attribute("data-first") && !card.is_empty() {
                    settle_card(&mut card);
                }
                let is_last = el.has_attribute("data-last");
                card.push(el);
                if is_last {
                    settle_card(&mut card);
                }
            }
            settle_card(&mut card);
        }

        fn open_card(&mut self, row: &Element) {
            for r in group_of(row) {
                if let Some(d) = fold_of(r.as_ref()) {
                    let _ = d.remove_attribute("data-closing");
                    details_set_open(&d, true);
                }
                if self
                    .heights
                    .iter()
                    .any(|h| same_html(&h.el, &r) && h.to.is_some())
                {
                    self.release_el(&r);
                }
            }
        }

        fn forget(&mut self, el: &Element) {
            if !self.is_gone(el) {
                self.gone.push(el.clone());
            }
            self.heights.retain(|h| !same_el(&h.el, el));
            self.mark_scale.retain(|(r, _)| !same_el(r, el));
            self.glides.retain(|g| g.owner.as_ref() != Some(el));
            self.waits.retain(|w| w.owner.as_ref() != Some(el));
            self.blobs.retain(|b| {
                if same_el(&b.row, el) {
                    b.el.remove();
                    false
                } else {
                    true
                }
            });
        }

        fn settle(&mut self) {
            self.generation = self.generation.wrapping_add(1);
            self.timers.clear();
            self.waits.clear();
            let sized = std::mem::take(&mut self.heights);
            for mut a in sized {
                if a.to.is_none() {
                    a.el.style_to("height", "");
                    let _ = a.el.remove_attribute("data-moving");
                }
                if let Some(done) = a.done.take() {
                    done();
                }
            }
            if let Ok(list) = self
                .host
                .query_selector_all("[data-moving]:not([data-leaving])")
            {
                for i in 0..list.length() {
                    if let Some(Ok(el)) = list.item(i).map(|n| n.dyn_into::<HtmlElement>()) {
                        el.style_to("height", "");
                        let _ = el.remove_attribute("data-moving");
                    }
                }
            }
            let glides = std::mem::take(&mut self.glides);
            for mut g in glides {
                (g.paint)(g.s.to);
                if let Some(done) = g.done.take() {
                    done();
                }
            }
            for b in self.blobs.drain(..) {
                b.el.remove();
            }
            self.grow.clear();
            self.grow_dir.clear();
            self.mark_scale.clear();
            if let Ok(list) = self
                .host
                .query_selector_all("[data-mark],[data-arriving],[data-slide]")
            {
                for i in 0..list.length() {
                    if let Some(Ok(el)) = list.item(i).map(|n| n.dyn_into::<Element>()) {
                        let _ = el.remove_attribute("data-mark");
                        let _ = el.remove_attribute("data-arriving");
                        let _ = el.remove_attribute("data-slide");
                    }
                }
            }
            if let Ok(list) = self.host.query_selector_all(".v-activity-feed__mark") {
                for i in 0..list.length() {
                    if let Some(Ok(m)) = list.item(i).map(|n| n.dyn_into::<HtmlElement>()) {
                        m.style_to("transform", "");
                    }
                }
            }
            if let Ok(list) = self
                .host
                .query_selector_all(".v-activity-feed__wash[data-on]")
            {
                for i in 0..list.length() {
                    if let Some(Ok(w)) = list.item(i).map(|n| n.dyn_into::<HtmlElement>()) {
                        w.style_to("clip-path", "");
                        let _ = w.remove_attribute("data-on");
                    }
                }
            }
            self.ticker = None;
            self.last_time = None;
        }

        fn start_wash(&mut self, row: &HtmlElement) {
            let Some(w) = row
                .query_selector(".v-activity-feed__wash")
                .ok()
                .flatten()
                .and_then(|el| el.dyn_into::<HtmlElement>().ok())
            else {
                return;
            };
            w.attr("data-on", "");
            let w_paint = w.clone();
            let w_done = w;
            let owner: Element = row.clone().into();
            self.add_glide(
                Some(owner),
                (0.0, 1.0),
                SPR_LEDGER_WASH,
                0.0,
                Box::new(move |x| {
                    w_paint.style_to(
                        "clip-path",
                        &format!("inset(0 {:.2}% 0 0 round 8px)", (1.0 - x) * 100.0),
                    );
                }),
                Some(Box::new(move || {
                    w_done.style_to("clip-path", "");
                    let _ = w_done.remove_attribute("data-on");
                })),
            );
        }

        fn start_mark_in(&mut self, row: &HtmlElement) {
            let _ = row.remove_attribute("data-mark");
            let r_paint = row.clone();
            let r_done = row.clone();
            let owner: Element = row.clone().into();
            self.add_glide(
                Some(owner),
                (0.4, 1.0),
                SPR_MARK_IN,
                0.0,
                Box::new(move |x| {
                    Self::scale_mark_dom(&r_paint, x);
                }),
                Some(Box::new(move || {
                    let _ = r_done.remove_attribute("data-mark");
                    Self::scale_mark_dom(&r_done, 1.0);
                })),
            );
        }

        fn has_active_work(&self) -> bool {
            !self.heights.is_empty()
                || !self.glides.is_empty()
                || !self.blobs.is_empty()
                || !self.waits.is_empty()
        }
    }

    pub(super) struct Scene {
        inner: Rc<RefCell<Inner>>,
        _resize: Option<Resizes>,
        _click: Listener,
        _toggle: Listener,
        _fonts: dom::FontsReadyGuard,
    }

    impl Scene {
        pub(super) fn new(host: HtmlElement) -> Self {
            let inner = Rc::new(RefCell::new(Inner {
                host: host.clone(),
                layout: ActivityFeedVariant::Thread,
                layer: None,
                spine: None,
                seeds: None,
                segments: Vec::new(),
                generation: 0,
                ids: Vec::new(),
                brand: HashSet::new(),
                started: false,
                allowed: false,
                breathe_on: false,
                breath_id: None,
                breath_timer: None,
                heights: Vec::new(),
                glides: Vec::new(),
                waits: Vec::new(),
                timers: Vec::new(),
                next_timer_id: 0,
                grow: HashMap::new(),
                grow_dir: HashMap::new(),
                blobs: Vec::new(),
                mark_scale: Vec::new(),
                rest_heights: Vec::new(),
                known: Vec::new(),
                gone: Vec::new(),
                last_time: None,
                ticker: None,
            }));

            let inner_resize = Rc::clone(&inner);
            let resize = Resizes::new(move |_| {
                let mut st = inner_resize.borrow_mut();
                if st.heights.is_empty() {
                    st.record();
                }
                st.draw();
            });
            if let Some(ref r) = resize {
                r.observe(host.as_ref());
            }

            let inner_click = Rc::clone(&inner);
            let click = dom::listen_active(host.as_ref(), "click", move |ev: MouseEvent| {
                let Some(target) = ev.target().and_then(|t| t.dyn_into::<Element>().ok()) else {
                    return;
                };
                let Some(summary) = target.within("summary.v-activity-feed__card-head") else {
                    return;
                };
                let Some(details) = summary.parent_element() else {
                    return;
                };
                if !details.tag_name().eq_ignore_ascii_case("DETAILS") {
                    return;
                }
                if toggle_details(&inner_click, &details) {
                    ev.prevent_default();
                }
            });

            let inner_toggle = Rc::clone(&inner);
            let toggle = dom::capture(host.as_ref(), "toggle", move |ev: web_sys::Event| {
                let Some(details) = ev.target().and_then(|t| t.dyn_into::<Element>().ok()) else {
                    return;
                };
                if !details.tag_name().eq_ignore_ascii_case("DETAILS") {
                    return;
                }
                if !details_is_open(&details) || details.has_attribute("data-closing") {
                    return;
                }
                let Some(row) = details.within(ROW_SEL) else {
                    return;
                };
                let should_open = group_of(&row)
                    .iter()
                    .any(|r| fold_of(r.as_ref()).is_some_and(|d| !details_is_open(&d)));
                if should_open {
                    inner_toggle.borrow_mut().open_card(&row);
                }
            });

            let inner_fonts = Rc::clone(&inner);
            let fonts = dom::on_fonts_ready_guard(move || {
                if let Ok(mut st) = inner_fonts.try_borrow_mut() {
                    if st.heights.is_empty() {
                        st.record();
                    }
                    st.draw();
                }
            });

            Self {
                inner,
                _resize: resize,
                _click: click,
                _toggle: toggle,
                _fonts: fonts,
            }
        }

        pub(super) fn sync(&self, next: SyncInput) {
            let mut st = self.inner.borrow_mut();
            let relayout = next.layout != st.layout;
            if next.layer.as_ref() != st.layer.as_ref() {
                st.layer = next.layer.clone();
                st.segments.clear();
                st.spine = None;
                st.seeds = None;
                if let Some(layer) = st.layer.clone() {
                    while let Some(child) = layer.first_child() {
                        let _ = layer.remove_child(&child);
                    }
                    if let Some(sp) = dom::svg("g", &[]) {
                        let _ = layer.append_child(&sp);
                        st.spine = Some(sp);
                    }
                    if let Some(sd) = dom::svg("g", &[]) {
                        let _ = layer.append_child(&sd);
                        st.seeds = Some(sd);
                    }
                }
            }
            st.layout = next.layout;
            st.brand = next.brand;
            st.allowed = next.allowed;
            st.breathe_on = next.breathe;
            let before: HashSet<String> = st.ids.iter().cloned().collect();
            let had_rows = !st.ids.is_empty();
            st.ids = next.ids;
            if !relayout {
                st.adopt_cards();
            }
            if !st.started || relayout || !st.allowed || dom::hidden() {
                st.settle();
                if relayout {
                    st.breath_id = None;
                }
            } else {
                let fresh: Vec<String> = st
                    .ids
                    .iter()
                    .filter(|id| !before.contains(*id))
                    .cloned()
                    .collect();
                let first_kept = st.ids.iter().position(|id| before.contains(id));
                let top = first_kept.unwrap_or(st.ids.len());
                let arrivals: Vec<String> = fresh
                    .iter()
                    .filter(|id| st.ids.iter().position(|x| x == *id).unwrap_or(top) < top)
                    .cloned()
                    .collect();
                let shown: HashSet<String> = next.revealed.into_iter().collect();
                let reveals: Vec<String> = fresh
                    .iter()
                    .filter(|id| {
                        shown.contains(*id)
                            && st.ids.iter().position(|x| x == *id).unwrap_or(0) >= top
                    })
                    .cloned()
                    .collect();
                if !arrivals.is_empty() && arrivals.len() <= UNFURL_MAX {
                    let rows: Vec<HtmlElement> =
                        arrivals.iter().filter_map(|id| st.row_of(id)).collect();
                    drop(st);
                    arrive(&self.inner, rows);
                    let mut st2 = self.inner.borrow_mut();
                    if had_rows || arrivals.len() == 1 {
                        schedule_breath(&self.inner, &mut st2, arrivals[0].clone());
                    }
                    st = st2;
                }
                if !reveals.is_empty() {
                    let rows: Vec<HtmlElement> =
                        reveals.iter().filter_map(|id| st.row_of(id)).collect();
                    drop(st);
                    unfurl(&self.inner, rows);
                    st = self.inner.borrow_mut();
                }
            }
            st.started = true;
            let boxes = st.boxes();
            for el in boxes {
                st.mark_known(el.as_ref());
            }
            st.record();
            st.apply_breath();
            st.draw();
            if st.has_active_work() {
                drop(st);
                wake(&self.inner);
            }
        }

        pub(super) fn leave(&self, el: HtmlElement, done: impl FnOnce() + 'static) {
            let (allowed, hidden, connected) = {
                let st = self.inner.borrow();
                (st.allowed, dom::hidden(), el.is_connected())
            };
            if !allowed || hidden || !connected {
                self.inner.borrow_mut().forget(el.as_ref());
                done();
                return;
            }
            let inner_done = Rc::clone(&self.inner);
            let el_done = el.clone();
            let mut st = self.inner.borrow_mut();
            let from = (el.get_bounding_client_rect().height()
                + st.drift(beside(el.as_ref(), false))
                + st.drift(beside(el.as_ref(), true)))
            .max(0.0);
            if st.layout == ActivityFeedVariant::Thread && el.is(ROW_SEL) {
                let cur_scale = st.get_mark_scale(&el);
                let el_mark = el.clone();
                let owner: Element = el.clone().into();
                st.add_glide(
                    Some(owner),
                    (cur_scale, 0.0),
                    SPR_MARK_OUT,
                    2.5,
                    Box::new(move |x| Inner::scale_mark_dom(&el_mark, x.max(0.0))),
                    None,
                );
            }
            st.anim_height(
                el,
                HeightSpec {
                    from: Some(from),
                    to: Some(0.0),
                    k: SPR_REMOVE,
                    kick: 0.0,
                    on_frame: None,
                    done: Some(Box::new(move || {
                        if let Ok(mut inner) = inner_done.try_borrow_mut() {
                            inner.forget(el_done.as_ref());
                        }
                        done();
                    })),
                },
            );
            st.draw();
            drop(st);
            wake(&self.inner);
        }

        pub(super) fn stay(&self, el: &HtmlElement) {
            let mut st = self.inner.borrow_mut();
            let closing = st
                .heights
                .iter()
                .any(|h| same_html(&h.el, el) && h.to == Some(0.0));
            if !closing {
                return;
            }
            if let Some(a) = st.heights.iter_mut().find(|h| same_html(&h.el, el)) {
                a.done = None;
            }
            let owner: Element = el.clone().into();
            st.glides.retain(|g| g.owner.as_ref() != Some(&owner));
            st.anim_height(
                el.clone(),
                HeightSpec {
                    from: None,
                    to: None,
                    k: SPR_RESTORE,
                    kick: 0.0,
                    on_frame: None,
                    done: None,
                },
            );
            if el.is(ROW_SEL) {
                st.show_mark(el);
            }
            drop(st);
            wake(&self.inner);
        }

        pub(super) fn open_card(&self, row: &Element) {
            self.inner.borrow_mut().open_card(row);
        }

        pub(super) fn destroy(&self) {
            let mut st = self.inner.borrow_mut();
            st.settle();
            st.breath_timer = None;
            if let Some(ref layer) = st.layer {
                while let Some(child) = layer.first_child() {
                    let _ = layer.remove_child(&child);
                }
            }
        }
    }

    fn schedule_breath(inner: &Rc<RefCell<Inner>>, st: &mut Inner, id: String) {
        st.breath_id = Some(id);
        let inner_weak = Rc::downgrade(inner);
        st.breath_timer = Some(timer::after(BREATH_FOR_MS, move || {
            let Some(rc) = inner_weak.upgrade() else {
                return;
            };
            if let Ok(mut st) = rc.try_borrow_mut() {
                st.breath_timer = None;
                st.breath_id = None;
                st.apply_breath();
            }
        }));
    }

    fn schedule_after(
        inner: &Rc<RefCell<Inner>>,
        ms: f64,
        owner: Option<Element>,
        f: impl FnOnce(&Rc<RefCell<Inner>>) + 'static,
    ) {
        let (generation, tid) = {
            let mut st = inner.borrow_mut();
            let tid = st.next_timer_id;
            st.next_timer_id = st.next_timer_id.wrapping_add(1);
            (st.generation, tid)
        };
        let inner_weak = Rc::downgrade(inner);
        let t = timer::after(ms, move || {
            let Some(rc) = inner_weak.upgrade() else {
                return;
            };
            let proceed = {
                let Ok(mut st) = rc.try_borrow_mut() else {
                    return;
                };
                st.timers.retain(|(id, _)| *id != tid);
                st.generation == generation && owner.as_ref().is_none_or(|el| !st.is_gone(el))
            };
            if proceed {
                f(&rc);
                wake(&rc);
            }
        });
        inner.borrow_mut().timers.push((tid, t));
    }

    fn arrive(inner: &Rc<RefCell<Inner>>, rows: Vec<HtmlElement>) {
        let mut st = inner.borrow_mut();
        let set = st.with_labels(&rows);
        let starts = st.starts_of(&set);
        let layout = st.layout;
        for (idx, el) in set.into_iter().enumerate() {
            let start = starts[idx];
            if !el.is(ROW_SEL) {
                let k = match layout {
                    ActivityFeedVariant::Thread => SPR_THREAD_ARRIVE,
                    ActivityFeedVariant::Ledger => SPR_LEDGER_ARRIVE,
                    ActivityFeedVariant::Bursts => SPR_BURSTS_ARRIVE,
                };
                st.anim_height(
                    el,
                    HeightSpec {
                        from: Some(start),
                        to: None,
                        k,
                        kick: 0.0,
                        on_frame: None,
                        done: None,
                    },
                );
                continue;
            }
            if layout == ActivityFeedVariant::Ledger {
                st.anim_height(
                    el.clone(),
                    HeightSpec {
                        from: Some(start),
                        to: None,
                        k: SPR_LEDGER_ARRIVE,
                        kick: 0.0,
                        on_frame: None,
                        done: None,
                    },
                );
                st.start_wash(&el);
                continue;
            }
            if layout == ActivityFeedVariant::Bursts {
                if let Some(fold) = fold_of(el.as_ref())
                    && !details_is_open(&fold)
                {
                    st.anim_height(
                        el,
                        HeightSpec {
                            from: Some(start),
                            to: None,
                            k: SPR_BURSTS_GULP,
                            kick: 160.0,
                            on_frame: None,
                            done: None,
                        },
                    );
                    continue;
                }
                el.attr("data-slide", "");
                let el_frame = el.clone();
                st.anim_height(
                    el,
                    HeightSpec {
                        from: Some(start),
                        to: None,
                        k: SPR_BURSTS_ARRIVE,
                        kick: 0.0,
                        on_frame: Some(Rc::new(RefCell::new(move |p| {
                            if p > 0.35 {
                                let _ = el_frame.remove_attribute("data-slide");
                            }
                        }))),
                        done: None,
                    },
                );
                continue;
            }
            let id = el.get_attribute("data-activity-entry").unwrap_or_default();
            let pos = st.ids.iter().position(|x| x == &id);
            let next = pos.and_then(|i| st.ids.get(i + 1).cloned());
            let key = next.map(|n| format!("{id}>{n}"));
            let gr = key.as_ref().map(|k| st.hold_thread(k.clone(), true));
            let is_brand = st.brand.contains(&id);
            el.attr("data-mark", "hidden");
            el.attr("data-arriving", "");
            st.set_mark(&el, 0.0);
            let mut shown = false;
            let mut threaded = false;
            let el_frame = el.clone();
            let inner_frame = Rc::downgrade(inner);
            st.anim_height(
                el,
                HeightSpec {
                    from: Some(start),
                    to: None,
                    k: SPR_THREAD_ARRIVE,
                    kick: 0.0,
                    on_frame: Some(Rc::new(RefCell::new(move |p| {
                        if !shown && p > 0.55 {
                            shown = true;
                            let _ = el_frame.remove_attribute("data-arriving");
                        }
                        if !threaded && p > 0.8 {
                            threaded = true;
                            let Some(rc) = inner_frame.upgrade() else {
                                return;
                            };
                            if let (Some(k), Some(g)) = (key.clone(), gr.clone()) {
                                let mut s = rc.borrow_mut();
                                s.release_thread(k, Rc::clone(&g), SPR_THREAD_UP);
                                let el_bloom = el_frame.clone();
                                let owner: Element = el_frame.clone().into();
                                let inner_b = Rc::downgrade(&rc);
                                s.waits.push(WaitCond {
                                    owner: Some(owner),
                                    left: WAIT_MAX_S,
                                    when: Box::new(move || g.get() > 0.85),
                                    run: Box::new(move || {
                                        if let Some(rc2) = inner_b.upgrade() {
                                            start_bloom(&rc2, el_bloom, is_brand);
                                        }
                                    }),
                                });
                            } else {
                                let el_b = el_frame.clone();
                                let inner_b = Rc::downgrade(&rc);
                                rc.borrow_mut().waits.push(WaitCond {
                                    owner: Some(el_b.clone().into()),
                                    left: WAIT_MAX_S,
                                    when: Box::new(|| true),
                                    run: Box::new(move || {
                                        if let Some(rc2) = inner_b.upgrade() {
                                            start_bloom(&rc2, el_b, is_brand);
                                        }
                                    }),
                                });
                            }
                        }
                    }))),
                    done: None,
                },
            );
        }
        drop(st);
        wake(inner);
    }

    fn unfurl(inner: &Rc<RefCell<Inner>>, revealed: Vec<HtmlElement>) {
        let slice_len = revealed.len().min(UNFURL_MAX);
        let mut st = inner.borrow_mut();
        let set = st.with_labels(&revealed[..slice_len]);
        let starts = st.starts_of(&set);
        let layout = st.layout;
        for (i, el) in set.iter().enumerate() {
            Inner::hold(el, starts[i]);
            if !el.is(ROW_SEL) {
                continue;
            }
            if layout == ActivityFeedVariant::Bursts {
                el.attr("data-slide", "");
            }
            if layout != ActivityFeedVariant::Thread {
                continue;
            }
            let id = el.get_attribute("data-activity-entry").unwrap_or_default();
            let pos = st.ids.iter().position(|x| x == &id);
            let prev = pos
                .and_then(|idx| idx.checked_sub(1))
                .and_then(|idx| st.ids.get(idx).cloned());
            el.attr("data-mark", "hidden");
            el.attr("data-arriving", "");
            st.set_mark(el, 0.0);
            if let Some(prev_id) = prev {
                st.hold_thread(format!("{prev_id}>{id}"), false);
            }
        }
        drop(st);
        for (i, el) in set.into_iter().enumerate() {
            let start = starts[i];
            if i == 0 {
                unfurl_one(inner, el, start, layout);
            } else {
                let owner: Element = el.clone().into();
                schedule_after(
                    inner,
                    i as f64 * UNFURL_STAGGER_MS,
                    Some(owner),
                    move |rc| {
                        unfurl_one(rc, el, start, layout);
                    },
                );
            }
        }
        wake(inner);
    }

    fn unfurl_one(
        inner: &Rc<RefCell<Inner>>,
        el: HtmlElement,
        start: f64,
        layout: ActivityFeedVariant,
    ) {
        let mut st = inner.borrow_mut();
        if !el.is(ROW_SEL) || layout == ActivityFeedVariant::Ledger {
            let k = match layout {
                ActivityFeedVariant::Thread => SPR_UNFURL,
                ActivityFeedVariant::Ledger => SPR_LEDGER_UNFURL,
                ActivityFeedVariant::Bursts => SPR_BURSTS_UNFURL,
            };
            st.anim_height(
                el,
                HeightSpec {
                    from: Some(start),
                    to: None,
                    k,
                    kick: 0.0,
                    on_frame: None,
                    done: None,
                },
            );
            return;
        }
        if layout == ActivityFeedVariant::Bursts {
            let el_f = el.clone();
            st.anim_height(
                el,
                HeightSpec {
                    from: Some(start),
                    to: None,
                    k: SPR_BURSTS_UNFURL,
                    kick: 0.0,
                    on_frame: Some(Rc::new(RefCell::new(move |p| {
                        if p > 0.3 {
                            let _ = el_f.remove_attribute("data-slide");
                        }
                    }))),
                    done: None,
                },
            );
            return;
        }
        let mut shown = false;
        let mut threaded = false;
        let el_f = el.clone();
        let inner_w = Rc::downgrade(inner);
        st.anim_height(
            el,
            HeightSpec {
                from: Some(start),
                to: None,
                k: SPR_UNFURL,
                kick: 0.0,
                on_frame: Some(Rc::new(RefCell::new(move |p| {
                    if !shown && p > 0.5 {
                        shown = true;
                        let _ = el_f.remove_attribute("data-arriving");
                    }
                    if threaded || p <= 0.6 {
                        return;
                    }
                    threaded = true;
                    let Some(rc) = inner_w.upgrade() else { return };
                    thread_in(&rc, el_f.clone());
                }))),
                done: None,
            },
        );
    }

    fn thread_in(inner: &Rc<RefCell<Inner>>, row: HtmlElement) {
        let (gr, key, upper) = {
            let st = inner.borrow();
            let id = row.get_attribute("data-activity-entry").unwrap_or_default();
            let prev = st
                .ids
                .iter()
                .position(|x| x == &id)
                .and_then(|i| i.checked_sub(1))
                .and_then(|i| st.ids.get(i).cloned());
            match prev {
                Some(p) => {
                    let k = format!("{p}>{id}");
                    let g = st.grow.get(&k).cloned();
                    let u = st.row_of(&p);
                    (g, k, u)
                }
                None => (None, String::new(), None),
            }
        };
        let Some(gr) = gr else {
            inner.borrow_mut().start_mark_in(&row);
            return;
        };
        let owner: Element = row.clone().into();
        let inner_w = Rc::downgrade(inner);
        inner.borrow_mut().waits.push(WaitCond {
            owner: Some(owner.clone()),
            left: WAIT_MAX_S,
            when: Box::new(move || upper.as_ref().is_none_or(|u| !u.has_attribute("data-mark"))),
            run: Box::new(move || {
                let Some(rc) = inner_w.upgrade() else { return };
                let mut st = rc.borrow_mut();
                st.release_thread(key, Rc::clone(&gr), SPR_THREAD_DOWN);
                let inner_m = Rc::downgrade(&rc);
                st.waits.push(WaitCond {
                    owner: Some(owner),
                    left: WAIT_MAX_S,
                    when: Box::new(move || gr.get() > 0.85),
                    run: Box::new(move || {
                        if let Some(rc2) = inner_m.upgrade() {
                            rc2.borrow_mut().start_mark_in(&row);
                        }
                    }),
                });
            }),
        });
    }

    fn start_bloom(inner: &Rc<RefCell<Inner>>, row: HtmlElement, is_brand: bool) {
        let seed_el = {
            let mut st = inner.borrow_mut();
            let Some(ref seeds) = st.seeds else {
                st.show_mark(&row);
                return;
            };
            let Some(path_el) = dom::svg("path", &[("class", "v-activity-feed__seed")]) else {
                st.show_mark(&row);
                return;
            };
            let _ = seeds.append_child(&path_el);
            let mut s = make_spring(SPR_SEED, 0.0);
            s.to = 0.62;
            st.blobs.push(Blob {
                row: row.clone(),
                s,
                m: make_spring(SPR_MORPH, 0.0),
                rot: make_spring(SPR_SPIN, 0.0),
                av: make_spring(SPR_AVATAR_IN, 0.0),
                morphing: false,
                handoff_done: false,
                is_brand,
                fill_olive: false,
                el: path_el.clone(),
            });
            path_el
        };
        let row_owner: Element = row.clone().into();
        schedule_after(inner, BLOOM_MORPH_AT_MS, Some(row_owner), move |rc| {
            let mut st = rc.borrow_mut();
            if let Some(b) = st.blobs.iter_mut().find(|b| b.el == seed_el) {
                b.morphing = true;
                b.fill_olive = true;
                b.m.to = 1.0;
                tune(&mut b.s, SPR_STAR_GROW).to = 1.0;
                b.rot.to = 90.0;
            }
        });
    }

    fn toggle_details(inner: &Rc<RefCell<Inner>>, details: &Element) -> bool {
        let Some(row) = details.within(ROW_SEL) else {
            return false;
        };
        let rows = group_of(&row);
        let folds: Vec<Option<Element>> = rows.iter().map(|r| fold_of(r.as_ref())).collect();
        let closing = details_is_open(details) && !details.has_attribute("data-closing");
        let (allowed, hidden) = {
            let st = inner.borrow();
            (st.allowed, dom::hidden())
        };
        if !allowed || hidden {
            let mut st = inner.borrow_mut();
            for r in &rows {
                st.release_el(r);
            }
            for d in folds.into_iter().flatten() {
                let _ = d.remove_attribute("data-closing");
                details_set_open(&d, !closing);
            }
            return true;
        }
        let from: Vec<f64> = rows
            .iter()
            .map(|r| r.get_bounding_client_rect().height())
            .collect();
        let mut st = inner.borrow_mut();
        if closing {
            for d in folds.iter().flatten() {
                details_set_open(d, false);
            }
            let to: Vec<f64> = rows.iter().map(natural_height).collect();
            for d in folds.iter().flatten() {
                details_set_open(d, true);
                d.attr("data-closing", "");
            }
            let left = Rc::new(Cell::new(rows.len()));
            for (i, r) in rows.iter().enumerate() {
                let left_c = Rc::clone(&left);
                let folds_c = folds.clone();
                let rows_c = rows.clone();
                let inner_w = Rc::downgrade(inner);
                st.anim_height(
                    r.clone(),
                    HeightSpec {
                        from: Some(from[i]),
                        to: Some(to[i]),
                        k: SPR_BURSTS_CLOSE,
                        kick: 0.0,
                        on_frame: None,
                        done: Some(Box::new(move || {
                            let rem = left_c.get().saturating_sub(1);
                            left_c.set(rem);
                            if rem > 0 {
                                return;
                            }
                            for d in folds_c.into_iter().flatten() {
                                let _ = d.remove_attribute("data-closing");
                                details_set_open(&d, false);
                            }
                            if let Some(rc) = inner_w.upgrade()
                                && let Ok(mut inner_st) = rc.try_borrow_mut()
                            {
                                for r in &rows_c {
                                    inner_st.release_el(r);
                                }
                            }
                        })),
                    },
                );
            }
        } else {
            for d in folds.iter().flatten() {
                let _ = d.remove_attribute("data-closing");
                details_set_open(d, true);
            }
            for (i, r) in rows.iter().enumerate() {
                st.anim_height(
                    r.clone(),
                    HeightSpec {
                        from: Some(from[i]),
                        to: None,
                        k: SPR_BURSTS_OPEN,
                        kick: 0.0,
                        on_frame: None,
                        done: None,
                    },
                );
            }
        }
        drop(st);
        wake(inner);
        true
    }

    fn wake(inner: &Rc<RefCell<Inner>>) {
        let needs_ticker = {
            let mut st = inner.borrow_mut();
            if st.ticker.is_some() || !st.has_active_work() || dom::hidden() {
                return;
            }
            st.last_time = None;
            true
        };
        if !needs_ticker {
            return;
        }
        let inner_w = Rc::downgrade(inner);
        let ticker = frame::repeat(move |elapsed_ms| {
            let Some(rc) = inner_w.upgrade() else { return };
            let still_active = tick(&rc, elapsed_ms);
            if !still_active && let Ok(mut st) = rc.try_borrow_mut() {
                st.ticker = None;
                st.last_time = None;
            }
        });
        inner.borrow_mut().ticker = Some(ticker);
    }

    fn tick(inner: &Rc<RefCell<Inner>>, elapsed_ms: f64) -> bool {
        let (frame_callbacks, done_callbacks, wait_callbacks, active) = {
            let Ok(mut st) = inner.try_borrow_mut() else {
                return false;
            };
            let dt = match st.last_time {
                Some(prev) => ((elapsed_ms - prev) / 1000.0).max(0.0),
                None => 0.0,
            };
            st.last_time = Some(elapsed_ms);

            // Step height animations: batch auto-height measurements across all rows in three
            // passes (clear -> read -> write) so N rows trigger 1 layout instead of N reflows.
            let mut done_cbs: Vec<DoneCb> = Vec::new();
            let mut finished_heights = Vec::new();
            let mut frame_calls: Vec<(FrameCb, f64)> = Vec::new();
            let mut auto_indices: Vec<usize> = Vec::new();
            for (idx, a) in st.heights.iter().enumerate() {
                if a.to.is_none() {
                    a.el.style_to("height", "");
                    auto_indices.push(idx);
                }
            }
            let mut measured_targets: Vec<(usize, f64)> = Vec::with_capacity(auto_indices.len());
            for idx in auto_indices {
                measured_targets
                    .push((idx, st.heights[idx].el.get_bounding_client_rect().height()));
            }
            let mut next_measured = 0;
            for (idx, a) in st.heights.iter_mut().enumerate() {
                let target = match a.to {
                    Some(t) => t,
                    None => {
                        let (_, h) = measured_targets[next_measured];
                        next_measured += 1;
                        h
                    }
                };
                a.s.to = target;
                a.s.step(dt);
                if (a.s.to - a.s.x).abs() < 0.1 && a.s.v.abs() < 1.0 {
                    a.s.x = a.s.to;
                    a.s.v = 0.0;
                }
                set_height(&a.el, a.s.x);
                let span = target - a.start;
                let progress = if span.abs() > 0.5 {
                    ((a.s.x - a.start) / span).clamp(0.0, 1.0)
                } else {
                    1.0
                };
                if let Some(ref cb) = a.on_frame {
                    frame_calls.push((Rc::clone(cb), progress));
                }
                if at_rest(&a.s) {
                    finished_heights.push(idx);
                }
            }
            for idx in finished_heights.into_iter().rev() {
                let mut a = st.heights.remove(idx);
                if let Some(cb) = a.on_frame.take() {
                    frame_calls.push((cb, 1.0));
                }
                if a.to.is_none() {
                    a.el.style_to("height", "");
                    let _ = a.el.remove_attribute("data-moving");
                }
                if let Some(cb) = a.done.take() {
                    done_cbs.push(cb);
                }
            }

            // Step glides
            let mut finished_glides = Vec::new();
            for (idx, g) in st.glides.iter_mut().enumerate() {
                g.s.step(dt);
                (g.paint)(g.s.x);
                if at_rest(&g.s) {
                    finished_glides.push(idx);
                }
            }
            for idx in finished_glides.into_iter().rev() {
                let mut g = st.glides.remove(idx);
                (g.paint)(g.s.to);
                if let Some(cb) = g.done.take() {
                    done_cbs.push(cb);
                }
            }

            // Step blooming seed blobs
            let mut finished_blobs = Vec::new();
            let mut mark_updates: Vec<(HtmlElement, f64)> = Vec::new();
            for (idx, b) in st.blobs.iter_mut().enumerate() {
                b.s.step(dt);
                b.m.step(dt);
                b.rot.step(dt);
                b.av.step(dt);
                if b.av.x != 0.0 || b.av.v != 0.0 {
                    Inner::scale_mark_dom(&b.row, b.av.x);
                }
                mark_updates.push((b.row.clone(), b.av.x.max(b.s.x * 0.9)));
                if b.morphing && !b.handoff_done && b.m.x > 0.97 && (b.s.x - 1.0).abs() < 0.05 {
                    if b.is_brand {
                        if at_rest(&b.s) && at_rest(&b.rot) && at_rest(&b.m) {
                            let _ = b.row.remove_attribute("data-mark");
                            b.av.x = 1.0;
                            b.av.to = 1.0;
                            b.av.v = 0.0;
                            b.handoff_done = true;
                            finished_blobs.push(idx);
                        }
                    } else {
                        let _ = b.row.remove_attribute("data-mark");
                        b.av.x = 0.35;
                        b.av.to = 1.0;
                        tune(&mut b.s, SPR_HANDOFF).to = 0.0;
                        b.handoff_done = true;
                    }
                } else if b.handoff_done && !b.is_brand && b.s.x < 0.02 {
                    finished_blobs.push(idx);
                }
            }
            for (row, sc) in mark_updates {
                st.set_mark(&row, sc);
            }
            for idx in finished_blobs.into_iter().rev() {
                let b = st.blobs.remove(idx);
                b.el.remove();
                st.show_mark(&b.row);
            }

            st.draw();

            // Clean finished grow entries
            let has_waits = st.waits.iter().any(|w| w.left > 0.0);
            if !has_waits {
                let done_keys: Vec<String> = st
                    .grow
                    .iter()
                    .filter(|(_, cell)| cell.get() >= 0.999)
                    .map(|(k, _)| k.clone())
                    .collect();
                for k in done_keys {
                    st.grow.remove(&k);
                    st.grow_dir.remove(&k);
                }
            }

            // Evaluate waits
            let mut wait_cbs: Vec<Box<dyn FnOnce()>> = Vec::new();
            let mut ready_waits = Vec::new();
            for (idx, w) in st.waits.iter_mut().enumerate() {
                w.left -= dt;
                if (w.when)() || w.left <= 0.0 {
                    ready_waits.push(idx);
                }
            }
            for idx in ready_waits.into_iter().rev() {
                wait_cbs.push(st.waits.remove(idx).run);
            }

            let active = st.has_active_work();
            (frame_calls, done_cbs, wait_cbs, active)
        };

        for (cb, p) in frame_callbacks {
            if let Ok(mut f) = cb.try_borrow_mut() {
                f(p);
            }
        }
        for cb in done_callbacks {
            cb();
        }
        for cb in wait_callbacks {
            cb();
        }
        active || inner.try_borrow().is_ok_and(|st| st.has_active_work())
    }
}

/* ---------- rendering helpers ---------- */

#[component]
fn Mark(actor: Option<ActivityActor>) -> Element {
    let Some(actor) = actor else {
        return rsx! {
            span {
                class: "v-activity-feed__mark v-activity-feed__marker",
                "data-brand": "",
                svg {
                    view_box: "-18 -18 36 36",
                    "focusable": "false",
                    "aria-hidden": "true",
                    path { d: mark_path(MarkShape::Star) }
                }
            }
        };
    };
    let initials = actor.initials.unwrap_or_else(|| initials_of(&actor.name));
    rsx! {
        span { class: "v-activity-feed__mark",
            Avatar { size: AvatarSize::Sm,
                if let Some(src) = actor.avatar_src {
                    AvatarImage { src: Some(src), alt: Some(String::new()) }
                }
                AvatarFallback { "{initials}" }
            }
        }
    }
}

#[component]
fn EntryContent(entry: ActivityEntry) -> Element {
    let has_actor = entry.actor.is_some();
    let has_timestamp = entry.timestamp.is_some();
    rsx! {
        ItemContent { class: "v-activity-feed__content",
            div { class: "v-activity-feed__entry-heading",
                ItemTitle { class: "v-activity-feed__title", "{entry.title}" }
                if let Some(badge) = entry.badge {
                    Badge {
                        size: BadgeSize::Sm,
                        variant: badge.variant,
                        class: "v-activity-feed__badge",
                        "{badge.label}"
                    }
                }
            }
            if let Some(description) = entry.description {
                ItemDescription { class: "v-activity-feed__description", "{description}" }
            }
            if has_actor || has_timestamp {
                div { class: "v-activity-feed__meta",
                    if let Some(actor) = entry.actor {
                        Meta { class: "v-activity-feed__who", "{actor.name}" }
                    }
                    if has_actor && has_timestamp {
                        span { "aria-hidden": "true", class: "v-activity-feed__sep", "·" }
                    }
                    span { "aria-hidden": "true", class: "v-activity-feed__live" }
                    if let Some(timestamp) = entry.timestamp {
                        time { datetime: entry.date_time,
                            Meta { "{timestamp}" }
                        }
                    }
                }
            }
            if let Some(content) = entry.content {
                div { class: "v-activity-feed__details", {content} }
            }
        }
    }
}

/// Ordered, date-grouped activity history in `thread`, `ledger`, or `bursts` presentation.
#[component]
pub fn ActivityFeed(
    /// Caller-supplied chronological entries; the feed never reorders them.
    entries: ReadSignal<Vec<ActivityEntry>>,
    /// Visual presentation of the history.
    #[props(default)]
    variant: ActivityFeedVariant,
    /// Optional heading rendered above the list alongside a live count badge.
    #[props(default)]
    title: Option<String>,
    /// Optional supporting description rendered below the heading.
    #[props(default)]
    description: Option<String>,
    /// Replaces the default empty state when `entries` is empty.
    #[props(default)]
    empty: Option<Element>,
    /// Number of entries shown initially. Omit to show all supplied entries, including later appends.
    #[props(default)]
    initial_visible: Option<usize>,
    /// Number of entries revealed per `Show more` activation.
    #[props(default = 3)]
    page_size: usize,
    /// Custom label replacing `Show N more` on the pagination button.
    #[props(default)]
    show_more_label: Option<String>,
    /// Additional attributes forwarded to the `<section>` root.
    #[props(extends = GlobalAttributes, extends = section)]
    attributes: Vec<Attribute>,
) -> Element {
    let feed_id = crate::id::use_instance_uid();
    let title_id = format!("activity-feed-title-{feed_id}");
    let list_id = format!("activity-feed-list-{feed_id}");

    let current_entries = entries();
    let total = current_entries.len();
    let ids: Vec<String> = current_entries.iter().map(|e| e.id.clone()).collect();

    // Reconcile the visible window synchronously so prepends never unmount existing rows.
    let mut window = use_hook(|| {
        CopyValue::new(WindowState {
            ids: ids.clone(),
            limit: count_param(initial_visible, usize::MAX),
        })
    });
    let mut window_limit = use_signal(|| count_param(initial_visible, usize::MAX));
    let limit = {
        let mut st = window.write();
        if ids != st.ids {
            let prepended = count_prepended(&st.ids, &ids);
            st.limit = st.limit.saturating_add(prepended);
            st.ids = ids;
        }
        st.limit
    };
    let effective_limit = limit.max(*window_limit.peek());
    let visible_len = effective_limit.min(total);
    let visible = &current_entries[..visible_len];
    let remaining = total.saturating_sub(visible_len);
    let next_page = remaining.min(count_param(Some(page_size), 3));

    // Keep day group keys stable across prepends and reveals.
    let mut day_keys = use_hook(|| CopyValue::new(HashMap::<String, String>::new()));
    let day_ranges = runs_ranges(visible, |a, b| a.group == b.group);
    let day_slices: Vec<&[ActivityEntry]> =
        day_ranges.iter().map(|r| &visible[r.clone()]).collect();
    let day_key_list = {
        let prev = day_keys.read();
        key_groups(&day_slices, &prev, "d:")
    };
    {
        let mut next_keys = HashMap::with_capacity(visible.len());
        for (i, day) in day_slices.iter().enumerate() {
            for e in *day {
                next_keys.insert(e.id.clone(), day_key_list[i].clone());
            }
        }
        day_keys.set(next_keys);
    }

    let mut active_items: Vec<RenderItem> = Vec::new();
    for (i, day) in day_slices.iter().enumerate() {
        if let Some(label) = &day[0].group {
            active_items.push(RenderItem::GroupLabel {
                key: format!("\u{0001}label:{}", day_key_list[i]),
                label: label.clone(),
                leaving: false,
            });
        }
        for group_range in runs_ranges(day, |a, b| joins(variant, a, b)) {
            let group_size = group_range.len();
            for j in 0..group_size {
                let entry = &day[group_range.start + j];
                active_items.push(RenderItem::Row {
                    key: entry.id.clone(),
                    entry: Box::new(entry.clone()),
                    place: Place {
                        first: j == 0,
                        last: j == group_size - 1,
                        day_end: group_range.start + j == day.len() - 1,
                        size: group_size,
                    },
                    leaving: false,
                });
            }
        }
    }

    let timing = use_choreography();
    let (watch_vis, stage) = use_motion_visibility();
    let global_quiet = timing().quiet;
    let live = !global_quiet && stage().enabled && stage().in_view;

    let mut leaving_entries = use_signal(HashMap::<String, (ActivityEntry, Place)>::new);
    let mut leaving_labels = use_signal(HashMap::<String, String>::new);
    let mut prev_entries =
        use_hook(|| CopyValue::new(HashMap::<String, (ActivityEntry, Place)>::new()));
    let mut prev_labels = use_hook(|| CopyValue::new(HashMap::<String, String>::new()));
    let mut prev_snapshot = use_hook(|| CopyValue::new(Vec::<SnapshotItem>::new()));
    let mut announcement = use_signal(String::new);
    let mut focus_index = use_hook(|| CopyValue::new(None::<usize>));
    let mut revealed_ids = use_hook(|| CopyValue::new(Vec::<String>::new()));

    #[cfg(target_arch = "wasm32")]
    let mut host_el = use_signal(|| None::<web_sys::HtmlElement>);
    #[cfg(target_arch = "wasm32")]
    let mut list_el = use_signal(|| None::<web_sys::HtmlElement>);
    #[cfg(target_arch = "wasm32")]
    let mut layer_el = use_signal(|| None::<web_sys::SvgElement>);
    #[cfg(target_arch = "wasm32")]
    let scene_ref = use_hook(|| std::rc::Rc::new(std::cell::RefCell::new(None::<scene::Scene>)));

    let mut cur_entry_map = HashMap::new();
    let mut cur_label_map = HashMap::new();
    for item in &active_items {
        match item {
            RenderItem::GroupLabel { key, label, .. } => {
                cur_label_map.insert(key.clone(), label.clone());
            }
            RenderItem::Row {
                key, entry, place, ..
            } => {
                cur_entry_map.insert(key.clone(), ((**entry).clone(), *place));
            }
        }
    }

    // Track leaving entries & labels across renders when motion is active.
    let render_items = merge_leaving_items(
        active_items,
        &prev_snapshot.peek(),
        &leaving_entries.read(),
        &leaving_labels.read(),
        |prev| match prev {
            SnapshotItem::Row(id) => cur_entry_map.contains_key(id),
            SnapshotItem::GroupLabel(key) => cur_label_map.contains_key(key),
        },
    );

    let visible_ids: Vec<String> = visible.iter().map(|e| e.id.clone()).collect();
    let brand_ids: HashSet<String> = visible
        .iter()
        .filter(|e| e.actor.is_none())
        .map(|e| e.id.clone())
        .collect();

    let next_snapshot: Vec<SnapshotItem> = render_items
        .iter()
        .map(|it| match it {
            RenderItem::GroupLabel { key, .. } => SnapshotItem::GroupLabel(key.clone()),
            RenderItem::Row { key, .. } => SnapshotItem::Row(key.clone()),
        })
        .collect();

    let finish_leave_entry = use_callback(move |id: String| {
        let _ = leaving_entries.try_write().map(|mut m| {
            m.remove(&id);
        });
    });
    let finish_leave_label = use_callback(move |key: String| {
        let _ = leaving_labels.try_write().map(|mut m| {
            m.remove(&key);
        });
    });

    // Latest render snapshots stored without triggering extra reactive clones.
    let mut latest_e = use_hook(|| CopyValue::new(HashMap::new()));
    let mut latest_l = use_hook(|| CopyValue::new(HashMap::new()));
    let mut latest_brand = use_hook(|| CopyValue::new(HashSet::new()));
    let mut latest_snap = use_hook(|| CopyValue::new(Vec::new()));
    latest_e.set(cur_entry_map);
    latest_l.set(cur_label_map);
    latest_brand.set(brand_ids);
    latest_snap.set(next_snapshot);

    // A leaving node can be ready at scene sync or mount on the following render.
    #[cfg(target_arch = "wasm32")]
    let start_leaves = move |sc: &scene::Scene| {
        let Some(list) = list_el.peek().clone() else {
            return;
        };
        let children = list.children();
        let snap_ref = latest_snap.peek();
        for (i, item) in snap_ref.iter().enumerate() {
            let Some(el) = children.item(i as u32) else {
                continue;
            };
            if !el.has_attribute("data-leaving") || el.has_attribute("data-moving") {
                continue;
            }
            let Ok(html) = wasm_bindgen::JsCast::dyn_into::<web_sys::HtmlElement>(el) else {
                continue;
            };
            if let Some(id) = html.get_attribute("data-activity-entry")
                && leaving_entries.peek().contains_key(&id)
            {
                sc.leave(html, move || finish_leave_entry.call(id));
            } else if let SnapshotItem::GroupLabel(key) = item
                && leaving_labels.peek().contains_key(key)
            {
                let key = key.clone();
                sc.leave(html, move || finish_leave_label.call(key));
            }
        }
    };

    // Reconcile leaving items & sync scene inside an effect after DOM commit.
    {
        #[cfg(target_arch = "wasm32")]
        let scene_ref = std::rc::Rc::clone(&scene_ref);
        use_effect(use_reactive!(|(visible_ids, variant, live)| {
            #[cfg(target_arch = "wasm32")]
            let cur_host = host_el();
            #[cfg(target_arch = "wasm32")]
            let cur_layer = layer_el();

            let cur_e = latest_e.peek().clone();
            let cur_l = latest_l.peek().clone();
            let snap = latest_snap.peek().clone();
            let brand_set = latest_brand.peek().clone();

            let prev_e = prev_entries.replace(cur_e.clone());
            let prev_l = prev_labels.replace(cur_l.clone());

            // Handle reversals (an item that was leaving came back).
            let revived_entries: Vec<String> = leaving_entries
                .peek()
                .keys()
                .filter(|id| cur_e.contains_key(*id))
                .cloned()
                .collect();
            if !revived_entries.is_empty() {
                let _ = leaving_entries.try_write().map(|mut m| {
                    for id in &revived_entries {
                        m.remove(id);
                    }
                });
                #[cfg(target_arch = "wasm32")]
                if let (Some(list), Some(sc)) =
                    (list_el.peek().clone(), scene_ref.borrow().as_ref())
                {
                    let children = list.children();
                    for i in 0..children.length() {
                        if let Some(el) = children.item(i)
                            && let Some(id) = el.get_attribute("data-activity-entry")
                            && revived_entries.contains(&id)
                            && let Ok(html) =
                                wasm_bindgen::JsCast::dyn_into::<web_sys::HtmlElement>(el)
                        {
                            sc.stay(&html);
                        }
                    }
                }
            }
            let revived_labels: Vec<String> = leaving_labels
                .peek()
                .keys()
                .filter(|k| cur_l.contains_key(*k))
                .cloned()
                .collect();
            if !revived_labels.is_empty() {
                let _ = leaving_labels.try_write().map(|mut m| {
                    for k in &revived_labels {
                        m.remove(k);
                    }
                });
                #[cfg(target_arch = "wasm32")]
                if let (Some(list), Some(sc)) =
                    (list_el.peek().clone(), scene_ref.borrow().as_ref())
                {
                    let children = list.children();
                    let snap_ref = latest_snap.peek();
                    for (i, item) in snap_ref.iter().enumerate() {
                        if let SnapshotItem::GroupLabel(key) = item
                            && revived_labels.contains(key)
                            && let Some(el) = children.item(i as u32)
                            && let Ok(html) =
                                wasm_bindgen::JsCast::dyn_into::<web_sys::HtmlElement>(el)
                        {
                            sc.stay(&html);
                        }
                    }
                }
            }

            // Detect newly removed items.
            let removed_e: Vec<(String, ActivityEntry, Place)> = prev_e
                .into_iter()
                .filter(|(id, _)| {
                    !cur_e.contains_key(id) && !leaving_entries.peek().contains_key(id)
                })
                .map(|(id, (e, p))| (id, e, p))
                .collect();
            let removed_l: Vec<(String, String)> = prev_l
                .into_iter()
                .filter(|(k, _)| !cur_l.contains_key(k) && !leaving_labels.peek().contains_key(k))
                .collect();

            if live && BROWSER {
                if !removed_e.is_empty() {
                    let _ = leaving_entries.try_write().map(|mut m| {
                        for (id, e, p) in &removed_e {
                            m.insert(id.clone(), (e.clone(), *p));
                        }
                    });
                }
                if !removed_l.is_empty() {
                    let _ = leaving_labels.try_write().map(|mut m| {
                        for (k, l) in &removed_l {
                            m.insert(k.clone(), l.clone());
                        }
                    });
                }
                // Preserve prev_snapshot while items are leaving so merge_leaving_items
                // places them back in their exact previous slot.
                if removed_e.is_empty() && removed_l.is_empty() {
                    prev_snapshot.set(snap);
                }
            } else {
                if !leaving_entries.peek().is_empty() {
                    let _ = leaving_entries.try_write().map(|mut m| m.clear());
                }
                if !leaving_labels.peek().is_empty() {
                    let _ = leaving_labels.try_write().map(|mut m| m.clear());
                }
                prev_snapshot.set(snap);
            }

            #[cfg(target_arch = "wasm32")]
            {
                if let Some(host) = cur_host
                    && scene_ref.borrow().is_none()
                {
                    *scene_ref.borrow_mut() = Some(scene::Scene::new(host));
                }
                if let Some(sc) = scene_ref.borrow().as_ref() {
                    let taken = std::mem::take(&mut *revealed_ids.write());
                    let resolved_layer = cur_layer.or_else(|| {
                        if variant == ActivityFeedVariant::Thread {
                            let el = host_el
                                .peek()
                                .as_ref()?
                                .query_selector(".v-activity-feed__thread")
                                .ok()??;
                            wasm_bindgen::JsCast::dyn_into::<web_sys::SvgElement>(el).ok()
                        } else {
                            None
                        }
                    });
                    sc.sync(scene::SyncInput {
                        layout: variant,
                        ids: visible_ids.clone(),
                        revealed: taken,
                        brand: brand_set,
                        allowed: live,
                        breathe: live,
                        layer: resolved_layer,
                    });

                    if live
                        && (!leaving_entries.peek().is_empty() || !leaving_labels.peek().is_empty())
                    {
                        start_leaves(sc);
                    }

                    // Move focus to the first newly revealed entry after Show more.
                    if let Some(target_idx) = focus_index.replace(None)
                        && let Some(list) = list_el.peek().clone()
                        && let Ok(nodes) =
                            list.query_selector_all("[data-activity-entry]:not([data-leaving])")
                        && let Some(target) = nodes.item(target_idx as u32)
                        && let Ok(html) =
                            wasm_bindgen::JsCast::dyn_into::<web_sys::HtmlElement>(target)
                    {
                        if variant == ActivityFeedVariant::Bursts {
                            sc.open_card(html.as_ref());
                        }
                        let _ = html.focus();
                    }
                }
            }
            #[cfg(not(target_arch = "wasm32"))]
            {
                let _ = (
                    visible_ids,
                    variant,
                    brand_set,
                    &removed_e,
                    &removed_l,
                    &revealed_ids,
                    &focus_index,
                    &finish_leave_entry,
                    &finish_leave_label,
                );
            }
        }));
    }

    // Subscribe to both maps, releasing the reads before leave can complete synchronously.
    #[cfg(target_arch = "wasm32")]
    {
        let scene_ref = std::rc::Rc::clone(&scene_ref);
        use_effect(move || {
            let has_entries = !leaving_entries.read().is_empty();
            let has_labels = !leaving_labels.read().is_empty();
            if (has_entries || has_labels)
                && let Some(sc) = scene_ref.borrow().as_ref()
            {
                start_leaves(sc);
            }
        });
    }

    // Also clean up the scene on unmount.
    #[cfg(target_arch = "wasm32")]
    use_drop({
        let scene_ref = std::rc::Rc::clone(&scene_ref);
        move || {
            if let Some(sc) = scene_ref.borrow_mut().take() {
                sc.destroy();
            }
        }
    });

    let on_reveal = use_callback(move |_: MouseEvent| {
        let cur_entries = entries.peek();
        let cur_total = cur_entries.len();
        let cur_limit = {
            let st = window.peek();
            st.limit.max(*window_limit.peek())
        };
        let cur_visible = cur_limit.min(cur_total);
        let cur_remaining = cur_total.saturating_sub(cur_visible);
        let step = cur_remaining.min(count_param(Some(page_size), 3));
        let next_count = cur_visible + step;
        focus_index.set(Some(cur_visible));
        revealed_ids.set(
            cur_entries[cur_visible..next_count]
                .iter()
                .map(|e| e.id.clone())
                .collect(),
        );
        window.write().limit = next_count;
        window_limit.set(next_count);
        announcement.set(format!("{next_count} of {cur_total} activities shown."));
    });

    let has_aria_label = has_attr(&attributes, "aria-label");
    let has_aria_labelledby = has_attr(&attributes, "aria-labelledby");
    let default_aria_label =
        (!has_aria_label && !has_aria_labelledby && title.is_none()).then_some("Activity");
    let default_aria_labelledby =
        (!has_aria_labelledby && title.is_some()).then_some(title_id.as_str());

    let mut base = attributes!(section {
        class: "v-activity-feed",
        "data-slot": "activity-feed",
        "data-variant": variant.as_str(),
        "data-motion-quiet": global_quiet.then_some("true"),
        "aria-label": default_aria_label,
        "aria-labelledby": default_aria_labelledby,
        onmounted: move |event: MountedEvent| {
            watch_vis.call(event.clone());
            #[cfg(target_arch = "wasm32")]
            if let Some(el) = event
                .downcast::<web_sys::Element>()
                .and_then(|e| wasm_bindgen::JsCast::dyn_into::<web_sys::HtmlElement>(e.clone()).ok())
            {
                host_el.set(Some(el));
            }
            #[cfg(not(target_arch = "wasm32"))]
            let _ = event;
        },
    });
    let _ = &mut base;
    let merged = merge(vec![base, attributes]);

    let show_more_text = show_more_label.unwrap_or_else(|| format!("Show {next_page} more"));
    let count_label = format!("{total} activities");

    rsx! {
        section { ..merged,
            if title.is_some() || description.is_some() {
                header { class: "v-activity-feed__header",
                    if let Some(ref title_text) = title {
                        div { class: "v-activity-feed__heading",
                            Title { id: title_id.clone(), "{title_text}" }
                            Badge {
                                variant: BadgeVariant::Count,
                                "aria-label": count_label,
                                "{total}"
                            }
                        }
                    }
                    if let Some(ref desc_text) = description {
                        BodySecondary {
                            r#as: move |slot: Slot| rsx! {
                                div { ..slot.attributes, {slot.children} }
                            },
                            "{desc_text}"
                        }
                    }
                }
            }
            if total == 0 {
                if let Some(empty_node) = empty {
                    {empty_node}
                } else {
                    Empty {
                        EmptyTitle { "No activity yet" }
                        EmptyDescription { "Updates appear here as they are added." }
                    }
                }
            } else {
                div { class: "v-activity-feed__body",
                    ol {
                        id: list_id.clone(),
                        class: "v-activity-feed__list",
                        role: "list",
                        onmounted: move |event: MountedEvent| {
                            #[cfg(target_arch = "wasm32")]
                            if let Some(el) = event
                                .downcast::<web_sys::Element>()
                                .and_then(|e| wasm_bindgen::JsCast::dyn_into::<web_sys::HtmlElement>(e.clone()).ok())
                            {
                                list_el.set(Some(el));
                            }
                            #[cfg(not(target_arch = "wasm32"))]
                            let _ = event;
                        },
                        for item in render_items {
                            match item {
                                RenderItem::GroupLabel { key, label, leaving } => rsx! {
                                    li {
                                        key: "{key}",
                                        class: "v-activity-feed__group",
                                        "data-leaving": leaving.then_some("true"),
                                        inert: leaving.then_some(""),
                                        "aria-hidden": leaving.then_some("true"),
                                        div { class: "v-activity-feed__group-text", "{label}" }
                                    }
                                },
                                RenderItem::Row { key, entry, place, leaving } => {
                                    let entry = *entry;
                                    let entry_id = entry.id.clone();
                                    let is_burst = variant == ActivityFeedVariant::Bursts && place.size > 1;
                                    let actor_name = entry.actor.as_ref().map(|a| a.name.trim().to_string()).filter(|n| !n.is_empty());
                                    rsx! {
                                        li {
                                            key: "{key}",
                                            tabindex: "-1",
                                            "data-activity-entry": "{entry_id}",
                                            "data-leaving": leaving.then_some("true"),
                                            inert: leaving.then_some(""),
                                            "aria-hidden": leaving.then_some("true"),
                                            "data-first": (variant != ActivityFeedVariant::Thread && place.first).then_some("true"),
                                            "data-last": (variant != ActivityFeedVariant::Thread && place.last).then_some("true"),
                                            "data-burst": is_burst.then_some("true"),
                                            "data-day-end": place.day_end.then_some("true"),
                                            class: "v-activity-feed__entry",
                                            match variant {
                                                ActivityFeedVariant::Thread => rsx! {
                                                    div { class: "v-activity-feed__inner",
                                                        div { class: "v-activity-feed__portrait", "aria-hidden": "true",
                                                            Mark { actor: entry.actor.clone() }
                                                        }
                                                        EntryContent { entry }
                                                    }
                                                },
                                                ActivityFeedVariant::Ledger => rsx! {
                                                    div { class: "v-activity-feed__inner",
                                                        div { class: "v-activity-feed__portrait", "aria-hidden": "true",
                                                            if place.first {
                                                                Mark { actor: entry.actor.clone() }
                                                            }
                                                        }
                                                        div { class: "v-activity-feed__body-cell",
                                                            if place.first && let Some(ref name) = actor_name {
                                                                p { class: "v-activity-feed__run-name", "aria-hidden": "true", "{name}" }
                                                            }
                                                            div { class: "v-activity-feed__line",
                                                                span { class: "v-activity-feed__wash", "aria-hidden": "true" }
                                                                EntryContent { entry }
                                                            }
                                                        }
                                                    }
                                                },
                                                ActivityFeedVariant::Bursts => rsx! {
                                                    div { class: "v-activity-feed__card",
                                                        if place.first && !is_burst {
                                                            div { class: "v-activity-feed__card-head", "aria-hidden": "true",
                                                                Mark { actor: entry.actor.clone() }
                                                                if let Some(ref name) = actor_name {
                                                                    span { class: "v-activity-feed__card-who",
                                                                        span { class: "v-activity-feed__card-name", "{name}" }
                                                                    }
                                                                }
                                                            }
                                                        }
                                                        details {
                                                            open: true,
                                                            class: "v-activity-feed__fold",
                                                            if place.first && is_burst {
                                                                summary { class: "v-activity-feed__card-head",
                                                                    span { "aria-hidden": "true",
                                                                        Mark { actor: entry.actor.clone() }
                                                                    }
                                                                    span { class: "v-activity-feed__card-who",
                                                                        if let Some(ref name) = actor_name {
                                                                            span { class: "v-activity-feed__card-name", "{name}" }
                                                                        }
                                                                        span { class: "v-activity-feed__card-count",
                                                                            "{place.size}"
                                                                            " updates"
                                                                        }
                                                                    }
                                                                    svg {
                                                                        class: "v-activity-feed__chevron",
                                                                        view_box: "0 0 16 16",
                                                                        "aria-hidden": "true",
                                                                        "focusable": "false",
                                                                        path { d: "M4 6l4 4 4-4" }
                                                                    }
                                                                }
                                                            } else {
                                                                summary { hidden: true }
                                                            }
                                                            div { class: "v-activity-feed__inner",
                                                                EntryContent { entry }
                                                            }
                                                        }
                                                    }
                                                },
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    if variant == ActivityFeedVariant::Thread {
                        svg {
                            class: "v-activity-feed__thread",
                            "aria-hidden": "true",
                            "focusable": "false",
                            onmounted: move |event: MountedEvent| {
                                #[cfg(target_arch = "wasm32")]
                                if let Some(el) = event
                                    .downcast::<web_sys::Element>()
                                    .and_then(|e| wasm_bindgen::JsCast::dyn_into::<web_sys::SvgElement>(e.clone()).ok())
                                {
                                    layer_el.set(Some(el));
                                }
                                #[cfg(not(target_arch = "wasm32"))]
                                let _ = event;
                            },
                        }
                    }
                }
                if remaining > 0 {
                    footer { class: "v-activity-feed__footer",
                        Button {
                            variant: ButtonVariant::Secondary,
                            size: ButtonSize::Sm,
                            "aria-controls": list_id.clone(),
                            onclick: on_reveal,
                            AnimatedIcon {
                                icon: icons::CHEVRON_DOWN,
                                size: IconSize::Sm,
                                preset: IconMotion::Bounce,
                            }
                            "{show_more_text}"
                        }
                        Meta {
                            "{visible_len}"
                            " of "
                            "{total}"
                        }
                    }
                }
            }
            span { role: "status", "aria-live": "polite", class: "sr-only", "{announcement}" }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(
        id: &str,
        actor: Option<&str>,
        date_time: Option<&str>,
        group: Option<&str>,
    ) -> ActivityEntry {
        let mut e = ActivityEntry::new(id, format!("Entry {id}"));
        e.actor = actor.map(ActivityActor::new);
        e.date_time = date_time.map(str::to_string);
        e.group = group.map(str::to_string);
        e
    }

    #[test]
    fn parses_iso_timestamps_and_respects_offsets() {
        let a = parse_iso_ms("2026-10-07T10:42:00+05:30").unwrap();
        let b = parse_iso_ms("2026-10-07T10:31:00+05:30").unwrap();
        assert_eq!(a - b, 11.0 * 60.0 * 1000.0);

        let utc = parse_iso_ms("2026-10-07T05:12:00Z").unwrap();
        assert_eq!(a, utc);
        assert_eq!(parse_iso_ms("2026-10-07T05:12:00z"), Some(utc));
        assert_eq!(parse_iso_ms("2026-10-07T05:12:00"), Some(utc));
        assert_eq!(parse_iso_ms("2026-10-07T10:12:00+05"), Some(utc));
        assert_eq!(parse_iso_ms("2026-10-07T10:12:00+0500"), Some(utc));
        assert_eq!(parse_iso_ms("2026-10-07T10:12:00+05:00"), Some(utc));
        assert_eq!(parse_iso_ms("2026-10-07T00:42:00-04:30"), Some(utc));
        assert_eq!(parse_iso_ms("1970-01-01"), Some(0.0));
        assert!(parse_iso_ms("2024-02-29T12:00:00Z").is_some());

        let with_ms = parse_iso_ms("2026-10-07T05:12:00.250Z").unwrap();
        assert_eq!(with_ms - utc, 250.0);

        let plus_five = entry("p1", Some("Mira"), Some("2026-10-07T10:00:00+05"), None);
        let zulu = entry("p2", Some("Mira"), Some("2026-10-07T05:10:00Z"), None);
        assert!(joins(ActivityFeedVariant::Bursts, &plus_five, &zulu));

        for invalid in [
            "not-a-date",
            "2026-02-30T10:00:00Z",
            "2026-02-29T10:00:00Z",
            "1900-02-29T10:00:00Z",
            "2026-10-07T10:42:00+5:00",
            "2026-10-07T10:42:00+05:0",
            "2026-10-07T+1:00:00Z",
            "2026-10-07T10:42:00   Z",
            "2026-10-07T10:42:00.Z",
            "2026-10-07T10:42:00+24:00",
            "2026-10-07T10:42:00+05:60",
        ] {
            assert!(
                parse_iso_ms(invalid).is_none(),
                "expected None for {invalid:?}"
            );
        }
    }

    #[test]
    fn exits_precede_the_next_survivor_after_reordering_and_reinsertion() {
        let place = Place {
            first: true,
            last: true,
            day_end: false,
            size: 1,
        };
        let row = |id: &str| RenderItem::Row {
            key: id.into(),
            entry: Box::new(ActivityEntry::new(id, id)),
            place,
            leaving: false,
        };
        let previous = ["a", "group", "b", "gone", "c", "d", "tail"].map(|id| {
            if id == "group" {
                SnapshotItem::GroupLabel(id.into())
            } else {
                SnapshotItem::Row(id.into())
            }
        });
        let leaving =
            ["a", "b", "c", "tail"].map(|id| (id.to_owned(), (ActivityEntry::new(id, id), place)));
        let merged = merge_leaving_items(
            vec![row("new"), row("d"), row("c")],
            &previous,
            &HashMap::from(leaving),
            &HashMap::from([("group".into(), "Today".into())]),
            |item| matches!(item.key(), "new" | "d" | "c"),
        );
        let order: Vec<_> = merged
            .iter()
            .map(|item| match item {
                RenderItem::Row { key, leaving, .. } => (key.as_str(), *leaving),
                RenderItem::GroupLabel { label, leaving, .. } => (label.as_str(), *leaving),
            })
            .collect();
        assert_eq!(
            order,
            [
                ("new", false),
                ("d", false),
                ("a", true),
                ("Today", true),
                ("b", true),
                ("c", false),
                ("tail", true)
            ]
        );
    }

    #[test]
    fn merge_leaving_items_preserves_order_for_bulk_removal_patterns() {
        let place = Place {
            first: true,
            last: true,
            day_end: false,
            size: 1,
        };
        let ids: Vec<String> = (0..12).map(|i| format!("r{i}")).collect();
        let previous: Vec<SnapshotItem> = ids.iter().cloned().map(SnapshotItem::Row).collect();
        for mode in ["mid", "tail", "all", "alternate"] {
            let is_leaving = |i: usize| match mode {
                "mid" => (3..9).contains(&i),
                "tail" => i >= 6,
                "all" => true,
                "alternate" => i % 2 == 1,
                _ => false,
            };
            let mut active = Vec::new();
            let mut leaving = HashMap::new();
            let mut live_ids = HashSet::new();
            for (i, id) in ids.iter().enumerate() {
                if is_leaving(i) {
                    leaving.insert(id.clone(), (ActivityEntry::new(id, id), place));
                } else {
                    live_ids.insert(id.clone());
                    active.push(RenderItem::Row {
                        key: id.clone(),
                        entry: Box::new(ActivityEntry::new(id, id)),
                        place,
                        leaving: false,
                    });
                }
            }
            let merged =
                merge_leaving_items(active, &previous, &leaving, &HashMap::new(), |item| {
                    live_ids.contains(item.key())
                });
            let actual: Vec<(&str, bool)> = merged
                .iter()
                .map(|item| match item {
                    RenderItem::Row { key, leaving, .. } => (key.as_str(), *leaving),
                    RenderItem::GroupLabel { key, leaving, .. } => (key.as_str(), *leaving),
                })
                .collect();
            let expected: Vec<(&str, bool)> = ids
                .iter()
                .enumerate()
                .map(|(i, id)| (id.as_str(), is_leaving(i)))
                .collect();
            assert_eq!(actual, expected, "mode={mode}");
        }
    }

    #[test]
    fn grouping_matches_upstream_thread_ledger_and_bursts_rules() {
        let fixture = vec![
            entry(
                "e1",
                Some("Mira Shah"),
                Some("2026-10-07T10:42:00+05:30"),
                Some("Today"),
            ),
            entry(
                "e2",
                Some(" Mira Shah "),
                Some("2026-10-07T10:31:00+05:30"),
                Some("Today"),
            ),
            entry(
                "e3",
                Some("Mira Shah"),
                Some("2026-10-07T09:40:00+05:30"),
                Some("Today"),
            ),
            entry(
                "e4",
                Some("Arun Rao"),
                Some("2026-10-07T09:35:00+05:30"),
                Some("Today"),
            ),
            entry("e5", None, Some("2026-10-07T09:30:00+05:30"), Some("Today")),
            entry(
                "e6",
                Some("Mira Shah"),
                Some("2026-10-06T16:00:00+05:30"),
                Some("Yesterday"),
            ),
            entry("e7", Some("Mira Shah"), None, Some("Yesterday")),
        ];

        let group_sizes = |variant: ActivityFeedVariant| -> Vec<usize> {
            let mut out = Vec::new();
            for day_range in runs_ranges(&fixture, |a, b| a.group == b.group) {
                let day = &fixture[day_range];
                for r in runs_ranges(day, |a, b| joins(variant, a, b)) {
                    out.push(r.len());
                }
            }
            out
        };

        assert_eq!(
            group_sizes(ActivityFeedVariant::Thread),
            vec![1, 1, 1, 1, 1, 1, 1]
        );
        assert_eq!(group_sizes(ActivityFeedVariant::Ledger), vec![3, 1, 1, 2]);
        assert_eq!(
            group_sizes(ActivityFeedVariant::Bursts),
            vec![2, 1, 1, 1, 1, 1]
        );
    }

    #[test]
    fn key_groups_preserves_existing_day_identity_across_prepends() {
        let e_a = entry("a", None, None, Some("Today"));
        let e_b = entry("b", None, None, Some("Today"));
        let e_x = entry("x", None, None, Some("Today"));

        let initial = [e_a.clone(), e_b.clone()];
        let initial_keys = key_groups(&[&initial[..]], &HashMap::new(), "d:");
        assert_eq!(initial_keys, vec!["d:a"]);

        let mut previous = HashMap::new();
        previous.insert("a".to_string(), initial_keys[0].clone());
        previous.insert("b".to_string(), initial_keys[0].clone());

        let prepended = [e_x, e_a, e_b];
        let next_keys = key_groups(&[&prepended[..]], &previous, "d:");
        assert_eq!(next_keys, vec!["d:a"]);
    }

    #[test]
    fn count_prepended_and_initials_and_fnv1a_match_upstream() {
        let prev = vec!["a".to_string(), "b".to_string(), "c".to_string()];
        let next_prepend = vec![
            "x".to_string(),
            "a".to_string(),
            "b".to_string(),
            "c".to_string(),
        ];
        let next_append = vec![
            "a".to_string(),
            "b".to_string(),
            "c".to_string(),
            "d".to_string(),
        ];
        assert_eq!(count_prepended(&prev, &next_prepend), 1);
        assert_eq!(count_prepended(&prev, &next_append), 0);

        assert_eq!(initials_of("Mira Shah"), "MS");
        assert_eq!(initials_of("  Arun  "), "A");
        assert_eq!(initials_of("A B C"), "AB");

        assert_eq!(hash_fnv1a(""), 2_166_136_261);
        let d = spine_path(18.0, 46.0, 120.0, "a>b", false);
        assert!(d.starts_with("M18.00 46.00C"));
        assert!(d.ends_with("18.00 120.00"));
        assert_eq!(
            lerp_points(&[(0.0, 0.0)], &[(10.0, 20.0)], 0.5),
            vec![(5.0, 10.0)]
        );
    }
}
