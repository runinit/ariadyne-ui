// Development-only shell. Keep each renderer's dimensions identical in solo
// and combined runs, including the docs host's own preview and gallery.
import {
  dispatchCheckedClick,
  getMainEmbedFrame,
  inspectCheckedTarget,
  waitForDocsReady,
} from "./workloads/common.mjs";

export const viewport = { width: 2240, height: 1000 };

const assembly = '[data-slot="organism-assembly"]';
const replay = 'button[aria-label="Replay assembly"]';
const follow = '[data-slot="organism-composition"] button[aria-pressed]';
const variant = "#studio-variant";
const menu = '[data-slot="select-content"][data-state="open"]';
const item = `${menu} [data-slot="select-item"]:not([data-disabled="true"])`;

const embed = (name, variant = "default") =>
  `/embed/?name=${name}&variant=${variant}&revision=0&compact=false`;

const examples = {
  assembly: ["/docs/organism-assembly", '[data-particle-count="144"] canvas[data-slot="assembly-particles"]'],
  composition: [embed("organism-composition", "profile"), '[data-slot="organism-composition"][data-settled="true"]'],
  chart: [embed("bar-chart"), '[data-slot="chart-container"] [data-slot="chart-mark"]'],
  shape: [embed("shape-scene"), '[data-slot="shape-scene"][data-renderer="webgl"] canvas'],
  shader: [embed("contour-field"), '[data-renderer="webgl"] canvas[data-slot="field-canvas"]'],
};

export async function mountFixture(page, origin, kind) {
  const names = kind === "combined" ? Object.keys(examples) : [kind];
  if (!Object.hasOwn(examples, names[0])) throw new Error(`Unknown D3 fixture: ${kind}`);
  const url = new URL(`/__perf/d3/${kind}`, origin).href;
  const body = `<!doctype html><meta name="viewport" content="width=device-width,initial-scale=1">
    <style>
      body { margin: 0; display: grid; grid-template: repeat(2, 500px) / 1280px repeat(2, 480px) }
      iframe { border: 0; width: 480px; height: 500px }
      iframe[name=assembly] { grid-row: span 2; width: 1280px; height: 1000px }
    </style>
    ${names.map(name => `<iframe name="${name}" src="${examples[name][0]}"></iframe>`).join("")}`;
  await page.route(url, route => route.fulfill({ contentType: "text/html", body }), { times: 1 });
  await page.goto(url);
  await Promise.all(names.map(async name => {
    const frame = page.frame({ name });
    const host = name === "assembly";
    await waitForDocsReady(frame, { expectMainEmbed: host, expectedReadyEmbeds: 1 });
    const scope = host ? await getMainEmbedFrame(frame) : frame;
    if (host) {
      await frame.locator(variant).waitFor({ state: "visible" });
      // The full docs example starts scattered. Establish a settled start so Replay
      // must make a real transition. Only the separate hero auto-assembles.
      await activate(page, scope, '[data-assembly-choice="profile"]', "pointer");
      await scope.locator(`${assembly}[data-phase="usable"]`).waitFor({ timeout: 6000 });
    }
    const surface = scope.locator(examples[name][1]).first();
    await surface.waitFor({ state: "visible", timeout: 20000 });
    // Include clipping by the original preview iframe and all its ancestors.
    await surface.evaluate(el => new Promise((resolve, reject) => {
      const observer = new IntersectionObserver(([entry]) => {
        if (entry.intersectionRatio > 0) {
          clearTimeout(timeout);
          observer.disconnect();
          resolve();
        }
      }, { threshold: [0, 0.001] });
      const timeout = setTimeout(() => {
        observer.disconnect();
        reject(new Error(`Clipped D3 surface: ${el.dataset.slot}`));
      }, 20000);
      observer.observe(el);
    }));
  }));
  await page.evaluate(() => {
    for (const frame of document.querySelectorAll("iframe")) {
      const r = frame.getBoundingClientRect();
      if (r.left < 0 || r.top < 0 || r.right > innerWidth || r.bottom > innerHeight) {
        throw new Error(`D3 viewport clips ${frame.name}`);
      }
    }
  });
}

