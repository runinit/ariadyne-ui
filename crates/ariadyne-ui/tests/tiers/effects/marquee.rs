//! Marquee motion, single-list semantics and accessible pause controls.

use crate::common;

use ariadyne_ui::ui::*;
use common::*;
use dioxus::prelude::*;

#[test]
fn reversal_passes_through_current_velocity_on_the_same_strip() {
    let state = MarqueeMotion {
        phase: 290.,
        velocity: 40.,
        scroll_velocity: -1200.,
        scroll_direction: 1.,
    };
    let mut next = advance_marquee(state, 0.016, 40., 300., true);
    assert!(next.velocity < state.velocity && next.velocity > 0.);
    for _ in 0..90 {
        next = advance_marquee(next, 0.016, 40., 300., true);
        assert!((0.0..300.0).contains(&next.phase));
    }
    assert!(next.velocity < 0.);
    assert_eq!(next.scroll_direction, -1.);
    assert_eq!(marquee_scroll_velocity(-100., 0.0001), -2400.);
}

#[test]
fn background_time_and_malformed_inputs_are_bounded() {
    let state = MarqueeMotion {
        phase: 20.,
        velocity: 32.,
        ..Default::default()
    };
    assert_eq!(
        advance_marquee(state, 80., 32., 400., false),
        advance_marquee(state, 0.05, 32., 400., false)
    );
    assert_eq!(
        advance_marquee(state, 0.016, f64::NAN, 400., true).phase,
        0.
    );
    assert_eq!(marquee_depth(100., 200., 1.), (0., 1.));
    assert_eq!(marquee_depth(5000., 200., 10.), (3., 0.72));
}

#[test]
fn one_list_four_inert_copies_and_linked_controls() {
    let html =
        render(|| rsx! {Marquee { items:vec![rsx!{span {id:"original","One"}},rsx!{"Two"}] }});
    assert_has(
        &html,
        &[
            "<section",
            r#"data-slot="marquee""#,
            r#"data-direction="left""#,
            r#"data-speed="slow""#,
            r#"data-presentation="flat""#,
            r#"data-motion="paused""#,
            "Highlights",
            r#"role="status""#,
            "Paused",
            "<button",
            "Pause motion",
            r#"data-slot="marquee-content""#,
            "<li>Two</li>",
        ],
    );
    assert_lacks(
        &html,
        &[
            "data-content-focused",
            "data-scroll-responsive",
            "Resume motion",
        ],
    );
    for (attr, suffix) in [
        ("aria-labelledby", "-label"),
        ("aria-controls", "-viewport"),
    ] {
        let Some((_, rest)) = html.split_once(&format!("{attr}=\"")) else {
            panic!("missing attribute {attr} in {html}");
        };
        let Some((id, _)) = rest.split_once('"') else {
            panic!("unterminated attribute {attr} in {html}");
        };
        assert!(id.ends_with(suffix));
        assert_eq!(html.matches(&format!("id=\"{id}\"")).count(), 1);
    }
    assert_eq!(html.matches("<li>").count(), 2);
    assert_eq!(html.matches(r#"id="original""#).count(), 1);
    assert_eq!(html.matches(r#"data-slot="marquee-copy""#).count(), 4);
    for pos in ["before-outer", "before", "after", "after-outer"] {
        let Some(tag) = html.split("<ul ").find_map(|tag| {
            let (open_tag, _) = tag.split_once('>')?;
            open_tag
                .contains(&format!("data-copy-position=\"{pos}\""))
                .then_some(open_tag)
        }) else {
            panic!("missing marquee copy {pos} in {html}");
        };
        assert_has(tag, &[r#"aria-hidden="true""#, " inert=true"]);
    }
}

#[test]
fn overrides_merge_and_depth_is_clamped() {
    let html = render(|| {
        rsx! {Marquee {
            items:vec![], label:"Ideas", aria_label:"Selected ideas", class:"custom", style:"color:red",
            default_paused:true, respond_to_scroll:true, direction:MarqueeDirection::Right,
            speed:MarqueeSpeed::Fast, presentation:MarqueePresentation::Depth,
            tilt_x:50.0, tilt_y:-60.0, perspective:50.0
        }}
    });
    assert_has(
        &html,
        &[
            r#"aria-label="Selected ideas""#,
            "v-marquee custom",
            "color:red",
            "--marquee-tilt-x:15deg",
            "--marquee-tilt-y:-30deg",
            "--marquee-perspective:max(500px, var(--marquee-viewport, 0px))",
            r#"data-direction="right""#,
            r#"data-speed="fast""#,
            r#"data-presentation="depth""#,
            r#"data-scroll-responsive="true""#,
            "Resume motion",
        ],
    );
    assert_lacks(&html, &["aria-labelledby", "Pause motion"]);
}

#[test]
fn controlled_pause_and_external_label_take_precedence() {
    let html = render(
        || rsx! {Marquee {items:vec![],aria_labelledby:"external",paused:Some(false),default_paused:true,tilt_x:f64::NAN,tilt_y:60.0,perspective:2500.0}},
    );
    assert_has(
        &html,
        &[
            r#"aria-labelledby="external""#,
            "Pause motion",
            "--marquee-tilt-x:4deg",
            "--marquee-tilt-y:30deg",
            "--marquee-perspective:max(2000px, var(--marquee-viewport, 0px))",
        ],
    );
    assert_lacks(&html, &["Resume motion"]);
}
