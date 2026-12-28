//! Opt-in counters for verifying morph engine work (`morph-metrics` feature).
//!
//! Counters are thread-local and cumulative until [`reset`] is called. With the feature off this
//! module is not compiled and the morph engine carries no metric code.

use std::cell::Cell;

/// A point-in-time copy of the morph engine counters.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MorphMetricsSnapshot {
    /// Animation-frame ticks observed by the engine.
    pub ticks: u64,
    /// Ticks that reported more work was needed.
    pub active_ticks: u64,
    /// Sum of live morph hosts visited across ticks.
    pub live_visits: u64,
    /// `getBoundingClientRect()` calls.
    pub rect_reads: u64,
    /// Computed-style and offset-width/height box reads.
    pub style_or_box_reads: u64,
    /// Calls into the body step.
    pub body_steps: u64,
    /// Body steps that computed a fresh frame.
    pub body_steps_computed: u64,
    /// Body steps served from the resting throttle cache.
    pub body_steps_throttled: u64,
    /// Changes to the main outline path data.
    pub path_changes: u64,
    /// Writes to the main outline path `d` attribute.
    pub path_attr_writes: u64,
    /// Writes to auxiliary SVG elements, overlays and cycling fills.
    pub aux_writes: u64,
    /// Attempts to set a `transform` style, host or outline.
    pub transform_write_attempts: u64,
    /// `transform` style writes that changed the inline value.
    pub transform_writes: u64,
    /// Layout-affecting or repaint style, attribute and class writes.
    pub layout_or_repaint_writes: u64,
    /// Full host rebuilds.
    pub host_rebuilds: u64,
    /// In-place host repaints without a rebuild.
    pub host_in_place_repaints: u64,
    /// Drawn host frames that requested another frame.
    pub active_host_frames: u64,
    /// Drawn host frames whose host box intersected the viewport.
    pub visible_host_frames: u64,
    /// Drawn host frames outside the viewport or hidden.
    pub offscreen_host_frames: u64,
    /// Hosts currently mounted in the engine.
    pub mounted_hosts: usize,
    /// Mounted hosts that currently have a live decoration.
    pub live_hosts: usize,
    /// Active hosts recorded during the last tick.
    pub last_tick_active_hosts: usize,
    /// Visible hosts recorded during the last tick.
    pub last_tick_visible_hosts: usize,
    /// Offscreen hosts recorded during the last tick.
    pub last_tick_offscreen_hosts: usize,
    /// Highest number of live hosts visited in one tick since reset.
    pub peak_live_hosts: usize,
}

struct Counters {
    ticks: Cell<u64>,
    active_ticks: Cell<u64>,
    live_visits: Cell<u64>,
    rect_reads: Cell<u64>,
    style_or_box_reads: Cell<u64>,
    body_steps: Cell<u64>,
    body_steps_computed: Cell<u64>,
    body_steps_throttled: Cell<u64>,
    path_changes: Cell<u64>,
    path_attr_writes: Cell<u64>,
    aux_writes: Cell<u64>,
    transform_write_attempts: Cell<u64>,
    transform_writes: Cell<u64>,
    layout_or_repaint_writes: Cell<u64>,
    host_rebuilds: Cell<u64>,
    host_in_place_repaints: Cell<u64>,
    active_host_frames: Cell<u64>,
    visible_host_frames: Cell<u64>,
    offscreen_host_frames: Cell<u64>,
    last_tick_active_hosts: Cell<usize>,
    last_tick_visible_hosts: Cell<usize>,
    last_tick_offscreen_hosts: Cell<usize>,
    peak_live_hosts: Cell<usize>,
    tick_active_hosts: Cell<usize>,
    tick_visible_hosts: Cell<usize>,
    tick_offscreen_hosts: Cell<usize>,
}

