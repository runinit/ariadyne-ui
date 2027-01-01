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
    /// Document layout epoch changes from structural moves or scroll height changes.
    pub document_layout_invalidations: u64,
    /// Structural mutation deliveries limited to one or more isolated subtrees.
    pub scoped_layout_invalidations: u64,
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
    /// Highest number of hosts requesting another frame in a single tick since reset.
    pub peak_active_hosts: usize,
    /// Cumulative microseconds spent collecting live hosts on WASM.
    pub collect_hosts_us: u64,
    /// Cumulative microseconds spent checking live host connectivity on WASM.
    pub connectivity_us: u64,
    /// Cumulative microseconds spent selecting hosts for repaint, excluding repaint itself on WASM.
    pub repaint_filter_us: u64,
    /// Cumulative microseconds spent measuring host geometry on WASM.
    pub measure_us: u64,
    /// Cumulative microseconds spent drawing hosts, including active path serialization on WASM.
    pub draw_us: u64,
    /// Cumulative microseconds spent serializing paths for active bodies on WASM.
    pub active_path_us: u64,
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
    document_layout_invalidations: Cell<u64>,
    scoped_layout_invalidations: Cell<u64>,
    host_rebuilds: Cell<u64>,
    host_in_place_repaints: Cell<u64>,
    active_host_frames: Cell<u64>,
    visible_host_frames: Cell<u64>,
    offscreen_host_frames: Cell<u64>,
    last_tick_active_hosts: Cell<usize>,
    last_tick_visible_hosts: Cell<usize>,
    last_tick_offscreen_hosts: Cell<usize>,
    peak_live_hosts: Cell<usize>,
    peak_active_hosts: Cell<usize>,
    collect_hosts_ms: Cell<f64>,
    connectivity_ms: Cell<f64>,
    repaint_filter_ms: Cell<f64>,
    measure_ms: Cell<f64>,
    draw_ms: Cell<f64>,
    active_path_ms: Cell<f64>,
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
            document_layout_invalidations: Cell::new(0),
            scoped_layout_invalidations: Cell::new(0),
            host_rebuilds: Cell::new(0),
            host_in_place_repaints: Cell::new(0),
            active_host_frames: Cell::new(0),
            visible_host_frames: Cell::new(0),
            offscreen_host_frames: Cell::new(0),
            last_tick_active_hosts: Cell::new(0),
            last_tick_visible_hosts: Cell::new(0),
            last_tick_offscreen_hosts: Cell::new(0),
            peak_live_hosts: Cell::new(0),
            peak_active_hosts: Cell::new(0),
            collect_hosts_ms: Cell::new(0.0),
            connectivity_ms: Cell::new(0.0),
            repaint_filter_ms: Cell::new(0.0),
            measure_ms: Cell::new(0.0),
            draw_ms: Cell::new(0.0),
            active_path_ms: Cell::new(0.0),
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
        document_layout_invalidations: c.document_layout_invalidations.get(),
        scoped_layout_invalidations: c.scoped_layout_invalidations.get(),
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
        peak_active_hosts: c.peak_active_hosts.get(),
        collect_hosts_us: (c.collect_hosts_ms.get() * 1000.0).round() as u64,
        connectivity_us: (c.connectivity_ms.get() * 1000.0).round() as u64,
        repaint_filter_us: (c.repaint_filter_ms.get() * 1000.0).round() as u64,
        measure_us: (c.measure_ms.get() * 1000.0).round() as u64,
        draw_us: (c.draw_ms.get() * 1000.0).round() as u64,
        active_path_us: (c.active_path_ms.get() * 1000.0).round() as u64,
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
        c.document_layout_invalidations.set(0);
        c.scoped_layout_invalidations.set(0);
        c.host_rebuilds.set(0);
        c.host_in_place_repaints.set(0);
        c.active_host_frames.set(0);
        c.visible_host_frames.set(0);
        c.offscreen_host_frames.set(0);
        c.last_tick_active_hosts.set(0);
        c.last_tick_visible_hosts.set(0);
        c.last_tick_offscreen_hosts.set(0);
        c.peak_live_hosts.set(live_hosts);
        c.peak_active_hosts.set(0);
        c.collect_hosts_ms.set(0.0);
        c.connectivity_ms.set(0.0);
        c.repaint_filter_ms.set(0.0);
        c.measure_ms.set(0.0);
        c.draw_ms.set(0.0);
        c.active_path_ms.set(0.0);
        c.tick_active_hosts.set(0);
        c.tick_visible_hosts.set(0);
        c.tick_offscreen_hosts.set(0);
    });
}

