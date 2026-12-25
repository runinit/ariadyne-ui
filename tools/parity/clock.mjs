/**
 * Runs in the page before anything else. Replaces its clock, timers and frames with ones that only
 * move when told, so both sides can be compared at the same instant of an animation. Observers and
 * framework tasks still run on real time.
 */
export function fakeClock() {
  const FRAME = 16;
  const realFrame = window.requestAnimationFrame.bind(window);
  const realTimeout = window.setTimeout.bind(window);
  let now = 100000;
  let id = 0;
  const timers = new Map();
  let frames = new Map();
  const started = new WeakMap();

  performance.now = () => now;
  Date.now = () => now;
  // Browsers cut delays to whole milliseconds.
  const whole = (delay) => Math.max(0, Math.trunc(delay));
  window.setTimeout = (run, delay = 0, ...args) => (timers.set(++id, { at: now + whole(delay), run, args }), id);
  window.setInterval = (run, delay = 0, ...args) => (timers.set(++id, { at: now + whole(delay), run, args, every: whole(delay) }), id);
  window.clearTimeout = window.clearInterval = (id) => void timers.delete(id);
  window.requestAnimationFrame = (run) => (frames.set(++id, run), id);
  window.cancelAnimationFrame = (id) => void frames.delete(id);

  // Every timer is its own task: Motion reads the clock once per task.
  async function runTimers(until) {
    for (;;) {
      const due = [...timers].filter(([, t]) => t.at <= until).sort((a, b) => a[1].at - b[1].at || a[0] - b[0])[0];
      if (!due) return;
      const [key, timer] = due;
      now = Math.max(now, timer.at);
      if (timer.every) timer.at += timer.every;
      else timers.delete(key);
      timer.run(...timer.args);
      // What a timer starts, starts with it, and not with the frame it is first seen in.
      for (const animation of document.getAnimations()) if (!started.has(animation)) started.set(animation, now);
      await null;
    }
  }

  /** One that appeared during a frame began with it, like anything scripted. */
  function moveAnimations(age) {
    for (const animation of document.getAnimations()) {
      if (!started.has(animation)) started.set(animation, now - age);
      const time = now - started.get(animation);
      if (time >= animation.effect.getComputedTiming().endTime) animation.finish();
      else {
        animation.pause();
        animation.currentTime = time;
      }
    }
  }

  // Pages in the background may get few real frames, so do not insist on one.
  const breathe = () => new Promise((done) => (realFrame(() => realTimeout(done, 0)), realTimeout(done, 12)));
  window.__advance = async (ms) => {
    await runTimers(now);
    await breathe();
    moveAnimations(0);
    for (let passed = 0; passed < ms; passed += FRAME) {
      const next = now + FRAME;
      await runTimers(next);
      now = next;
      const due = frames;
      frames = new Map();
      due.forEach((run) => run(now));
      await breathe();
      moveAnimations(FRAME);
    }
  };
}