thread_local! {
    static COUNTERS: Counters = const {
        Counters {
            ticks: Cell::new(0),
            active_ticks: Cell::new(0),
            live_visits: Cell::new(0),
            rect_reads: Cell::new(0),
            style_or_box_reads: Cell::new(0),
            body_steps: Cell::new(0),
            body_steps_computed: Cell::new(0),
            body_steps_throttled: Cell::new(0),
            path_changes: Cell::new(0),
            path_attr_writes: Cell::new(0),
            aux_writes: Cell::new(0),
            transform_write_attempts: Cell::new(0),
            transform_writes: Cell::new(0),
            layout_or_repaint_writes: Cell::new(0),
            host_rebuilds: Cell::new(0),
            host_in_place_repaints: Cell::new(0),
            active_host_frames: Cell::new(0),
            visible_host_frames: Cell::new(0),
            offscreen_host_frames: Cell::new(0),
            last_tick_active_hosts: Cell::new(0),
            last_tick_visible_hosts: Cell::new(0),
            last_tick_offscreen_hosts: Cell::new(0),
            peak_live_hosts: Cell::new(0),
            tick_active_hosts: Cell::new(0),
            tick_visible_hosts: Cell::new(0),
            tick_offscreen_hosts: Cell::new(0),
        }
    };
}

/// Copies the current counters, including live host counts from the engine.
pub fn snapshot() -> MorphMetricsSnapshot {
    let (mounted_hosts, live_hosts) = super::browser::morph::host_counts();
    COUNTERS.with(|c| MorphMetricsSnapshot {
        ticks: c.ticks.get(),
        active_ticks: c.active_ticks.get(),
        live_visits: c.live_visits.get(),
        rect_reads: c.rect_reads.get(),
        style_or_box_reads: c.style_or_box_reads.get(),
        body_steps: c.body_steps.get(),
        body_steps_computed: c.body_steps_computed.get(),
        body_steps_throttled: c.body_steps_throttled.get(),
        path_changes: c.path_changes.get(),
        path_attr_writes: c.path_attr_writes.get(),
        aux_writes: c.aux_writes.get(),
        transform_write_attempts: c.transform_write_attempts.get(),
        transform_writes: c.transform_writes.get(),
        layout_or_repaint_writes: c.layout_or_repaint_writes.get(),
        host_rebuilds: c.host_rebuilds.get(),
        host_in_place_repaints: c.host_in_place_repaints.get(),
        active_host_frames: c.active_host_frames.get(),
        visible_host_frames: c.visible_host_frames.get(),
        offscreen_host_frames: c.offscreen_host_frames.get(),
        mounted_hosts,
        live_hosts,
        last_tick_active_hosts: c.last_tick_active_hosts.get(),
        last_tick_visible_hosts: c.last_tick_visible_hosts.get(),
        last_tick_offscreen_hosts: c.last_tick_offscreen_hosts.get(),
        peak_live_hosts: c.peak_live_hosts.get(),
    })
}

/// Resets every cumulative counter and per-tick count; the live host baseline becomes the peak.
pub fn reset() {
    let (_, live_hosts) = super::browser::morph::host_counts();
    COUNTERS.with(|c| {
        c.ticks.set(0);
        c.active_ticks.set(0);
        c.live_visits.set(0);
        c.rect_reads.set(0);
        c.style_or_box_reads.set(0);
        c.body_steps.set(0);
        c.body_steps_computed.set(0);
        c.body_steps_throttled.set(0);
        c.path_changes.set(0);
        c.path_attr_writes.set(0);
        c.aux_writes.set(0);
        c.transform_write_attempts.set(0);
        c.transform_writes.set(0);
        c.layout_or_repaint_writes.set(0);
        c.host_rebuilds.set(0);
        c.host_in_place_repaints.set(0);
        c.active_host_frames.set(0);
        c.visible_host_frames.set(0);
        c.offscreen_host_frames.set(0);
        c.last_tick_active_hosts.set(0);
        c.last_tick_visible_hosts.set(0);
        c.last_tick_offscreen_hosts.set(0);
        c.peak_live_hosts.set(live_hosts);
        c.tick_active_hosts.set(0);
        c.tick_visible_hosts.set(0);
        c.tick_offscreen_hosts.set(0);
    });
}