/// The current snapshot encoded as a JSON object with one key per snapshot field.
pub fn snapshot_json() -> String {
    let s = snapshot();
    format!(
        "{{\"ticks\":{},\"active_ticks\":{},\"live_visits\":{},\"rect_reads\":{},\"style_or_box_reads\":{},\"body_steps\":{},\"body_steps_computed\":{},\"body_steps_throttled\":{},\"path_changes\":{},\"path_attr_writes\":{},\"aux_writes\":{},\"transform_write_attempts\":{},\"transform_writes\":{},\"layout_or_repaint_writes\":{},\"document_layout_invalidations\":{},\"scoped_layout_invalidations\":{},\"host_rebuilds\":{},\"host_in_place_repaints\":{},\"active_host_frames\":{},\"visible_host_frames\":{},\"offscreen_host_frames\":{},\"mounted_hosts\":{},\"live_hosts\":{},\"last_tick_active_hosts\":{},\"last_tick_visible_hosts\":{},\"last_tick_offscreen_hosts\":{},\"peak_live_hosts\":{},\"peak_active_hosts\":{},\"collect_hosts_us\":{},\"connectivity_us\":{},\"repaint_filter_us\":{},\"measure_us\":{},\"draw_us\":{},\"active_path_us\":{}}}",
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
        s.document_layout_invalidations,
        s.scoped_layout_invalidations,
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
        s.peak_live_hosts,
        s.peak_active_hosts,
        s.collect_hosts_us,
        s.connectivity_us,
        s.repaint_filter_us,
        s.measure_us,
        s.draw_us,
        s.active_path_us
    )
}

/// Marks the start of one engine tick, resetting the per-tick host tallies.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn begin_tick() {
    COUNTERS.with(|c| {
        c.ticks.set(c.ticks.get() + 1);
        c.tick_active_hosts.set(0);
        c.tick_visible_hosts.set(0);
        c.tick_offscreen_hosts.set(0);
    });
}

/// Records how many live hosts one tick visited.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn add_live_visits(count: usize) {
    COUNTERS.with(|c| c.live_visits.set(c.live_visits.get() + count as u64));
}

/// Raises the peak live host count if `count` is higher.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn record_peak_live_hosts(count: usize) {
    COUNTERS.with(|c| c.peak_live_hosts.set(c.peak_live_hosts.get().max(count)));
}

/// Stores the last tick's host tallies and counts the tick when it stayed active.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn finish_tick(active: bool) {
    COUNTERS.with(|c| {
        c.last_tick_active_hosts.set(c.tick_active_hosts.get());
        c.peak_active_hosts
            .set(c.peak_active_hosts.get().max(c.tick_active_hosts.get()));
        c.last_tick_visible_hosts.set(c.tick_visible_hosts.get());
        c.last_tick_offscreen_hosts
            .set(c.tick_offscreen_hosts.get());
        if active {
            c.active_ticks.set(c.active_ticks.get() + 1);
        }
    });
}

/// Add stage durations in milliseconds, rounding only when taking a snapshot.
#[cfg(any(target_arch = "wasm32", test))]
#[doc(hidden)]
#[allow(missing_docs)]
pub fn record_stages(collect: f64, connectivity: f64, filter: f64, measure: f64, draw: f64) {
    COUNTERS.with(|c| {
        c.collect_hosts_ms.set(c.collect_hosts_ms.get() + collect);
        c.connectivity_ms
            .set(c.connectivity_ms.get() + connectivity);
        c.repaint_filter_ms.set(c.repaint_filter_ms.get() + filter);
        c.measure_ms.set(c.measure_ms.get() + measure);
        c.draw_ms.set(c.draw_ms.get() + draw);
    });
}

/// Adds the time in milliseconds spent serializing an active outline.
#[cfg(any(target_arch = "wasm32", test))]
#[doc(hidden)]
#[allow(missing_docs)]
pub fn record_active_path(ms: f64) {
    COUNTERS.with(|c| c.active_path_ms.set(c.active_path_ms.get() + ms));
}

/// Records one `getBoundingClientRect()` read.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn record_rect_read() {
    COUNTERS.with(|c| c.rect_reads.set(c.rect_reads.get() + 1));
}

/// Records one computed-style or offset-box read.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn record_style_or_box_read() {
    COUNTERS.with(|c| c.style_or_box_reads.set(c.style_or_box_reads.get() + 1));
}

/// Records one body step and whether it came from the throttle cache.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn record_body_step(throttled: bool) {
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
#[doc(hidden)]
#[allow(missing_docs)]
pub fn record_path_change() {
    COUNTERS.with(|c| {
        c.path_changes.set(c.path_changes.get() + 1);
        c.path_attr_writes.set(c.path_attr_writes.get() + 1);
    });
}

