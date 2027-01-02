//! Which elements get a morphing outline, and how it is painted.

use super::dom::ElementExt;
use crate::motion::settings::{
    FACTORY_TIERS, MorphCategory, MorphProfile, MotionMode, MotionSettings, Tier, TierName,
};
use web_sys::HtmlElement;

/// Elements of a category, and the kind of outline they get.
fn members(category: MorphCategory) -> (&'static str, TierName) {
    match category {
        MorphCategory::Buttons => (
            concat!(
                ".v-btn:not(.-ghost),.v-select,.v-toggle,.v-native,.v-dock__action,.v-menubar__trigger,.v-cal__month,",
                ".v-caption-pill,.v-toolbar__toggle"
            ),
            TierName::Pill,
        ),
        MorphCategory::Icons => (
            concat!(
                ".v-ibtn,",
                ".v-disk:not(.v-input>.v-disk):not(.v-igroup>.v-disk):not(.v-select .v-disk):not(.v-menu__item .v-disk),",
                ".v-search__disk,.v-collapse,.v-assist__close,.v-attached,.v-play,.v-edit,.v-node__port,.v-receipt__dot,",
                ".v-mood .v-face"
            ),
            TierName::Tile,
        ),
        MorphCategory::Pills => (
            concat!(
                ".v-badge:not(.-count):not(.-sm),.v-time,.v-stamp,.v-delta,.v-kbd,.v-capsule__name,.v-nav__count,",
                ".v-cal__wk.-on,.v-week__day,.v-bubble,.v-pager button,.v-marker,.v-prov,.v-block-step-pill"
            ),
            TierName::Tile,
        ),
        MorphCategory::Cards => (
            concat!(
                ".v-card,.v-record,.v-resource,.v-file,.v-alert,.v-state,.v-md__detail,.v-event,.v-needs,.v-upgrade,.v-node,",
                ".v-inspector,.v-palette__item,.v-validation,.v-compact,.v-widget,.v-capsule,.v-band,.v-kv.-panel,",
                r#".v-quest__opt,.v-collapsible__body,.v-acc>details,.v-acc>[data-slot="accordion-item"],.v-empty,"#,
                ".v-feature__body,.v-resizable,.v-table-wrap,.v-list.-grouped,.v-mobile,.v-notch"
            ),
            TierName::Card,
        ),
        MorphCategory::Skeleton => (".v-skel", TierName::Pill),
        MorphCategory::Nav => (
            concat!(
                r#".v-nav__item[aria-current="page"],"#,
                r#".v-tabs:not(.-underline) .v-tabs:not(.-underline) .v-tab[aria-selected="true"],.v-item,.v-tabs.-pills,"#,
                r#".v-tabs.-lenses,.v-seg,.v-menubar,.v-dock__item[aria-current="page"],.v-datestrip button[aria-pressed="true"],"#,
                r#".v-cal__d:is([aria-selected="true"],[aria-pressed="true"],[data-state="active"]),"#,
                r#".v-menu__item:is([aria-selected="true"],[data-highlighted],[data-state="checked"]),"#,
                r#".v-toolbar,.v-bottom-nav__item:is([aria-current="page"],[data-state="active"]),.v-block-step-pill[aria-current="step"]"#
            ),
            TierName::Nav,
        ),
        MorphCategory::Inputs => (
            "label.v-input,div.v-input,.v-igroup,.v-cmd__input,.v-combo .v-input,.v-otp input,.v-textarea",
            TierName::Nav,
        ),
        MorphCategory::Controls => (
            concat!(
                ".v-switch,.v-weekdays label,.v-iradio,.v-check input,.v-radio input,.v-slider,.v-track,.v-mood button,.v-hex,",
                ".v-avatar:not(.-square),.v-ratio,.v-file__thumb,.v-mask,.v-drops .v-drop,",
                ".v-rating__item,.v-color-swatch-picker__item"
            ),
            TierName::Tile,
        ),
        MorphCategory::Surfaces => (
            concat!(
                ".v-dialog,.v-sheet,.v-drawer,.v-menu,.v-popover,.v-cmd,.v-toast,.v-assist,.v-dock,.v-dockpanel,.v-sidebar,",
                ".v-scroller,.v-scroll,.v-hovercard>.v-popover,.v-collage,.v-feature,.v-ring,.v-prose,.v-bulk-bar,.v-bottom-nav"
            ),
            TierName::Card,
        ),
    }
}