/// The current snapshot encoded as a JSON object with one key per snapshot field.
pub fn snapshot_json() -> String {
    let s = snapshot();
    format!(
        "{{\"ticks\":{},\"active_ticks\":{},\"live_visits\":{},\"rect_reads\":{},\"style_or_box_reads\":{},\"body_steps\":{},\"body_steps_computed\":{},\"body_steps_throttled\":{},\"path_changes\":{},\"path_attr_writes\":{},\"aux_writes\":{},\"transform_write_attempts\":{},\"transform_writes\":{},\"layout_or_repaint_writes\":{},\"host_rebuilds\":{},\"host_in_place_repaints\":{},\"active_host_frames\":{},\"visible_host_frames\":{},\"offscreen_host_frames\":{},\"mounted_hosts\":{},\"live_hosts\":{},\"last_tick_active_hosts\":{},\"last_tick_visible_hosts\":{},\"last_tick_offscreen_hosts\":{},\"peak_live_hosts\":{}}}",
        s.ticks,
        s.active_ticks,
        s.live_visits,
        s.rect_reads,
        s.style_or_box_reads,
        s.body_steps,
        s.body_steps_computed,
        s.body_steps_throttled,
        s.path_changes,
        s.path_attr_writes,
        s.aux_writes,
        s.transform_write_attempts,
        s.transform_writes,
        s.layout_or_repaint_writes,
        s.host_rebuilds,
        s.host_in_place_repaints,
        s.active_host_frames,
        s.visible_host_frames,
        s.offscreen_host_frames,
        s.mounted_hosts,
        s.live_hosts,
        s.last_tick_active_hosts,
        s.last_tick_visible_hosts,
        s.last_tick_offscreen_hosts,
        s.peak_live_hosts
    )
}

/// Marks the start of one engine tick, resetting the per-tick host tallies.
pub(crate) fn begin_tick() {
    COUNTERS.with(|c| {
        c.ticks.set(c.ticks.get() + 1);
        c.tick_active_hosts.set(0);
        c.tick_visible_hosts.set(0);
        c.tick_offscreen_hosts.set(0);
    });
}

/// Records how many live hosts one tick visited.
pub(crate) fn add_live_visits(count: usize) {
    COUNTERS.with(|c| c.live_visits.set(c.live_visits.get() + count as u64));
}

/// Raises the peak live host count if `count` is higher.
pub(crate) fn record_peak_live_hosts(count: usize) {
    COUNTERS.with(|c| c.peak_live_hosts.set(c.peak_live_hosts.get().max(count)));
}

/// Stores the last tick's host tallies and counts the tick when it stayed active.
pub(crate) fn finish_tick(active: bool) {
    COUNTERS.with(|c| {
        c.last_tick_active_hosts.set(c.tick_active_hosts.get());
        c.last_tick_visible_hosts.set(c.tick_visible_hosts.get());
        c.last_tick_offscreen_hosts
            .set(c.tick_offscreen_hosts.get());
        if active {
            c.active_ticks.set(c.active_ticks.get() + 1);
        }
    });
}

/// Records one `getBoundingClientRect()` read.
pub(crate) fn record_rect_read() {
    COUNTERS.with(|c| c.rect_reads.set(c.rect_reads.get() + 1));
}

/// Records one computed-style or offset-box read.
pub(crate) fn record_style_or_box_read() {
    COUNTERS.with(|c| c.style_or_box_reads.set(c.style_or_box_reads.get() + 1));
}

/// Records one body step and whether it came from the throttle cache.
pub(crate) fn record_body_step(throttled: bool) {
    COUNTERS.with(|c| {
        c.body_steps.set(c.body_steps.get() + 1);
        if throttled {
            c.body_steps_throttled.set(c.body_steps_throttled.get() + 1);
        } else {
            c.body_steps_computed.set(c.body_steps_computed.get() + 1);
        }
    });
}