/// Records one auxiliary DOM write.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn record_aux_write() {
    COUNTERS.with(|c| c.aux_writes.set(c.aux_writes.get() + 1));
}

/// Records one transform write attempt.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn record_transform_attempt() {
    COUNTERS.with(|c| {
        c.transform_write_attempts
            .set(c.transform_write_attempts.get() + 1)
    });
}

/// Records a transform write that changed the inline value.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn record_transform_write() {
    COUNTERS.with(|c| c.transform_writes.set(c.transform_writes.get() + 1));
}

/// Records one layout-affecting or repaint DOM write.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn record_layout_write() {
    COUNTERS.with(|c| {
        c.layout_or_repaint_writes
            .set(c.layout_or_repaint_writes.get() + 1)
    });
}

/// Records one advance of the document layout epoch.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn record_document_layout_invalidation() {
    COUNTERS.with(|c| {
        c.document_layout_invalidations
            .set(c.document_layout_invalidations.get() + 1)
    });
}

/// Counts one isolated mutation delivery regardless of the number of containers or hosts.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn record_scoped_layout_invalidation() {
    COUNTERS.with(|c| {
        c.scoped_layout_invalidations
            .set(c.scoped_layout_invalidations.get() + 1)
    });
}

/// Records one full host rebuild.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn record_host_rebuild() {
    COUNTERS.with(|c| c.host_rebuilds.set(c.host_rebuilds.get() + 1));
}

/// Records one in-place host repaint.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn record_host_in_place_repaint() {
    COUNTERS.with(|c| {
        c.host_in_place_repaints
            .set(c.host_in_place_repaints.get() + 1)
    });
}

/// Records one drawn host frame and whether it was active and in view.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn record_host_frame(active: bool, in_view: bool) {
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
        record_document_layout_invalidation();
        record_scoped_layout_invalidation();
        record_scoped_layout_invalidation();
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
        assert_eq!(stats.document_layout_invalidations, 1);
        assert_eq!(stats.scoped_layout_invalidations, 2);
        assert_eq!(stats.host_rebuilds, 1);
        assert_eq!(stats.host_in_place_repaints, 1);
        assert_eq!(stats.active_host_frames, 1);
        assert_eq!(stats.visible_host_frames, 1);
        assert_eq!(stats.offscreen_host_frames, 1);
        assert_eq!(stats.last_tick_active_hosts, 1);
        assert_eq!(stats.last_tick_visible_hosts, 1);
        assert_eq!(stats.last_tick_offscreen_hosts, 1);
        assert_eq!(stats.peak_live_hosts, 2);
        assert_eq!(stats.peak_active_hosts, 1);

        begin_tick();
        record_host_frame(true, true);
        record_host_frame(true, false);
        finish_tick(true);
        begin_tick();
        finish_tick(false);
        assert_eq!(snapshot().last_tick_active_hosts, 0);
        assert_eq!(snapshot().peak_active_hosts, 2);
        record_stages(1.0, 2.0, 3.0, 4.0, 5.0);
        record_active_path(0.5);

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
        for _ in 0..15 {
            record_document_layout_invalidation();
        }
        for _ in 0..16 {
            record_scoped_layout_invalidation();
        }

        for _ in 0..2 {
            record_stages(0.001, 0.002, 0.003, 0.004, 0.005);
            record_active_path(0.0005);
        }
        let stats = snapshot();
        let json = snapshot_json();
        let value: serde_json::Value = serde_json::from_str(&json).expect("valid json");
        let object = value.as_object().expect("json object");
        assert_eq!(object.len(), 34);

        let number = |key: &str| value[key].as_u64();
        assert_eq!(stats.peak_active_hosts, 1);
        assert_eq!(number("peak_active_hosts"), Some(1));
        assert_eq!(stats.collect_hosts_us, 2);
        assert_eq!(number("collect_hosts_us"), Some(2));
        assert_eq!(stats.connectivity_us, 4);
        assert_eq!(number("connectivity_us"), Some(4));
        assert_eq!(stats.repaint_filter_us, 6);
        assert_eq!(number("repaint_filter_us"), Some(6));
        assert_eq!(stats.measure_us, 8);
        assert_eq!(number("measure_us"), Some(8));
        assert_eq!(stats.draw_us, 10);
        assert_eq!(number("draw_us"), Some(10));
        assert_eq!(stats.active_path_us, 1);
        assert_eq!(number("active_path_us"), Some(1));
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
        assert_eq!(stats.document_layout_invalidations, 15);
        assert_eq!(number("document_layout_invalidations"), Some(15));
        assert_eq!(stats.scoped_layout_invalidations, 16);
        assert_eq!(number("scoped_layout_invalidations"), Some(16));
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