const FILLED: &str = concat!(
    ".v-btn:not(.-outline):not(.-ghost):not(.v-seg .v-btn),.v-badge:not(.-dashed):not(.-test),.v-card,.v-disk,",
    ".v-ibtn.-ink,.v-ibtn.-pink,.v-ibtn.-beige,.v-ibtn.-cream,.v-select,.v-time,.v-stamp,.v-delta,",
    r#".v-toggle[aria-pressed="true"],.v-alert,.v-state:not(.-filtered),.v-event,.v-item.-selected,.v-md__detail,"#,
    r#".v-tabs:not(.-underline) .v-tab[aria-selected="true"],.v-nav__item[aria-current="page"],.v-dock__action,"#,
    ".v-kbd,.v-bubble,.v-capsule__name,.v-nav__count,.v-week__day,.v-cal__month,.v-caption-pill,",
    r#".v-menubar__trigger[aria-expanded="true"],.v-search__disk,.v-collapse,.v-assist__close,.v-attached,.v-play,"#,
    r#".v-receipt__dot,.v-mood .v-face,.v-pager button[aria-current="page"],.v-datestrip button[aria-pressed="true"],"#,
    r#".v-cal__d:is([aria-selected="true"],[aria-pressed="true"],[data-state="active"]),.v-cal__wk.-on,.v-switch,"#,
    ".v-weekdays label,.v-iradio:has(input:checked),.v-hex,.v-avatar,.v-skel,.v-track,.v-quest__opt,.v-band,",
    ".v-compact,.v-widget,.v-capsule,.v-node,.v-inspector,.v-palette__item,.v-validation,.v-upgrade,.v-needs,",
    ".v-record,.v-resource,.v-file,.v-kv.-panel,.v-collapsible__body,.v-acc>details,",
    r#".v-acc>[data-slot="accordion-item"],.v-list.-grouped,.v-table-wrap,.v-mobile,.v-notch,.v-dialog,.v-sheet,"#,
    ".v-drawer,.v-menu,.v-popover,.v-cmd,.v-toast,.v-assist,.v-dock,.v-dockpanel,.v-sidebar,.v-scroller,.v-collage,",
    ".v-feature__body,.v-feature,.v-ratio,.v-file__thumb,.v-mask,.v-igroup,label.v-input,div.v-input,.v-cmd__input,",
    r#".v-item,.v-menu__item:is([aria-selected="true"],[data-highlighted],[data-state="checked"]),"#,
    r#".v-dock__item[aria-current="page"],.v-toggle,.v-toolbar,.v-toolbar__toggle[aria-pressed="true"],"#,
    r#".v-bottom-nav__item:is([aria-current="page"],[data-state="active"]),.v-bulk-bar,"#,
    r#".v-block-step-pill[aria-current="step"],.v-color-swatch-picker__item[aria-checked="true"]"#
);
const STROKED: &str = concat!(
    ".v-btn.-outline,.v-badge.-dashed,.v-badge.-test,.v-ibtn,.v-menubar,.v-otp,.v-ring,.v-pager button,",
    ".v-resizable,.v-scroll,.v-state.-filtered,.v-drops .v-drop,.v-mood button,.v-node__port,",
    ".v-hovercard>.v-popover,.v-color-swatch-picker__item"
);
const NEVER: &str = concat!(
    ".v-label,.v-field,.v-help,.v-prov,.v-marker,.v-prose,.v-caps,.v-meta,.v-quiet,.v-sr,",
    "label:not(.v-switch):not(.v-weekdays label),legend,dt,dd,p,h1,h2,h3,h4,caption,",
    r#"th:not([data-slot="calendar-week-number"])"#
);
/// Elements that cannot hold a child.
const VOID: [&str; 6] = ["INPUT", "SELECT", "TEXTAREA", "HR", "IMG", "BR"];

/// How a host's outline is painted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[doc(hidden)]
#[allow(missing_docs)]
pub struct Resolved {
    /// `fill`, `stroke` or `both`.
    pub mode: &'static str,
    pub tier: TierName,
    /// Asked for with `data-morph`, rather than found by class.
    pub explicit: bool,
}

/// Filters out an engine-written automatic `data-morph` value so resolution sees only explicit
/// caller overrides.
fn filter_requested_morph<'a>(
    requested: Option<&'a str>,
    auto_mode: Option<&str>,
) -> Option<&'a str> {
    requested.filter(|mode| Some(*mode) != auto_mode)
}

/// Returns `true` when an ancestor's `data-morph="none"` suppresses implicit morphing without
/// overriding an explicit child opt-in (`fill`, `stroke`, or `both`).
fn suppressed_by_ancestor(explicit_mode: Option<&str>, ancestor_morph_none: bool) -> bool {
    explicit_mode.is_none() && ancestor_morph_none
}