/// Records a main outline path change and its path attribute write.
pub(crate) fn record_path_change() {
    COUNTERS.with(|c| {
        c.path_changes.set(c.path_changes.get() + 1);
        c.path_attr_writes.set(c.path_attr_writes.get() + 1);
    });
}

/// Records one auxiliary DOM write.
pub(crate) fn record_aux_write() {
    COUNTERS.with(|c| c.aux_writes.set(c.aux_writes.get() + 1));
}

/// Records one transform write attempt.
pub(crate) fn record_transform_attempt() {
    COUNTERS.with(|c| {
        c.transform_write_attempts
            .set(c.transform_write_attempts.get() + 1)
    });
}

/// Records a transform write that changed the inline value.
pub(crate) fn record_transform_write() {
    COUNTERS.with(|c| c.transform_writes.set(c.transform_writes.get() + 1));
}

/// Records one layout-affecting or repaint DOM write.
pub(crate) fn record_layout_write() {
    COUNTERS.with(|c| {
        c.layout_or_repaint_writes
            .set(c.layout_or_repaint_writes.get() + 1)
    });
}

/// Records one full host rebuild.
pub(crate) fn record_host_rebuild() {
    COUNTERS.with(|c| c.host_rebuilds.set(c.host_rebuilds.get() + 1));
}

/// Records one in-place host repaint.
pub(crate) fn record_host_in_place_repaint() {
    COUNTERS.with(|c| {
        c.host_in_place_repaints
            .set(c.host_in_place_repaints.get() + 1)
    });
}