async function activate(page, frame, selector, inputKind) {
  // The common helper checks the target and its immediate parent. Replay
  // lives one level deeper. Map that checked point through the host too.
  const nested = frame.parentFrame() !== page.mainFrame();
  if (!nested && inputKind !== "keyboard") {
    const result = await dispatchCheckedClick(page, frame, { selector, inputKind, scrollIfNeeded: false });
    if (!result.clicked) throw new Error(result.reason);
    return;
  }
  const target = await inspectCheckedTarget(page, frame, { selector });
  if (!target.actionable) throw new Error(`${selector}: ${target.failureReason}`);
  let point = target.centerInHost;
  if (nested) {
    point = await frame.parentFrame().evaluate(({ x, y }) => {
      const host = window.frameElement;
      const r = host.getBoundingClientRect();
      x += r.left + host.clientLeft;
      y += r.top + host.clientTop;
      if (parent.document.elementFromPoint(x, y) !== host) throw new Error("Replay host occluded");
      return { x, y };
    }, point);
  }
  if (inputKind === "keyboard") {
    await frame.evaluate(sel => document.querySelector(sel).focus({ preventScroll: true }), selector);
    await page.keyboard.press("Enter");
  } else if (inputKind === "touch") {
    await page.touchscreen.tap(point.x, point.y);
  } else {
    await page.mouse.click(point.x, point.y);
  }
}

export async function exercise(page, { inputKind = "pointer", gather = false } = {}) {
  if (!["pointer", "touch", "keyboard"].includes(inputKind)) throw new Error("Unknown input kind");
  const host = page.frame({ name: "assembly" });
  const main = await getMainEmbedFrame(host);
  const composition = page.frame({ name: "composition" });
  await main.locator(`${assembly}[data-phase="usable"]`).waitFor();
  // Keep capture, focus and Event Timing separate. Missing ET samples stay missing.
  await host.evaluate(() => {
    const log = window.__d3Menu = { inputs: [], events: [], focus: [] };
    for (const type of ["pointerdown", "keydown"]) document.addEventListener(type, event => {
      if (event.target.closest("#studio-variant") && (event.type !== "keydown" || event.key === "Enter")) {
        log.inputs.push({ type, start: event.timeStamp, capture: performance.now() });
        performance.mark("d3-variant-" + log.inputs.length);
      }
    }, true);
    document.addEventListener("focusin", event => {
      if (event.target.closest('[data-slot="select-content"]')) log.focus.push(performance.now());
    }, true);
    new PerformanceObserver(list => {
      for (const event of list.getEntries()) {
        if (["pointerdown", "keydown", "click"].includes(event.name)) log.events.push(event.toJSON());
      }
    }).observe({ type: "event", durationThreshold: 16 });
  });
  const scroll = () => main.evaluate(() =>
    [top, parent, window, top.frames.composition].flatMap(w => [w.scrollX, w.scrollY]).join(","));
  const before = await scroll();
  const pressed = await composition.locator(follow).first().getAttribute("aria-pressed");
  await activate(page, main, replay, inputKind);
  await main.locator(`${assembly}[data-phase="scattered"]`).waitFor({ timeout: 3000 });
  if (gather) await main.locator(`${assembly}[data-phase="assembling"]`).waitFor({ timeout: 4000 });
  await activate(page, composition, follow, inputKind);
  await composition.waitForFunction(({ follow, pressed }) =>
    document.querySelector(follow)?.getAttribute("aria-pressed") === (pressed === "true" ? "false" : "true"),
  { follow, pressed });

  const phases = [];
  for (const opening of ["first open", "immediate reopen"]) {
    await activate(page, host, variant, inputKind);
    await host.waitForFunction(({ menu, item }) => {
      const overlay = document.querySelector(menu);
      const option = document.querySelector(item);
      if (!overlay || !option) return false;
      const r = overlay.getBoundingClientRect();
      const o = option.getBoundingClientRect();
      return r.left >= -2 && r.top >= -2 && r.right <= innerWidth + 2 && r.bottom <= innerHeight + 2 &&
        option.contains(document.elementFromPoint(o.left + o.width / 2, o.top + o.height / 2)) &&
        (overlay.contains(document.activeElement) || overlay.querySelector('[data-highlighted], [aria-selected="true"]') !== null);
    }, { menu, item }, { timeout: 4000 });
    const option = await inspectCheckedTarget(page, host, { selector: item });
    if (!option.actionable) throw new Error(`${opening}: ${option.failureReason}`);
    const phase = await main.locator(assembly).getAttribute("data-phase");
    phases.push(phase);
    if (phase !== (gather ? "assembling" : "scattered")) throw new Error(`${opening} missed Replay phase: ${phase}`);
    await page.keyboard.press("Escape");
    await host.waitForFunction(({ menu, variant }) =>
      !document.querySelector(menu) && document.activeElement === document.querySelector(variant) &&
      parent.document.activeElement === window.frameElement, { menu, variant }, { timeout: 4000 });
    if (await scroll() !== before) throw new Error(`Scroll changed during ${opening}`);
  }
  return phases;
}