/// Match markup before touching styles. The style read phase excludes scroll containers.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn candidate(
    el: &HtmlElement,
    category: MorphCategory,
    settings: &MotionSettings,
    auto_mode: Option<&str>,
) -> Option<Resolved> {
    if VOID.contains(&el.tag_name().as_str())
        || el
            .within(r#"[data-motion="off"],[hidden],svg,.tp,.ap,.code"#)
            .is_some()
    {
        return None;
    }
    let data = |name: &str| el.dataset().get(name).filter(|v| !v.is_empty());
    let plain = ["DIV", "SPAN"].contains(&el.tag_name().as_str())
        && data("shape").is_none()
        && data("tier").is_none()
        && el
            .class_name()
            .split_ascii_whitespace()
            .all(|c| c == "v-alive" || super::morph::MARKERS.contains(&c));
    if plain || el.is(NEVER) || el.is(".v-tip,.v-tooltip") {
        return None;
    }
    let tier = data("tier").as_deref().and_then(TierName::parse);
    let requested_owned = data("morph");
    let requested = filter_requested_morph(requested_owned.as_deref(), auto_mode);
    if requested == Some("none") {
        return None;
    }
    let explicit_mode = ["fill", "stroke", "both"]
        .into_iter()
        .find(|m| requested == Some(*m));
    // Top-layer `[popover]` overlays (Sheet, Dialog, Popover, Menu, Select) keep their trigger's
    // DOM ancestry (D6); stop ancestor `data-morph="none"` inheritance at the nearest `[popover]`
    // boundary unless that popover (or a descendant inside it) explicitly sets `data-morph="none"`.
    let ancestor_morph_none = el
        .within(r#"[data-morph="none"],[popover]"#)
        .is_some_and(|boundary| boundary.get_attribute("data-morph").as_deref() == Some("none"));
    if suppressed_by_ancestor(explicit_mode, ancestor_morph_none) {
        return None;
    }
    let (selector, fallback) = members(category);
    if explicit_mode.is_none()
        && (settings.mode == MotionMode::Off || !settings.category(category) || !el.is(selector))
    {
        return None;
    }
    if let Some(mode) = explicit_mode {
        let tier = tier.unwrap_or_else(|| {
            if data("shape").is_some() {
                TierName::Blob
            } else if el.is(r#".v-card,[role="tablist"]"#) {
                TierName::Card
            } else if el.is(".v-nav__item,.v-tab") {
                TierName::Nav
            } else if el.is(".v-ibtn") {
                TierName::Tile
            } else {
                TierName::Pill
            }
        });
        return Some(Resolved {
            mode,
            tier,
            explicit: true,
        });
    }
    let mode = if el.is(
        r#".v-select:not(.-ink):not([data-appearance="inset"]):not([data-appearance="editorial"])"#,
    ) {
        // Default and contour Select triggers hand paint to `svg.v-morph` (select.css clears
        // box-shadow); drawing both fill and `--v-edge` stroke keeps the border visible and alive.
        "both"
    } else if el.is(FILLED) {
        "fill"
    } else if el.is(STROKED) {
        "stroke"
    } else {
        return None;
    };
    Some(Resolved {
        mode,
        tier: tier.unwrap_or(fallback),
        explicit: false,
    })
}

/// The host's tier. `data-*` attributes on the host apply only to values the profile left alone.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn tier(el: &HtmlElement, name: TierName, profile: &MorphProfile) -> Tier {
    let mut tier = *profile.tier(name);
    let factory = &FACTORY_TIERS[name as usize];
    let data = el.dataset();
    let set = |field: &mut f64, factory: f64, key: &str| {
        if *field == factory
            && let Some(value) = data
                .get(key)
                .and_then(|v| v.trim().parse().ok())
                .filter(|v: &f64| v.is_finite())
        {
            *field = value;
        }
    };
    set(&mut tier.reach, factory.reach, "reach");
    set(&mut tier.inside, factory.inside, "inside");
    set(&mut tier.amp, factory.amp, "amp");
    set(&mut tier.lobes, factory.lobes, "lobes");
    set(&mut tier.depth, factory.depth, "depth");
    set(&mut tier.asym, factory.asym, "asym");
    set(&mut tier.spread, factory.spread, "spread");
    tier
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filter_requested_morph_ignores_only_matching_auto_mode() {
        assert_eq!(filter_requested_morph(Some("both"), Some("both")), None);
        assert_eq!(
            filter_requested_morph(Some("none"), Some("both")),
            Some("none")
        );
        assert_eq!(
            filter_requested_morph(Some("stroke"), Some("fill")),
            Some("stroke")
        );
        assert_eq!(filter_requested_morph(Some("both"), None), Some("both"));
        assert_eq!(filter_requested_morph(None, Some("both")), None);
    }

    #[test]
    fn ancestor_morph_none_suppresses_implicit_but_allows_explicit_opt_in() {
        assert!(suppressed_by_ancestor(None, true));
        assert!(!suppressed_by_ancestor(None, false));
        assert!(!suppressed_by_ancestor(Some("fill"), true));
        assert!(!suppressed_by_ancestor(Some("stroke"), true));
        assert!(!suppressed_by_ancestor(Some("both"), true));
    }
}