/// Records one drawn host frame and whether it was active and in view.
pub(crate) fn record_host_frame(active: bool, in_view: bool) {
    COUNTERS.with(|c| {
        if active {
            c.active_host_frames.set(c.active_host_frames.get() + 1);
            c.tick_active_hosts.set(c.tick_active_hosts.get() + 1);
        }
        if in_view {
            c.visible_host_frames.set(c.visible_host_frames.get() + 1);
            c.tick_visible_hosts.set(c.tick_visible_hosts.get() + 1);
        } else {
            c.offscreen_host_frames
                .set(c.offscreen_host_frames.get() + 1);
            c.tick_offscreen_hosts.set(c.tick_offscreen_hosts.get() + 1);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counters_accumulate_and_reset() {
        reset();
        begin_tick();
        add_live_visits(2);
        record_peak_live_hosts(2);
        record_host_frame(true, true);
        record_host_frame(false, false);
        finish_tick(true);

        record_rect_read();
        record_rect_read();
        record_style_or_box_read();
        record_body_step(false);
        record_body_step(true);
        record_path_change();
        record_aux_write();
        record_transform_attempt();
        record_transform_attempt();
        record_transform_write();
        record_layout_write();
        record_host_rebuild();
        record_host_in_place_repaint();

        let stats = snapshot();
        assert_eq!(stats.ticks, 1);
        assert_eq!(stats.active_ticks, 1);
        assert_eq!(stats.live_visits, 2);
        assert_eq!(stats.rect_reads, 2);
        assert_eq!(stats.style_or_box_reads, 1);
        assert_eq!(stats.body_steps, 2);
        assert_eq!(stats.body_steps_computed, 1);
        assert_eq!(stats.body_steps_throttled, 1);
        assert_eq!(stats.path_changes, 1);
        assert_eq!(stats.path_attr_writes, 1);
        assert_eq!(stats.aux_writes, 1);
        assert_eq!(stats.transform_write_attempts, 2);
        assert_eq!(stats.transform_writes, 1);
        assert_eq!(stats.layout_or_repaint_writes, 1);
        assert_eq!(stats.host_rebuilds, 1);
        assert_eq!(stats.host_in_place_repaints, 1);
        assert_eq!(stats.active_host_frames, 1);
        assert_eq!(stats.visible_host_frames, 1);
        assert_eq!(stats.offscreen_host_frames, 1);
        assert_eq!(stats.last_tick_active_hosts, 1);
        assert_eq!(stats.last_tick_visible_hosts, 1);
        assert_eq!(stats.last_tick_offscreen_hosts, 1);
        assert_eq!(stats.peak_live_hosts, 2);

        reset();
        assert_eq!(snapshot(), MorphMetricsSnapshot::default());
    }

    #[test]
    fn snapshot_json_has_every_field_with_its_value() {
        reset();
        begin_tick();
        add_live_visits(3);
        record_peak_live_hosts(3);
        record_host_frame(true, true);
        finish_tick(true);
        for _ in 0..4 {
            record_rect_read();
        }
        for _ in 0..5 {
            record_style_or_box_read();
        }
        for _ in 0..6 {
            record_body_step(false);
        }
        for _ in 0..7 {
            record_body_step(true);
        }
        for _ in 0..8 {
            record_path_change();
        }
        for _ in 0..9 {
            record_aux_write();
        }
        for _ in 0..10 {
            record_transform_attempt();
        }
        for _ in 0..11 {
            record_transform_write();
        }
        for _ in 0..12 {
            record_layout_write();
        }
        for _ in 0..13 {
            record_host_rebuild();
        }
        for _ in 0..14 {
            record_host_in_place_repaint();
        }

        let stats = snapshot();
        let json = snapshot_json();
        let value: serde_json::Value = serde_json::from_str(&json).expect("valid json");
        let object = value.as_object().expect("json object");
        assert_eq!(object.len(), 25);

        let number = |key: &str| value[key].as_u64();
        assert_eq!(number("ticks"), Some(stats.ticks));
        assert_eq!(number("active_ticks"), Some(stats.active_ticks));
        assert_eq!(number("live_visits"), Some(stats.live_visits));
        assert_eq!(number("rect_reads"), Some(stats.rect_reads));
        assert_eq!(number("style_or_box_reads"), Some(stats.style_or_box_reads));
        assert_eq!(number("body_steps"), Some(stats.body_steps));
        assert_eq!(
            number("body_steps_computed"),
            Some(stats.body_steps_computed)
        );
        assert_eq!(
            number("body_steps_throttled"),
            Some(stats.body_steps_throttled)
        );
        assert_eq!(number("path_changes"), Some(stats.path_changes));
        assert_eq!(number("path_attr_writes"), Some(stats.path_attr_writes));
        assert_eq!(number("aux_writes"), Some(stats.aux_writes));
        assert_eq!(
            number("transform_write_attempts"),
            Some(stats.transform_write_attempts)
        );
        assert_eq!(number("transform_writes"), Some(stats.transform_writes));
        assert_eq!(
            number("layout_or_repaint_writes"),
            Some(stats.layout_or_repaint_writes)
        );
        assert_eq!(number("host_rebuilds"), Some(stats.host_rebuilds));
        assert_eq!(
            number("host_in_place_repaints"),
            Some(stats.host_in_place_repaints)
        );
        assert_eq!(number("active_host_frames"), Some(stats.active_host_frames));
        assert_eq!(
            number("visible_host_frames"),
            Some(stats.visible_host_frames)
        );
        assert_eq!(
            number("offscreen_host_frames"),
            Some(stats.offscreen_host_frames)
        );
        assert_eq!(number("mounted_hosts"), Some(stats.mounted_hosts as u64));
        assert_eq!(number("live_hosts"), Some(stats.live_hosts as u64));
        assert_eq!(
            number("last_tick_active_hosts"),
            Some(stats.last_tick_active_hosts as u64)
        );
        assert_eq!(
            number("last_tick_visible_hosts"),
            Some(stats.last_tick_visible_hosts as u64)
        );
        assert_eq!(
            number("last_tick_offscreen_hosts"),
            Some(stats.last_tick_offscreen_hosts as u64)
        );
        assert_eq!(
            number("peak_live_hosts"),
            Some(stats.peak_live_hosts as u64)
        );
    }
}
