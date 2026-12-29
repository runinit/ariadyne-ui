// What to do to a specimen before comparing it. Every component is always compared at rest;
// list its other states here. `run` gets a Playwright page and must act the same on both sides.
//
// `at` turns on motion: the page's clock is faked and held before `run`, then the page is compared
// at each listed millisecond, a multiple of 16. `advance` moves it on during `run`. Without it the page has reduced motion and is compared once, settled.

const click = (selector) => (page) => page.click(selector);

export default {
  accordion: [
    { name: "opened", run: click('#acc-faq-two [data-slot="accordion-trigger"]') },
    { name: "collapsed", run: click('#acc-default-one [data-slot="accordion-trigger"]') },
    { name: "second-card", run: click('#acc-default-two [data-slot="accordion-trigger"]') },
    { name: "multiple", run: async (page) => { await page.click('#acc-multi-one [data-slot="accordion-trigger"]'); await page.click('#acc-multi-two [data-slot="accordion-trigger"]'); } },
    { name: "chapters", run: click('#acc-chapters-one [data-slot="accordion-trigger"]') },
    { name: "editorial", run: click('#acc-editorial-one [data-slot="accordion-trigger"]') },
    { name: "keyboard", run: async (page) => { await page.focus('#acc-faq-one [data-slot="accordion-trigger"]'); await page.keyboard.press("ArrowDown"); await page.keyboard.press("Space"); } },
    { name: "disabled", run: (page) => page.click('#acc-default-disabled [data-slot="accordion-trigger"]', { force: true }) },
    { name: "opening", at: [64, 160, 400], run: click('#acc-default-two [data-slot="accordion-trigger"]') },
    { name: "closing", at: [64, 160, 400], run: click('#acc-default-one [data-slot="accordion-trigger"]') },
  ],
  "accordion-gallery": [
    { name: "select-second", run: click(".v-accordion-gallery__panel:nth-child(2) button") },
    { name: "vertical", run: click("#gallery-vertical") },
    {
      name: "keyboard",
      run: async (page) => {
        await page.focus(".v-accordion-gallery__panel:first-child button");
        await page.keyboard.press("ArrowLeft");
      },
    },
    {
      name: "selecting",
      at: [64, 160, 480],
      run: (page) => page.evaluate(() => document.querySelector(".v-accordion-gallery__panel:nth-child(2) button")?.click()),
    },
  ],
  "action-dock": [
    { name: "select-files", run: click('button[aria-label="Files"]') },
    { name: "select-inbox", run: click('button[aria-label="Inbox"]') },
    {
      name: "keyboard",
      run: async (page) => {
        await page.focus('button[aria-label="Files"]');
        await page.keyboard.press("Enter");
      },
    },
    { name: "scatter", run: click("#toggle-assembled") },
    {
      name: "scatter-moving",
      at: [64, 200, 600],
      run: (page) => page.evaluate(() => document.querySelector("#toggle-assembled")?.click()),
    },
  ],
  "activity-feed": [
    { name: "ledger", run: click("#look-ledger") },
    { name: "bursts", run: click("#look-bursts") },
    {
      name: "burst-closed",
      run: async (page) => {
        await page.click("#look-bursts");
        await page.click("summary.v-activity-feed__card-head");
      },
    },
    { name: "show-more", run: click('[data-slot="activity-feed"] footer button') },
    { name: "prepend", run: click("#btn-prepend") },
    {
      name: "prepend-ledger",
      run: async (page) => {
        await page.click("#look-ledger");
        await page.click("#btn-prepend");
      },
    },
    {
      name: "prepend-bursts",
      run: async (page) => {
        await page.click("#look-bursts");
        await page.click("#btn-prepend");
      },
    },
    {
      name: "remove",
      run: async (page) => {
        await page.click('[data-slot="activity-feed"] footer button');
        await page.click("#undo-brief");
      },
    },
    { name: "empty", run: click("#btn-clear") },
    {
      name: "keyboard",
      run: async (page) => {
        await page.focus('[data-slot="activity-feed"] footer button');
        await page.keyboard.press("Enter");
      },
    },
  ],
  adjuster: [
    { name: "open", run: click("#editor header button") },
    { name: "compact", run: click("#toggle-preview") },
    { name: "off", run: click('#selection [role="switch"]') },
    { name: "jelly", run: click("#selection .v-motion-controls__characters button:nth-child(3)") },
    { name: "replay", run: click("#selection .v-motion-controls__preview button") },
    {
      name: "travelling",
      at: [64, 160, 400],
      run: (page) => page.evaluate(() => document.querySelector("#selection .v-motion-controls__preview button").click()),
    },
    {
      name: "export",
      run: async (page) => {
        await page.click("#editor header button");
        await page.click('#editor [data-part="actions"] button:first-child');
      },
    },
    {
      name: "speed",
      run: async (page) => {
        await page.focus('#selection [aria-label="Motion speed"]');
        await page.keyboard.press("ArrowRight");
      },
    },
    {
      name: "spinner",
      run: async (page) => {
        await page.click("#editor header button");
        await page.selectOption("#editor fieldset:nth-of-type(2) select", { value: "jelly" });
        await page.selectOption("#editor fieldset:nth-of-type(4) select", "spinner");
      },
    },
    {
      name: "invalid-profile",
      run: async (page) => {
        await page.click("#editor header button");
        await page.fill("#editor textarea", "{}");
        await page.click('#editor [data-part="actions"] button:nth-child(2)');
      },
    },
  ],
  "agent-chat": [
    { name: "permission-allowed", run: (page) => page.getByRole("button", { name: "Allow once" }).click() },
    { name: "permission-denied", run: (page) => page.getByRole("button", { name: "Deny" }).click() },
    { name: "options", run: click("#ac-mode-options") },
    {
      name: "options-selected",
      run: async (page) => {
        await page.click("#ac-mode-options");
        await page.getByText("A short brief").click();
      },
    },
    { name: "running", run: click("#ac-mode-running") },
    { name: "error", run: click("#ac-mode-error") },
    { name: "attached", run: click("#ac-attach-toggle") },
  ],
  "agent-state": [
    { name: "thinking", run: click("#agent-btn-thinking") },
    { name: "working", run: click("#agent-btn-working") },
    { name: "needs-input", run: click("#agent-btn-needs-input") },
    { name: "complete", run: click("#agent-btn-complete") },
    { name: "error", run: click("#agent-btn-error") },
    { name: "working-motion", at: [64, 480, 1200], run: click("#agent-btn-working") },
  ],
  alert: [
    { name: "dismiss", run: click("#dismiss-btn") },
    { name: "restore", run: async (page) => { await page.click("#dismiss-btn"); await page.click("#restore-btn"); } },
    { name: "focus-action", run: (page) => page.focus("#banner-action") },
    { name: "keyboard", run: async (page) => { await page.focus("#dismiss-btn"); await page.keyboard.press("Enter"); } },
  ],
  "alert-dialog": [
    { name: "open", run: click("#open") },
    { name: "open-close-btn", run: click("#open-close-btn") },
    { name: "outside-click-stays-open", run: async (page) => { await page.click("#open"); await page.mouse.click(4, 4); } },
    { name: "escape-close", run: async (page) => { await page.click("#open"); await page.keyboard.press("Escape"); } },
    { name: "cancel-close", run: async (page) => { await page.click("#open"); await page.click('[data-slot="alert-dialog-cancel"]'); } },
    { name: "action-close", run: async (page) => { await page.click("#open"); await page.click('[data-slot="alert-dialog-action"]'); } },
    { name: "opening", at: [64, 160, 480], run: click("#open-close-btn") },
  ],
  "ambient-background": [
    { name: "running", at: [160, 640], run: async (page) => { await page.waitForSelector('[data-slot="ambient-background"][data-motion="running"]'); } },
    { name: "paused", at: [160], run: click("#ambient-pause") },
    { name: "resume", at: [160], run: async (page) => {
      await page.focus("#ambient-pause");
      await page.keyboard.press("Space");
      await page.keyboard.press("Enter");
    } },
  ],
  "animated-icon": [
    { name: "hover", at: [64, 160, 480], run: (page) => page.hover("#preset-pulse") },
    { name: "replay", at: [64, 160, 480], run: click("#preset-auto") },
    { name: "chevron-toggle", run: click("#chev-toggle") },
    { name: "chevron-moving", at: [64, 160, 480], run: click("#chev-toggle") },
  ],
  "animated-number": [
    { name: "updated", run: click("#update") },
    { name: "updating", at: [64, 160, 480], run: click("#update") },
    { name: "keyboard", run: async (page) => { await page.focus("#update"); await page.keyboard.press("Enter"); } },
  ],
  appearance: [
    { name: "menu-open", run: click(".menu-default") },
    { name: "menu-opening", at: [64, 160, 400], run: (page) => page.evaluate(() => document.querySelector(".menu-default").click()) },
    {
      name: "palette-tide",
      run: async (page) => {
        await page.click('#appearance-controls [data-slot="select-trigger"]');
        await page.click('[role="option"]:has-text("Tide")');
      },
    },
    {
      name: "contrast-keyboard",
      run: async (page) => {
        await page.focus('#appearance-controls [role="slider"]');
        await page.keyboard.press("ArrowRight");
        await page.keyboard.press("ArrowRight");
      },
    },
    {
      name: "reset",
      run: async (page) => {
        await page.focus('#appearance-controls [role="slider"]');
        await page.keyboard.press("Home");
        await page.click('#appearance-controls button:has-text("Reset appearance")');
      },
    },
  ],
  "area-chart": [
    ...["step", "stacked"].map((name) => ({
      name, run: (page) => page.selectOption("#area-mode", name),
    })),
    ...["Next week", "All zero", "Missing observations", "Empty dataset"].map((label) => ({
      name: label.toLowerCase().replaceAll(" ", "-"),
      run: async (page) => {
        await page.click(".v-chart-control [role=combobox]");
        await page.getByRole("option", { name: label, exact: true }).click();
      },
    })),
    { name: "hidden-series", run: click(".v-chart-legend button") },
    { name: "values", run: click(".v-chart-frame__footer button") },
    { name: "inspect", run: (page) => page.press(".v-chart-svg", "ArrowRight") },
  ],
  "article-headings": [
    { name: "focus", run: (page) => page.keyboard.press("Tab") },
    { name: "paused", run: click("#headings-pause") },
    { name: "decode", at: [16, 192, 480, 880], run: (page) => page.evaluate(() => document.querySelector("#headings-replay").click()) },
  ],
  "aspect-ratio": [
    { name: "square", run: click("#ratio-toggle") },
    { name: "keyboard", run: async (page) => { await page.focus("#ratio-toggle"); await page.keyboard.press("Enter"); } },
    { name: "hover", at: [64, 160], run: (page) => page.hover("#frame-ratio") },
    { name: "hover-default", at: [64, 160], run: (page) => page.hover("#variant-default") },
  ],
  "assembly-part": [
    { name: "reshape", run: click("#reshape-btn") },
    {
      name: "press-after-reshape",
      run: async (page) => {
        await page.click("#reshape-btn");
        await page.click("#native-btn");
      },
    },
    { name: "exit", run: click("#exit-btn") },
    {
      name: "keyboard",
      run: async (page) => {
        await page.focus("#reshape-btn");
        await page.keyboard.press("Enter");
      },
    },
    { name: "reshaping", at: [64, 160, 480], run: (page) => page.evaluate(() => document.querySelector("#reshape-btn")?.click()) },
  ],
  attachment: [
    { name: "hover-row", run: (page) => page.hover("#attach-main") },
    { name: "hover-action", run: (page) => page.hover("#attach-download") },
    { name: "focus-action", run: (page) => page.focus("#attach-download") },
    { name: "download", run: click("#attach-download") },
    { name: "remove", run: click("#attach-remove") },
    {
      name: "restore",
      run: async (page) => {
        await page.click("#attach-remove");
        await page.click("#attach-restore");
      },
    },
    {
      name: "keyboard",
      run: async (page) => {
        await page.focus("#attach-preview");
        await page.keyboard.press("Enter");
      },
    },
  ],
  avatar: [
    { name: "initials", run: click("#toggle-initials") },
    { name: "broken", run: click("#trigger-broken") },
    { name: "cycle-art", run: click("#avatar-edit") },
    { name: "edit-disabled", run: click("#toggle-edit-disabled") },
    { name: "focus-edit", run: (page) => page.focus("#avatar-edit") },
    { name: "hover-hex", run: (page) => page.hover("#hex-group [data-slot=\"avatar-hex\"]") },
  ],
  badge: [{ name: "hover", at: [80], run: (page) => page.hover("#stamp") }],
  "bar-chart": [
    ...[
      ["Chart mode", "Stacked"], ["Chart mode", "Horizontal"],
      ["Appearance", "Brief"], ["Appearance", "Ledger"],
      ["Sample data", "Next week"], ["Sample data", "All zero"],
      ["Sample data", "Missing observations"], ["Sample data", "Empty dataset"],
    ].map(([control, label]) => ({
      name: label.toLowerCase().replaceAll(" ", "-"),
      run: async (page) => {
        await page.getByRole("combobox", { name: control, exact: true }).click();
        await page.getByRole("option", { name: label, exact: true }).click();
      },
    })),
    { name: "values", run: click(".v-chart-frame__footer button") },
    { name: "hidden-series", run: click(".v-chart-legend button") },
    {
      name: "inspect",
      run: async (page) => {
        await page.focus(".v-chart-svg");
        await page.keyboard.press("ArrowRight");
      },
    },
  ],
  "bento-builder": [
    {
      name: "interlock",
      run: async (page) => {
        await page.getByRole("button", { name: "Interlock", exact: true }).click();
      },
    },
    {
      name: "reshaped",
      run: async (page) => {
        await page.getByRole("button", { name: "Interlock", exact: true }).click();
        await page.getByRole("button", { name: "Reshape edges", exact: true }).click();
      },
    },
    {
      name: "template",
      run: async (page) => {
        await page.getByRole("button", { name: "Dashboard", exact: true }).click();
      },
    },
    {
      name: "resize-feedback",
      run: async (page) => {
        const handle = page.getByRole("button", { name: "Resize right seam", exact: true });
        await handle.focus();
        await handle.press("ArrowRight");
        await handle.press("ArrowRight");
      },
    },
    {
      name: "resize-details",
      run: async (page) => {
        await page.locator(".v-bento-builder__resize summary").click();
      },
    },
    {
      name: "swapped",
      run: async (page) => {
        await page.getByLabel("Swap with", { exact: true }).selectOption("b");
        await page.getByRole("button", { name: "Swap tiles", exact: true }).click();
        await page.evaluate(() => window.scrollTo(0, 0));
      },
    },
  ],
  "bento-grid": [
    { name: "interlock", run: click("#mode-interlock") },
    {
      name: "reshape",
      run: async (page) => {
        await page.click("#mode-interlock");
        await page.click("#reshape-seed");
      },
    },
    {
      name: "regroup",
      run: async (page) => {
        await page.click("#mode-interlock");
        await page.click("#mode-regroup");
      },
    },
    { name: "custom", run: click("#toggle-custom") },
    { name: "invalid", run: click("#toggle-invalid") },
    {
      name: "keyboard",
      run: async (page) => {
        await page.focus("#mode-interlock");
        await page.keyboard.press("Enter");
        await page.focus("#reshape-seed");
        await page.keyboard.press("Space");
      },
    },
    {
      name: "reshape-moving",
      at: [64, 160, 400],
      run: async (page, advance) => {
        await page.evaluate(() => document.getElementById("mode-interlock")?.click());
        await advance(64);
        await page.evaluate(() => document.getElementById("reshape-seed")?.click());
      },
    },
  ],
  breadcrumb: [
    { name: "hover", run: (page) => page.hover("#home-link") },
    { name: "focus", run: (page) => page.focus("#home-link") },
    { name: "focus-back", run: (page) => page.focus("#back") },
  ],
  bubble: [
    { name: "react", run: click("#bubble-reaction") },
    {
      name: "react-keyboard",
      run: async (page) => {
        await page.focus("#bubble-reaction");
        await page.keyboard.press("Space");
      },
    },
    { name: "hide-typing", run: click("#typing-toggle") },
    {
      name: "show-typing",
      run: async (page) => {
        await page.click("#typing-toggle");
        await page.click("#typing-toggle");
      },
    },
    { name: "typing-motion", at: [64, 320, 640], run: async () => {} },
  ],
  button: [
    { name: "hover", run: (page) => page.hover(".v-btn.-accent") },
    { name: "focus", run: (page) => page.focus(".v-btn.-secondary") },
    { name: "keyboard", run: async (page) => { await page.focus("#action"); await page.keyboard.press("Enter"); await page.keyboard.press("Space"); } },
    { name: "submit", run: click("#submit") },
    { name: "blocked", run: async (page) => { await page.click("#busy"); await page.click("#action", { force: true }); } },
    { name: "restyled", run: async (page) => { await page.click("#plain"); await page.click("#action"); } },
    { name: "loading", at: [0, 64, 160, 800], run: click("#busy") },
    { name: "press", at: [64, 160], run: async (page) => { await page.hover("#action"); await page.mouse.down(); } },
    { name: "released", at: [16, 48, 96, 320], run: click("#submit") },
    { name: "keyed", at: [96, 320], run: async (page) => { await page.focus("#submit"); await page.keyboard.press("Enter"); } },
    { name: "restyled-moving", at: [80, 800], run: async (page) => { await page.click("#plain"); await page.click("#action"); } },
  ],
  "button-group": [
    { name: "select", run: click("#range-month") },
    {
      name: "keyboard",
      run: async (page) => {
        await page.focus("#range-day");
        await page.keyboard.press("Enter");
        await page.focus("#view-calendar");
        await page.keyboard.press("Space");
      },
    },
    { name: "hover", run: (page) => page.hover("#range-day") },
    { name: "glide", at: [64, 180], run: click("#range-month") },
  ],
  "buy-me-coffee": [
    { name: "hover", run: (page) => page.hover("#primary") },
    { name: "focus", run: (page) => page.focus("#primary") },
  ],
  calendar: [
    { name: "select-day", run: click('#cal-main [data-date="2026-09-18"]') },
    { name: "next-month", run: click('#cal-main [data-slot="calendar-next"]') },
    { name: "multiple", run: click("#mode-multiple") },
    { name: "range-mode", run: click("#mode-range") },
    {
      name: "keyboard",
      run: async (page) => {
        await page.focus('#cal-main [data-date="2026-09-12"]');
        await page.keyboard.press("ArrowRight");
        await page.keyboard.press("ArrowDown");
        await page.keyboard.press("End");
      },
    },
    { name: "selecting", at: [400], run: click('#cal-main [data-date="2026-09-18"]') },
  ],
  card: [
    { name: "hover-depth", at: [64, 160], run: (page) => page.hover("#depth-card", { position: { x: 40, y: 24 } }) },
    { name: "focus-depth", at: [64, 160], run: (page) => page.focus("#depth-action") },
  ],
  "caret-swap": [
    { name: "size-lg", run: click("#caret-size-lg") },
    { name: "memory-variant", run: click("#caret-variant") },
    { name: "paused", run: click("#caret-pause") },
    { name: "playing", at: [64, 1408, 2048, 3200, 4400], run: click("#caret-replay") },
  ],
  carousel: [
    { name: "next", run: click('#carousel-scroll [data-slot="carousel-next"]') },
    { name: "dot", run: click('#carousel-scroll [aria-label="Tile 3"]') },
    {
      name: "keyboard",
      run: async (page) => {
        await page.focus('#carousel-scroll [data-slot="carousel-content"]');
        await page.keyboard.press("ArrowRight");
        await page.keyboard.press("End");
        await page.keyboard.press("Home");
        await page.waitForTimeout(160);
      },
    },
  ],
  chart: [
    { name: "values", run: click(".v-chart-frame__footer button") },
    { name: "hidden-series", run: click(".v-chart-legend button") },
    { name: "pointer", run: (page) => page.hover(".v-chart-svg", { position: { x: 50, y: 100 } }) },
    ...["ArrowRight", "End", "Escape"].map((key) => ({
      name: `inspect-${key.toLowerCase()}`,
      run: async (page) => {
        await page.focus(".v-chart-svg");
        await page.keyboard.press(key);
      },
    })),
    ...["Brief", "Ledger", "Empty", "Compact"].map((label) => ({
      name: label.toLowerCase(),
      run: async (page) => {
        await page.click(".v-chart-control [role=combobox]");
        await page.getByRole("option", { name: label, exact: true }).click();
      },
    })),
  ],
  "chart-tooltip": [
    { name: "summary", run: click("#ct-pres-summary") },
    { name: "ranked", run: click("#ct-pres-ranked") },
    { name: "afternoon", run: click("#ct-pt-afternoon") },
    { name: "evening", run: click("#ct-pt-evening") },
    { name: "empty", run: click("#ct-pt-empty") },
    { name: "hidden", run: click("#ct-pt-none") },
    {
      name: "keyboard-escape",
      run: async (page) => {
        await page.focus("#ct-pt-morning");
        await page.keyboard.press("Escape");
      },
    },
  ],
  checkbox: [
    { name: "focus", run: (page) => page.focus("#toggle") },
    { name: "checked", run: click("#toggle") },
    { name: "keyboard", run: async (page) => { await page.focus("#toggle"); await page.keyboard.press("Space"); } },
    { name: "checking", at: [64, 320], run: click("#toggle") },
  ],
  "click-spark": [
    { name: "click", run: click('[data-slot="click-spark"] button') },
  ],
  "code-block": [
    { name: "viewport-focus", run: (page) => page.focus('#source [data-slot="scroll-area-viewport"]') },
    { name: "copy-focus", run: (page) => page.focus("#copy") },
    ...["copying", "copied", "error"].map((name) => ({
      name,
      run: async (page) => {
        await page.evaluate((state) => {
          Object.defineProperty(navigator, "clipboard", {
            configurable: true,
            value: { writeText: () => state === "copying" ? new Promise(() => {}) : Promise.reject(new Error("Denied")) },
          });
          document.execCommand = (command) => command === "copy" && state === "copied";
          document.querySelector("#copy").click();
        }, name);
        await page.waitForSelector(`#copy + [data-copy-state="${name}"]`, { state: "attached" });
      },
    })),
  ],
  collapsible: [
    { name: "opened", run: click("#default-trigger") },
    { name: "closed", run: async (page) => { await page.click("#default-trigger"); await page.click("#default-trigger"); } },
    { name: "keyboard", run: async (page) => { await page.focus("#default-trigger"); await page.keyboard.press("Enter"); await page.keyboard.press("Space"); } },
    { name: "disabled", run: (page) => page.click("#disabled-trigger", { force: true }) },
    { name: "opening", at: [64, 160, 400], run: click("#default-trigger") },
    { name: "closing", at: [64, 160, 400], run: click("#open-trigger") },
  ],
  combobox: [
    { name: "open", run: click('#combo-main [data-slot="combobox-input"]') },
    {
      name: "filter",
      run: async (page) => {
        await page.click('#combo-main [data-slot="combobox-input"]');
        await page.fill('#combo-main [data-slot="combobox-input"]', "idea");
      },
    },
    {
      name: "empty",
      run: async (page) => {
        await page.click('#combo-main [data-slot="combobox-input"]');
        await page.fill('#combo-main [data-slot="combobox-input"]', "zzzz");
      },
    },
    {
      name: "keyboard",
      run: async (page) => {
        await page.click('#combo-main [data-slot="combobox-input"]');
        await page.keyboard.press("ArrowDown");
        await page.keyboard.press("ArrowDown");
      },
    },
    {
      name: "select-enter",
      run: async (page) => {
        await page.click('#combo-main [data-slot="combobox-input"]');
        await page.keyboard.press("ArrowDown");
        await page.keyboard.press("Enter");
      },
    },
    {
      name: "escape",
      run: async (page) => {
        await page.click('#combo-main [data-slot="combobox-input"]');
        await page.keyboard.press("Escape");
      },
    },
    {
      name: "grouped",
      run: async (page) => {
        await page.click('#combo-grouped [data-slot="combobox-input"]');
        await page.fill('#combo-grouped [data-slot="combobox-input"]', "");
      },
    },
    {
      name: "opening",
      at: [64, 160, 400],
      run: click('#combo-main [data-slot="combobox-input"]'),
    },
  ],
  command: [
    { name: "focus", run: (page) => page.focus('#cmd-main [data-slot="command-input"]') },
    {
      name: "filter-single-group",
      run: async (page) => {
        await page.fill('#cmd-main [data-slot="command-input"]', "Reading");
      },
    },
    {
      name: "empty",
      run: async (page) => {
        await page.fill('#cmd-main [data-slot="command-input"]', "zzzz");
      },
    },
    {
      name: "keyboard",
      run: async (page) => {
        await page.focus('#cmd-main [data-slot="command-input"]');
        await page.keyboard.press("ArrowDown");
        await page.keyboard.press("ArrowDown");
        await page.keyboard.press("End");
        await page.keyboard.press("Home");
      },
    },
    {
      name: "select-enter",
      run: async (page) => {
        await page.focus('#cmd-main [data-slot="command-input"]');
        await page.keyboard.press("ArrowDown");
        await page.keyboard.press("Enter");
      },
    },
    {
      name: "dialog-open",
      run: click("#open-palette"),
    },
    {
      name: "filtering",
      at: [240],
      run: async (page) => {
        await page.fill('#cmd-main [data-slot="command-input"]', "Read");
      },
    },
  ],
  "compact-dashboard": [
    { name: "toggle-task", run: click('[data-assembly-part="task-1"]') },
    { name: "reset", run: click('[data-assembly-part="secondary"]') },
  ],
  "context-menu": [
    { name: "open", run: async (page) => { await page.click("#ctx-trigger", { button: "right", position: { x: 80, y: 40 } }); } },
    { name: "submenu", run: async (page) => { await page.click("#ctx-trigger", { button: "right", position: { x: 80, y: 40 } }); await page.click("#ctx-sub-trigger"); } },
    { name: "keyboard", run: async (page) => { await page.click("#ctx-trigger", { button: "right", position: { x: 80, y: 40 } }); await page.keyboard.press("ArrowDown"); await page.keyboard.press("ArrowDown"); } },
    { name: "escape-close", run: async (page) => { await page.click("#ctx-trigger", { button: "right", position: { x: 80, y: 40 } }); await page.keyboard.press("Escape"); } },
    { name: "outside-click-close", run: async (page) => { await page.click("#ctx-trigger", { button: "right", position: { x: 80, y: 40 } }); await page.mouse.click(4, 4); } },
    { name: "opening", at: [64, 160, 480], run: async (page) => { await page.click("#ctx-trigger", { button: "right", position: { x: 80, y: 40 } }); } },
  ],
  "contour-field": [
    { name: "warm", run: (page) => page.getByRole("radio", { name: "Warm" }).click() },
    { name: "balanced", run: (page) => page.getByRole("radio", { name: "Balanced" }).click() },
    { name: "paused", run: (page) => page.getByRole("button", { name: "Pause field" }).click() },
    { name: "playing", at: [240], run: () => {} },
  ],
  "contours-background": [
    { name: "add-note", run: (page) => page.getByRole("button", { name: "Add a note" }).click() },
  ],
  "conversation-panel": [
    { name: "typing", run: async (page) => { await page.fill('[aria-label="Your message"]', "Looks calm and crisp."); } },
    {
      name: "send",
      run: async (page) => {
        await page.fill('[aria-label="Your message"]', "Looks calm and crisp.");
        await page.click('[aria-label="Send message"]');
      },
    },
    {
      name: "send-enter",
      run: async (page) => {
        await page.focus('[aria-label="Your message"]');
        await page.fill('[aria-label="Your message"]', "Sent with Enter.");
        await page.keyboard.press("Enter");
      },
    },
    { name: "clear", run: click('[aria-label="Clear conversation"]') },
  ],
  "data-table": [
    { name: "filter-ready", run: (page) => page.getByRole("button", { name: "Ready 3", exact: true }).click() },
    { name: "filter-empty", run: (page) => page.getByRole("button", { name: "Empty 0", exact: true }).click() },
    {
      name: "clear-filters",
      run: async (page) => {
        await page.getByRole("button", { name: "Empty 0", exact: true }).click();
        await page.getByRole("button", { name: "Clear filters", exact: true }).click();
      },
    },
    { name: "sort-words-asc", run: (page) => page.getByRole("button", { name: "Sort Words ascending", exact: true }).click() },
    {
      name: "sort-words-desc",
      run: async (page) => {
        await page.getByRole("button", { name: "Sort Words ascending", exact: true }).click();
        await page.getByRole("button", { name: "Sort Words descending", exact: true }).click();
      },
    },
    { name: "page-2", run: (page) => page.getByRole("button", { name: "Next", exact: true }).click() },
    { name: "row-click", run: click('#data-table-demo tr[data-row-id="01"] td:first-child') },
    {
      name: "row-nested-action",
      run: (page) => page.getByRole("button", { name: "Pin Morning notes", exact: true }).click(),
    },
    { name: "row-focus", run: (page) => page.focus('#data-table-demo tr[data-row-id="01"]') },
    {
      name: "filter-moving",
      at: [64, 160, 480],
      run: (page) => page.getByRole("button", { name: "Ready 3", exact: true }).click(),
    },
  ],
  "date-picker": [
    { name: "open-single", run: click("#trigger-single") },
    { name: "open-range", run: click("#trigger-range") },
    { name: "open-multiple", run: click("#trigger-multiple") },
    {
      name: "select-single",
      run: async (page) => {
        await page.click("#trigger-empty");
        await page.click('[data-slot="date-picker-content"] [data-slot="calendar-day"][data-date="2026-09-18"]');
      },
    },
    {
      name: "escape-close",
      run: async (page) => {
        await page.click("#trigger-single");
        await page.keyboard.press("Escape");
      },
    },
    {
      name: "opening",
      at: [64, 160, 480],
      run: (page) => page.evaluate(() => document.querySelector("#trigger-single")?.click()),
    },
  ],
  "depth-background": [
    { name: "still", run: click("#depth-toggle") },
  ],
  dialog: [
    { name: "open-default", run: click("#open-default") },
    { name: "open-confirmation", run: click("#open-confirmation") },
    { name: "open-editor", run: async (page) => { await page.click("#open-editor"); await page.mouse.move(0, 0); } },
    { name: "open-exhibit", run: async (page) => { await page.click("#open-exhibit"); await page.mouse.move(0, 0); } },
    { name: "escape-close", run: async (page) => { await page.click("#open-confirmation"); await page.keyboard.press("Escape"); } },
    { name: "backdrop-close", run: async (page) => { await page.click("#open-confirmation"); await page.mouse.click(10, 10); } },
    { name: "close-button", run: async (page) => { await page.click("#open-confirmation"); await page.click(".v-dialog__close"); } },
    { name: "opening", at: [64, 160, 480], run: click("#open-confirmation") },
  ],
  direction: [
    { name: "toggle-ltr", run: click("#dir-toggle") },
    { name: "toggle-rtl", run: async (page) => { await page.click("#dir-toggle"); await page.click("#dir-toggle"); } },
    { name: "focus-toggle", run: (page) => page.focus("#dir-toggle") },
    { name: "keyboard", run: async (page) => { await page.focus("#dir-toggle"); await page.keyboard.press("Enter"); } },
  ],
  "dither-dissolve": [
    { name: "active", run: click("#dither-toggle") },
    {
      name: "dissolving",
      at: [160, 608, 1200],
      run: (page) => page.evaluate(() => document.querySelector("#dither-toggle")?.click()),
    },
  ],
  "dither-sculpture": [
    { name: "halftone", run: (page) => page.selectOption("#dither-pattern", "halftone") },
    { name: "diffusion", run: (page) => page.selectOption("#dither-pattern", "diffusion") },
    { name: "stipple", run: (page) => page.selectOption("#dither-pattern", "stipple") },
    { name: "invalid", run: click("#dither-invalid") },
  ],
  dock: [
    { name: "select", run: click("#dock-glass button[data-dock-index='1']") },
    {
      name: "keyboard",
      run: async (page) => {
        await page.focus("#dock-glass button[data-dock-index='0']");
        await page.keyboard.press("ArrowRight");
        await page.keyboard.press("ArrowRight");
        await page.keyboard.press("End");
        await page.keyboard.press("Home");
      },
    },
    {
      name: "rail-keyboard",
      run: async (page) => {
        await page.focus("#dock-rail button[data-dock-index='0']");
        await page.keyboard.press("ArrowDown");
        await page.keyboard.press("ArrowDown");
      },
    },
    {
      name: "hover-proximity",
      at: [64, 240],
      run: (page) => page.hover("#dock-glass button[data-dock-index='1']"),
    },
    {
      name: "focus-magnification",
      at: [64, 240],
      run: (page) => page.focus("#dock-glass button[data-dock-index='1']"),
    },
  ],
  "dots-background": [
    { name: "add-note", run: (page) => page.getByRole("button", { name: "Add a note" }).click() },
  ],
  drawer: [
    { name: "open-default", run: click("#open-default") },
    { name: "open-close-btn", run: async (page) => { await page.click("#open-close-btn"); await page.mouse.move(0, 0); } },
    { name: "escape-close", run: async (page) => { await page.click("#open-default"); await page.keyboard.press("Escape"); } },
    { name: "backdrop-close", run: async (page) => { await page.click("#open-default"); await page.mouse.click(10, 10); } },
    { name: "close-button", run: async (page) => { await page.click("#open-close-btn"); await page.click('[data-slot="drawer-close"][aria-label="Close"]'); } },
    { name: "opening", at: [64, 160, 480], run: click("#open-close-btn") },
  ],
  "dropdown-menu": [
    { name: "open", run: click("#open") },
    { name: "highlight", run: async (page) => { await page.click("#open"); await page.keyboard.press("ArrowDown"); } },
    { name: "submenu-open", run: async (page) => { await page.click("#open"); await page.click("#sub-share"); } },
    { name: "checkbox-toggle", run: async (page) => { await page.click("#open"); await page.click("#chk-pin"); } },
    { name: "radio-select", run: async (page) => { await page.click("#open"); await page.click("#radio-compact"); } },
    { name: "escape-close", run: async (page) => { await page.click("#open"); await page.keyboard.press("Escape"); } },
    { name: "outside-click-close", run: async (page) => { await page.click("#open"); await page.mouse.click(4, 4); } },
    { name: "edge-collision", run: click("#open-edge") },
    { name: "opening", at: [64, 160, 480], run: click("#open") },
  ],
  dropzone: [
    { name: "hover", run: (page) => page.hover("#default") },
    { name: "focus", run: (page) => page.focus("#default") },
    {
      name: "drag-over",
      run: (page) =>
        page.evaluate(() => {
          document
            .querySelector("#default")
            ?.dispatchEvent(new DragEvent("dragenter", { bubbles: true, cancelable: true }));
        }),
    },
    {
      name: "file-selected",
      run: (page) =>
        page.setInputFiles("#filtered input[type=file]", [
          { name: "notes.txt", mimeType: "text/plain", buffer: Buffer.from("Hello cojeev") },
        ]),
    },
    {
      name: "file-rejected",
      run: (page) =>
        page.setInputFiles("#filtered input[type=file]", [
          { name: "archive.zip", mimeType: "application/zip", buffer: Buffer.from("not allowed") },
        ]),
    },
  ],
  "elastic-mesh": [
    { name: "paused", run: click('button:has-text("Pause effect")') },
  ],
  "falling-text": [
    { name: "paused", run: click("#ft-pause") },
    { name: "size-sm", run: click("#ft-size-sm") },
    { name: "size-lg", run: click("#ft-size-lg") },
    { name: "gentle", run: click("#ft-gravity") },
    {
      name: "replay",
      run: async (page) => {
        await page.click("#ft-pause");
        await page.click("#ft-replay");
      },
    },
    { name: "falling", at: [64, 240, 640], run: click("#ft-replay") },
  ],
  field: [
    { name: "focus", run: (page) => page.focus("#project") },
    { name: "label-click", run: click("#project-label") },
  ],
  "float-layer": [
    { name: "keyboard", run: async (page) => {
      await page.focus("#float-control");
      await page.keyboard.press("Enter");
      await page.waitForSelector('#float-control[aria-pressed="true"]');
    } },
    { name: "drift", at: [640], run: async () => {} },
  ],
  flow: [
    { name: "travel", at: [48, 160, 240, 400, 1200], run: (page) => page.evaluate(() => document.querySelectorAll("[data-group] button:last-of-type").forEach((b) => b.click())) },
    { name: "preview", at: [80, 400], run: (page) => page.hover("[data-group=glide] button:nth-of-type(2)") },
  ],
  "flow-sculpture": [
    { name: "invalid", run: click("#flow-invalid") },
    { name: "seed", run: (page) => page.selectOption("#flow-form", "seed") },
  ],
  "focus-session": [
    { name: "duration-15", run: click("#dur-15") },
    { name: "duration-25", run: click("#dur-25") },
    {
      name: "started",
      at: [1200],
      run: async (page) => {
        await page.click('[data-assembly-part="primary"]');
        await page.mouse.move(0, 0);
      },
    },
    {
      name: "paused",
      run: async (page) => {
        await page.click('[data-assembly-part="primary"]');
        await page.click('[data-assembly-part="primary"]');
      },
    },
    {
      name: "reset",
      run: async (page) => {
        await page.click('[data-assembly-part="primary"]');
        await page.click('[data-assembly-part="secondary"]');
      },
    },
    {
      name: "keyboard",
      at: [1200],
      run: async (page) => {
        await page.focus('[data-assembly-part="primary"]');
        await page.keyboard.press("Enter");
      },
    },
  ],
  "folds-background": [
    { name: "add-note", run: (page) => page.getByRole("button", { name: "Add a note" }).click() },
  ],
  "ghost-cursor": [
    { name: "paused", run: click('button:has-text("Pause effect")') },
  ],
  "glass-sculpture": [
    { name: "invalid", run: click("#glass-invalid") },
    { name: "petals", run: (page) => page.selectOption("#glass-studio", "petals") },
    { name: "tiles", run: (page) => page.selectOption("#glass-studio", "tiles") },
  ],
  "glyph-sculpture": [
    { name: "seed", run: (page) => page.selectOption("#glyph-form", "seed") },
    { name: "digits", run: (page) => page.selectOption("#glyph-set", "digits") },
    { name: "no-edges", run: click("#glyph-edges") },
    { name: "invalid", run: click("#glyph-invalid") },
    { name: "playing", at: [240], run: (page) => page.evaluate(() => document.querySelector("#glyph-pause").click()) },
  ],
  "grain-dissolve": [
    { name: "active", run: click("#grain-toggle") },
    {
      name: "dissolving",
      at: [160, 656, 1312],
      run: (page) => page.evaluate(() => document.querySelector("#grain-toggle")?.click()),
    },
  ],
  "grid-background": [
    { name: "add-note", run: (page) => page.getByRole("button", { name: "Add a note" }).click() },
  ],
  "guided-pointer": [
    { name: "hand", run: click("#hand") },
    { name: "held", run: async (page) => { await page.click("#next"); await page.click("#next"); } },
    { name: "keyboard", run: async (page) => { await page.focus("#next"); await page.keyboard.press("Enter"); } },
    {
      name: "arrival", at: [160, 480, 752, 912, 1248],
      run: (page) => page.evaluate(() => document.querySelector("#next").click()),
    },
    {
      name: "redirect", at: [80, 320, 704],
      run: async (page, advance) => {
        await page.evaluate(() => document.querySelector("#next").click());
        await advance(192);
        await page.evaluate(() => document.querySelector("#next").click());
      },
    },
    {
      name: "replay", at: [320, 752, 912, 1248],
      run: async (page, advance) => {
        await page.evaluate(() => document.querySelector("#next").click());
        await advance(1280);
        await page.evaluate(() => document.querySelector("#replay").click());
      },
    },
  ],
  "hero-button": [
    { name: "hover", at: [64, 180, 650], run: (page) => page.hover("#hero-main") },
    { name: "focus", run: (page) => page.focus("#hero-main") },
    { name: "press", at: [64, 160], run: async (page) => { await page.hover("#hero-main"); await page.mouse.down(); } },
  ],
  "hover-card": [
    {
      name: "plain-open",
      run: async (page) => {
        await page.focus("#hc-plain");
        await page.waitForSelector('[data-slot="hover-card-content"]');
      },
    },
    {
      name: "identity-open",
      run: async (page) => {
        await page.focus("#hc-identity");
        await page.waitForSelector('[data-slot="hover-card-content"]');
      },
    },
    {
      name: "preview-open",
      run: async (page) => {
        await page.focus("#hc-preview");
        await page.waitForSelector('[data-slot="hover-card-content"]');
      },
    },
    {
      name: "media-open",
      run: async (page) => {
        await page.focus("#hc-media");
        await page.waitForSelector('[data-slot="hover-card-content"]');
      },
    },
    {
      name: "inline-open",
      run: async (page) => {
        await page.focus("#hc-inline");
        await page.waitForSelector('[data-slot="hover-card-content"]');
      },
    },
    {
      name: "edge-collision",
      run: async (page) => {
        await page.focus("#hc-edge");
        await page.waitForSelector('[data-slot="hover-card-content"]');
      },
    },
    {
      name: "escape-close",
      run: async (page) => {
        await page.focus("#hc-identity");
        await page.waitForSelector('[data-slot="hover-card-content"]');
        await page.keyboard.press("Escape");
        await page.waitForSelector('[data-slot="hover-card-content"]', { state: "hidden" });
      },
    },
    {
      name: "opening",
      at: [64, 160, 480],
      run: (page) => page.focus("#hc-instant"),
    },
    {
      name: "hover-delayed",
      at: [64, 960],
      run: async (page) => {
        const box = await page.locator("#hc-plain").boundingBox();
        if (box) await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
      },
    },
  ],
  icon: [
    { name: "focus", run: (page) => page.focus("#pink") },
    { name: "hover", at: [0, 96, 240, 400, 720], run: (page) => page.evaluate(() => document.querySelectorAll("[data-moves]").forEach((el) => el.dispatchEvent(new PointerEvent("pointerenter")))) },
    { name: "keyboard-press", at: [96, 320], run: async (page) => { await page.focus("#pink"); await page.keyboard.press("Enter"); } },
    { name: "leave", at: [160], run: async (page, advance) => { await page.hover("#pink"); await advance(160); await page.hover("#plain"); } },
    { name: "drawn", at: [96, 240, 560], run: click("#draw") },
    { name: "renamed", at: [96, 720], run: async (page) => { await page.hover("#swap"); await page.mouse.down(); await page.mouse.up(); } },
  ],
  "image-masking": [
    { name: "daisy", run: (page) => page.getByRole("button", { name: "daisy 12" }).click() },
    { name: "pebble", run: (page) => page.getByRole("button", { name: "pebble soft" }).click() },
  ],
  "image-trail": [
    { name: "paused", run: (page) => page.getByRole("button", { name: "Pause effect" }).click() },
  ],
  "infinite-spiral": [
    { name: "next", run: (page) => page.getByRole("button", { name: "Next image" }).click() },
    { name: "replace", run: (page) => page.getByRole("button", { name: "Replace images" }).click() },
  ],
  "ink-sculpture": [
    { name: "crosshatch", run: (page) => page.selectOption("#ink-treatment", "crosshatch") },
    { name: "contour", run: (page) => page.selectOption("#ink-treatment", "contour") },
    { name: "invalid", run: click("#ink-invalid") },
  ],
  input: [
    { name: "focus", run: (page) => page.focus("#default-input") },
    { name: "type", run: (page) => page.fill("#clear-control", "Updated search") },
    { name: "clear", run: click("#clear-btn") },
    { name: "disabled", run: (page) => page.click("#disabled-input", { force: true }) },
  ],
  "input-group": [
    { name: "focus", run: (page) => page.focus("#address-input") },
    { name: "type", run: (page) => page.fill("#address-input", "field-notes") },
  ],
  "input-otp": [
    { name: "focus", run: (page) => page.focus("#otp") },
    { name: "typing", run: async (page) => { await page.focus("#otp"); await page.keyboard.type("123", { delay: 40 }); } },
    { name: "backspace", run: async (page) => { await page.focus("#otp"); await page.keyboard.type("123", { delay: 40 }); await page.keyboard.press("Backspace"); } },
    { name: "complete", run: async (page) => { await page.focus("#otp"); await page.keyboard.type("123456", { delay: 40 }); } },
    { name: "disabled", run: (page) => page.click("#disabled", { force: true }) },
    { name: "moving", at: [64, 240], run: async (page, advance) => { await page.focus("#otp"); await advance(32); await page.keyboard.type("1"); } },
  ],
  "invite-card": [
    { name: "rsvp-yes", run: click('[data-assembly-part="primary"]') },
    { name: "rsvp-no", run: click('[data-assembly-part="secondary"]') },
    {
      name: "rsvp-toggle",
      run: async (page) => {
        await page.click('[data-assembly-part="primary"]');
        await page.click('[data-assembly-part="secondary"]');
      },
    },
    {
      name: "keyboard",
      run: async (page) => {
        await page.focus('[data-assembly-part="primary"]');
        await page.keyboard.press("Enter");
      },
    },
    { name: "scatter", run: click("#toggle-assembled") },
    {
      name: "scatter-moving",
      at: [64, 208, 608],
      run: (page) => page.evaluate(() => document.querySelector("#toggle-assembled")?.click()),
    },
  ],
  item: [
    { name: "select-second", run: click("#item-row-1") },
    { name: "select-second-settled", at: [520], run: click("#item-row-1") },
    { name: "hover", at: [80], run: (page) => page.hover("#item-row-1") },
    { name: "focus", run: (page) => page.focus("#item-row-0") },
    { name: "keep-detail", run: click("#item-detail-keep") },
    { name: "disabled", run: (page) => page.click("#item-row-2", { force: true }) },
    { name: "keyboard", run: async (page) => { await page.focus("#item-row-1"); await page.keyboard.press("Enter"); } },
  ],
  kbd: [
    { name: "hover", at: [80], run: (page) => page.hover("#kbd-cmd") },
  ],
  label: [{ name: "click", run: click("#lbl") }],
  "line-chart": [
    { name: "smooth", run: click("#lc-mode-smooth") },
    { name: "step", run: click("#lc-mode-step") },
    { name: "values", run: click(".v-chart-frame__footer button") },
    { name: "hidden-series", run: click(".v-chart-legend button") },
    { name: "pointer", run: (page) => page.hover(".v-chart-svg", { position: { x: 120, y: 120 } }) },
    ...["ArrowRight", "End", "Escape"].map((key) => ({
      name: `inspect-${key.toLowerCase()}`,
      run: async (page) => {
        await page.focus(".v-chart-svg");
        await page.keyboard.press(key);
      },
    })),
    ...["Next week", "All zero", "Missing observations", "Empty dataset"].map((label) => ({
      name: label.toLowerCase().replace(/\s+/g, "-"),
      run: async (page) => {
        await page.click(".v-chart-control [role=combobox]");
        await page.getByRole("option", { name: label, exact: true }).click();
      },
    })),
  ],
  "linear-modal": [
    { name: "variant-compact", run: click("#variant-compact") },
    { name: "variant-centered", run: click("#variant-centered") },
    { name: "open-card", run: click(".v-linear-modal__card") },
    {
      name: "open-compact",
      run: async (page) => {
        await page.click("#variant-compact");
        await page.click(".v-linear-modal__card");
      },
    },
    {
      name: "open-centered",
      run: async (page) => {
        await page.click("#variant-centered");
        await page.click(".v-linear-modal__card");
      },
    },
    {
      name: "keep-study",
      run: async (page) => {
        await page.click(".v-linear-modal__card");
        await page.click("#keep-study");
      },
    },
    {
      name: "escape-close",
      run: async (page) => {
        await page.click(".v-linear-modal__card");
        await page.keyboard.press("Escape");
      },
    },
    {
      name: "backdrop-close",
      run: async (page) => {
        await page.click(".v-linear-modal__card");
        await page.mouse.click(10, 10);
      },
    },
    {
      name: "close-button",
      run: async (page) => {
        await page.click(".v-linear-modal__card");
        await page.click(".v-linear-modal__close");
      },
    },
    { name: "opening", at: [64, 160, 480], run: click(".v-linear-modal__card") },
  ],
  "living-link": [
    { name: "focus", run: (page) => page.focus("#contour") },
    { name: "hover", at: [0, 96, 320], run: (page) => page.hover("#wash") },
  ],
  "magic-rings": [
    { name: "paused", run: click('button:has-text("Pause effect")') },
  ],
  marquee: [
    { name: "running", at: [160, 480], run: (page) => page.evaluate(() => {
      document.querySelector("#mq-cards button").click();
      document.querySelector("#mq-words button").click();
    }) },
    { name: "right", at: [160, 480], run: async (page) => {
      await page.selectOption("#mq-pace", "fast");
      await page.evaluate(() => {
        document.querySelector("#mq-direction").click();
        document.querySelector("#mq-cards button").click();
      });
    } },
    { name: "depth", at: [160, 480], run: (page) => page.evaluate(() => {
      document.querySelector("#mq-depth").click();
      document.querySelector("#mq-words button").click();
    }) },
  ],
  message: [
    { name: "me", run: click("#msg-toggle") },
    { name: "keyboard", run: async (page) => { await page.focus("#msg-toggle"); await page.keyboard.press("Enter"); } },
  ],
  "message-scroller": [
    {
      name: "scrolled-up",
      run: async (page) => {
        await page.evaluate(() => {
          const vp = document.querySelector("#ms-primary");
          if (vp) {
            vp.scrollTop = 0;
            vp.dispatchEvent(new Event("scroll"));
          }
        });
        await page.waitForTimeout(160);
      },
    },
    {
      name: "jumped",
      run: async (page) => {
        await page.evaluate(() => {
          const vp = document.querySelector("#ms-primary");
          if (vp) {
            vp.scrollTop = 0;
            vp.dispatchEvent(new Event("scroll"));
          }
        });
        await page.waitForSelector("#ms-jump:not([hidden])");
        await page.click("#ms-jump");
        await page.waitForTimeout(160);
      },
    },
    {
      name: "appended-attached",
      run: async (page) => {
        await page.click("#ms-add");
        await page.waitForTimeout(160);
      },
    },
    {
      name: "appended-detached",
      run: async (page) => {
        await page.evaluate(() => {
          const vp = document.querySelector("#ms-primary");
          if (vp) {
            vp.scrollTop = 0;
            vp.dispatchEvent(new Event("scroll"));
          }
        });
        await page.waitForSelector("#ms-jump:not([hidden])");
        await page.click("#ms-add");
        await page.waitForTimeout(160);
      },
    },
  ],
  menubar: [
    { name: "open-file", run: click("#trigger-file") },
    { name: "open-edit", run: click("#trigger-edit") },
    { name: "open-view", run: click("#trigger-view") },
    {
      name: "open-submenu",
      run: async (page) => {
        await page.click("#trigger-file");
        await page.click("#sub-share");
      },
    },
    {
      name: "switch-hover",
      run: async (page) => {
        await page.click("#trigger-file");
        await page.hover("#trigger-edit");
      },
    },
    {
      name: "keyboard-switch",
      run: async (page) => {
        await page.focus("#trigger-file");
        await page.keyboard.press("ArrowDown");
        await page.keyboard.press("ArrowRight");
      },
    },
    {
      name: "submenu-close",
      run: async (page) => {
        await page.click("#trigger-file");
        await page.click("#sub-share");
        await page.waitForSelector("#sub-share-content");
        await page.keyboard.press("ArrowRight");
        await page.keyboard.press("ArrowLeft");
      },
    },
    {
      name: "double-escape",
      run: async (page) => {
        await page.click("#trigger-file");
        await page.click("#sub-share");
        await page.keyboard.press("Escape");
        await page.keyboard.press("Escape");
      },
    },
    {
      name: "select-checkbox",
      run: async (page) => {
        await page.click("#trigger-view");
        await page.click("#item-sidebar");
      },
    },
    {
      name: "select-radio",
      run: async (page) => {
        await page.click("#trigger-view");
        await page.click("#radio-compact");
      },
    },
    { name: "opening", at: [64, 160, 480], run: click("#trigger-file") },
  ],
  "meta-balls": [
    { name: "paused", run: click('button:has-text("Pause effect")') },
  ],
  "milestone-path": [
    { name: "droplet", run: click("#mp-travel-droplet") },
    { name: "division", run: click("#mp-travel-division") },
    { name: "review", run: click("#mp-pres-review") },
    { name: "sequence", run: click("#mp-pres-sequence") },
    { name: "needs", run: click("#mp-fail") },
    {
      name: "retry",
      run: async (page) => {
        await page.click("#mp-fail");
        await page.click(".v-milestone-path__action");
      },
    },
    { name: "complete", run: click("#mp-complete") },
    {
      name: "finish",
      run: async (page) => {
        await page.click("#mp-complete");
        await page.click("#mp-complete");
      },
    },
    { name: "details", run: click(".v-milestone-path__details summary") },
    { name: "select", run: click('[data-milestone-id="m-0"] .v-milestone-path__select') },
    { name: "handoff-seed", at: [64, 160, 400], run: (page) => page.evaluate(() => document.querySelector("#mp-complete")?.click()) },
    { name: "recoil", at: [64, 160, 400], run: (page) => page.evaluate(() => document.querySelector("#mp-fail")?.click()) },
  ],
  "motion-drawer": [
    { name: "open-default", run: click("#drawer-default button") },
    { name: "open-floating", run: click("#drawer-floating button") },
    { name: "open-stack", run: click("#drawer-stack button") },
    {
      name: "stack-select-tab",
      run: async (page) => {
        await page.click("#drawer-stack button");
        await page.click('[role="tab"]:has-text("Shapes")');
      },
    },
    { name: "open-stack-legacy", run: click("#drawer-stack-legacy button") },
    { name: "open-bottom", run: click("#drawer-bottom button") },
    { name: "open-rtl-start", run: click("#drawer-rtl button") },
    {
      name: "escape-close",
      run: async (page) => {
        await page.click("#drawer-default button");
        await page.keyboard.press("Escape");
      },
    },
    {
      name: "backdrop-close",
      run: async (page) => {
        await page.click("#drawer-floating button");
        await page.mouse.click(10, 10);
      },
    },
    { name: "opening", at: [64, 160, 480], run: click("#drawer-plain button") },
  ],
  "multi-select": [
    { name: "open", run: click("#ms-main") },
    {
      name: "search",
      run: async (page) => {
        await page.click("#ms-main");
        await page.fill("#ms-main-search", "Res");
      },
    },
    {
      name: "toggle-option",
      run: async (page) => {
        await page.click("#ms-main");
        await page.click('label[for="ms-main-option-1"]');
      },
    },
    { name: "remove-token", run: click('[aria-label="Remove Writing"]') },
    { name: "checklist", run: click("#mode-checklist") },
    {
      name: "opening",
      at: [64, 160, 480],
      run: (page) => page.evaluate(() => document.querySelector("#ms-main")?.click()),
    },
  ],
  "native-select": [
    { name: "focus", run: (page) => page.focus("#basic") },
    { name: "change", run: (page) => page.selectOption("#basic", "a") },
  ],
  "navigation-menu": [
    { name: "open-collections", run: click("#trig-collections") },
    {
      name: "switch-resources",
      run: async (page) => {
        await page.click("#trig-collections");
        await page.hover("#trig-resources");
        await page.waitForSelector("#link-guides");
      },
    },
    {
      name: "select-link",
      run: async (page) => {
        await page.click("#dir-ideas");
      },
    },
    {
      name: "escape-close",
      run: async (page) => {
        await page.click("#trig-collections");
        await page.keyboard.press("Escape");
      },
    },
    { name: "open-compact", run: click("#trig-compact") },
    { name: "opening", at: [64, 160, 480], run: click("#trig-collections") },
  ],
  "number-input": [
    { name: "increment", run: click("#add-five") },
    {
      name: "decrement",
      run: click('[data-slot="number-input"]:has(#stepper) .v-number-input__decrease'),
    },
    { name: "focus", run: (page) => page.focus("#stepper") },
    {
      name: "keyboard",
      run: async (page) => {
        await page.focus("#stepper");
        await page.keyboard.press("ArrowUp");
        await page.waitForFunction(() => {
          const el = document.querySelector("#stepper");
          return el?.getAttribute("aria-valuenow") === "25" && el.value === "25";
        });
        await page.keyboard.press("ArrowDown");
        await page.waitForFunction(() => {
          const el = document.querySelector("#stepper");
          return el?.getAttribute("aria-valuenow") === "24.5" && el.value === "24.5";
        });
        await page.keyboard.press("Enter");
        await page.keyboard.press("Escape");
      },
    },
    {
      name: "scrub",
      run: async (page) => {
        const grip = page.locator('[data-slot="number-input"]:has(#scrub) .v-number-input__scrub');
        const box = await grip.boundingBox();
        if (!box) return;
        await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
        await page.mouse.down();
        await page.mouse.move(box.x + box.width / 2 + 32, box.y + box.height / 2, { steps: 4 });
        await page.mouse.up();
      },
    },
    { name: "rolling", at: [64, 240], run: click("#add-five") },
  ],
  "option-wheel": [
    { name: "next", run: click('#wheel [aria-label="Next option"]') },
    {
      name: "keyboard",
      run: async (page) => {
        await page.focus('#wheel [role="listbox"]');
        await page.keyboard.press("ArrowDown");
        await page.keyboard.press("End");
        await page.keyboard.press("Home");
      },
    },
    { name: "click-option", run: click('#wheel [role="option"][data-distance="1"]') },
    { name: "reel", run: click("#pres-reel") },
    { name: "compact", run: click("#pres-compact") },
    { name: "right", run: click("#side-right") },
    { name: "empty", run: click("#toggle-empty") },
    {
      name: "stepping",
      at: [64, 160, 400],
      run: (page) => page.evaluate(() => document.querySelector('#wheel [aria-label="Next option"]')?.click()),
    },
  ],
  "orbit-images": [
    { name: "paused", run: click('button:has-text("Pause orbit")') },
    { name: "reverse", run: click('button:has-text("Reverse direction")') },
    {
      name: "replace",
      run: async (page) => {
        await page.click('button:has-text("Pause orbit")');
        await page.click('button:has-text("Replace images")');
      },
    },
  ],
  "organism-assembly": [
    { name: "side-panel", run: click('[data-assembly-choice="side-panel"]') },
    { name: "dock", run: click('[data-assembly-choice="dock"]') },
    { name: "chat", run: click('[data-assembly-choice="chat"]') },
    { name: "focus", run: click('[data-assembly-choice="focus"]') },
    { name: "invite", run: click('[data-assembly-choice="invite"]') },
    {
      name: "keyboard",
      run: async (page) => {
        await page.focus('[data-assembly-choice="profile"]');
        await page.keyboard.press("ArrowRight");
        await page.keyboard.press("End");
        await page.keyboard.press("Home");
      },
    },
    {
      name: "scatter-rest",
      at: [0],
      run: async () => {},
    },
    {
      name: "assemble-moving",
      at: [64, 200, 600],
      run: (page) =>
        page.evaluate(() => document.querySelector(".v-organism-assembly__transport button")?.click()),
    },
    {
      name: "scatter-after-panel",
      at: [64, 200, 600],
      run: async (page, advance) => {
        await page.click('[data-assembly-choice="side-panel"]');
        await advance(2400);
        await page.evaluate(() => document.querySelector(".v-organism-assembly__transport button")?.click());
      },
    },
    {
      name: "replay-moving",
      at: [64, 200, 600],
      run: async (page, advance) => {
        await page.click('[data-assembly-choice="focus"]');
        await advance(2400);
        await page.evaluate(() => document.querySelector('[aria-label="Replay assembly"]')?.click());
      },
    },
  ],
  "organism-composition": [
    { name: "scatter", run: click("#toggle-assembled") },
    { name: "follow", run: click('[data-assembly-part="primary"]') },
    { name: "profile-composer", run: click('[data-assembly-part="secondary"]') },
    { name: "side-panel", run: click("#kind-side-panel") },
    { name: "dock", run: click("#kind-dock") },
    { name: "chat", run: click("#kind-chat") },
    { name: "focus", run: click("#kind-focus") },
    { name: "invite", run: click("#kind-invite") },
    { name: "dashboard", run: click("#kind-dashboard") },
    {
      name: "scatter-moving",
      at: [64, 200, 600],
      run: (page) => page.evaluate(() => document.querySelector("#toggle-assembled")?.click()),
    },
  ],
  pagination: [
    { name: "next", run: click('#pages [data-pager-direction="next"]') },
    {
      name: "jump",
      run: async (page) => {
        const input = page.locator("#jump input[type='number']");
        await input.fill("12");
        await input.press("Enter");
        await page.waitForFunction(
          () => document.querySelector("#jump")?.getAttribute("data-page") === "12",
        );
        await input.fill("13");
        await input.press("Enter");
        await page.waitForFunction(
          () =>
            document
              .querySelector("#jump input[type='number']")
              ?.getAttribute("aria-invalid") === "true",
        );
      },
    },
    { name: "chapter", run: click('#chapter [data-pager-direction="next"]') },
    {
      name: "keyboard",
      run: async (page) => {
        await page.focus('#pages [aria-label="Page 5"]');
        await page.keyboard.press("Enter");
        await page.waitForFunction(
          () => document.querySelector("#pages")?.getAttribute("data-page") === "5",
        );
        await page.focus('#pages [data-pager-direction="next"]');
        await page.keyboard.press("Space");
        await page.waitForFunction(
          () => document.querySelector("#pages")?.getAttribute("data-page") === "6",
        );
      },
    },
  ],
  "particle-sculpture": [
    { name: "invalid", run: click("#particle-invalid") },
    { name: "seed", run: (page) => page.selectOption("#particle-form", "seed") },
  ],
  "particle-text": [
    { name: "paused", run: click("#pt-pause") },
    { name: "fine", run: click("#pt-density-fine") },
    { name: "size-sm", run: click("#pt-size-sm") },
    { name: "size-lg", run: click("#pt-size-lg") },
    { name: "motion", at: [0, 480, 960] },
    {
      name: "replay",
      at: [64, 480],
      run: (page) => page.evaluate(() => document.querySelector("#pt-replay")?.click()),
    },
    {
      name: "repel",
      at: [1000],
      run: async (page) => {
        const box = await page.locator("#pt-main").boundingBox();
        if (box) await page.mouse.move(box.x + box.width * 0.5, box.y + box.height * 0.5);
      },
    },
  ],
  "pattern-background": [],
  "pebbles-background": [
    { name: "add-note", run: (page) => page.getByRole("button", { name: "Add a note" }).click() },
  ],
  "pie-chart": [
    { name: "donut", run: click("#pie-variant-donut") },
    { name: "brief", run: click("#pie-appearance-brief") },
    { name: "ledger", run: click("#pie-appearance-ledger") },
    { name: "values", run: click(".v-chart-frame__footer button") },
    { name: "hidden-slice", run: click(".v-chart-legend button") },
    {
      name: "inspect-arrowright",
      run: async (page) => {
        await page.focus(".v-chart-svg");
        await page.keyboard.press("ArrowRight");
      },
    },
    ...["Next week", "All zero", "Missing observations", "Empty dataset"].map((label) => ({
      name: label.toLowerCase().replace(/\s+/g, "-"),
      run: async (page) => {
        await page.click(".v-chart-control [role=combobox]");
        await page.getByRole("option", { name: label, exact: true }).click();
      },
    })),
  ],
  "pigment-field": [
    { name: "warm", run: (page) => page.getByRole("radio", { name: "Warm" }).click() },
    { name: "cool", run: (page) => page.getByRole("radio", { name: "Cool" }).click() },
    { name: "paused", run: click("#pigment-pause") },
    { name: "playing", at: [240], run: async () => {} },
  ],
  "pixel-swap": [
    { name: "active", run: click("#pixel-toggle") },
    {
      name: "swapping",
      at: [160, 432, 864],
      run: (page) => page.evaluate(() => document.querySelector("#pixel-toggle")?.click()),
    },
  ],
  popover: [
    { name: "open", run: click("#open") },
    { name: "escape-close", run: async (page) => { await page.click("#open"); await page.keyboard.press("Escape"); } },
    { name: "outside-click-close", run: async (page) => { await page.click("#open"); await page.mouse.click(4, 4); } },
    { name: "edge-collision", run: click("#edge") },
    { name: "opening", at: [64, 160, 480], run: click("#open") },
  ],
  "portal-field": [
    { name: "warm", run: click("#pf-tone-warm") },
    { name: "cool", run: click("#pf-tone-cool") },
    { name: "small", run: click("#pf-size-sm") },
    { name: "paused", run: click("#pf-pause") },
    { name: "playing", at: [240], run: () => {} },
  ],
  presence: [
    { name: "exit", at: [0, 64, 128, 560], run: click("#toggle") },
    { name: "enter", at: [48, 160, 960], run: async (page, advance) => { await page.click("#toggle"); await advance(800); await page.click("#toggle"); } },
  ],
  preview: [
    { name: "code", run: (page) => page.getByRole("tab", { name: "Code", exact: true }).click() },
    {
      name: "picker-open",
      run: async (page) => {
        await page.getByRole("button", { name: "Background", exact: true }).click();
        const picker = page.getByRole("dialog", { name: "Choose preview background" });
        await picker.getByRole("button", { name: "Dots", pressed: true }).waitFor();
        for (const [name, count] of [["Atmosphere", 7], ["Patterns", 8]]) {
          const group = picker.getByRole("group", { name, exact: true });
          if (await group.getByRole("button").count() !== count) throw new Error(`Missing ${name} choices`);
        }
        if (await picker.locator("canvas").count()) throw new Error("Swatches mounted a canvas");
      },
    },
    {
      name: "pattern-grid",
      run: async (page) => {
        await page.getByRole("button", { name: "Background", exact: true }).click();
        await page.getByRole("button", { name: "Grid", exact: true }).click();
        await page.waitForSelector('.v-preview__canvas [data-pattern="grid"]');
      },
    },
    {
      name: "living-pigment",
      run: async (page) => {
        await page.getByRole("button", { name: "Background", exact: true }).click();
        await page.getByRole("button", { name: "Pigment wash", exact: true }).click();
        await page.waitForSelector('.v-preview__canvas [data-slot="pigment-field"]');
      },
    },
  ],
  "profile-card": [
    { name: "follow", run: click('[data-assembly-part="primary"]') },
    { name: "composer", run: click('[data-assembly-part="secondary"]') },
    { name: "save", run: click('[data-assembly-part="save"]') },
  ],
  progress: [
    { name: "advanced", run: click("#advance") },
    { name: "advancing", at: [64, 160, 640], run: click("#advance") },
  ],
  questionnaire: [
    { name: "select", run: click("#opt-weekly") },
    { name: "keyboard", run: async (page) => { await page.focus("#opt-daily input"); await page.keyboard.press("ArrowDown"); } },
    { name: "weekday", run: click("#day-wed") },
    { name: "selecting", at: [64, 240], run: click("#opt-weekly") },
  ],
  "radar-chart": [
    { name: "values", run: click(".v-chart-frame__footer button") },
    ...["Rounded", "Grid", "Missing observations", "Next week", "All zero", "Empty dataset"].map((label) => ({
      name: label.toLowerCase().replaceAll(" ", "-"),
      run: async (page) => {
        const control = ["Rounded", "Grid"].includes(label) ? "Chart mode" : "Sample data";
        await page.getByRole("combobox", { name: control }).click();
        await page.getByRole("option", { name: label, exact: true }).click();
      },
    })),
  ],
  "radial-chart": [
    { name: "semicircle", run: click("#rc-variant-semicircle") },
    { name: "values", run: click(".v-chart-frame__footer button") },
    { name: "hidden-ring", run: click(".v-chart-legend button") },
    ...["ArrowRight", "End", "Escape"].map((key) => ({
      name: `inspect-${key.toLowerCase()}`,
      run: async (page) => {
        await page.focus(".v-chart-svg");
        await page.keyboard.press(key);
      },
    })),
    ...["Next week", "All zero", "Missing observations", "Empty dataset"].map((label) => ({
      name: label.toLowerCase().replaceAll(" ", "-"),
      run: async (page) => {
        await page.click(".v-chart-control [role=combobox]");
        await page.getByRole("option", { name: label, exact: true }).click();
      },
    })),
  ],
  "radio-group": [
    { name: "focus", run: (page) => page.focus("#rhythm-daily") },
    { name: "select", run: click("#rhythm-weekly") },
    {
      name: "keyboard",
      run: async (page) => {
        await page.focus("#rhythm-daily");
        await page.keyboard.press("ArrowRight");
        await page.waitForFunction(
          () => document.querySelector("#rhythm-weekly")?.getAttribute("data-state") === "checked",
        );
      },
    },
    { name: "pictographic", run: click("#focus-make") },
    { name: "selecting", at: [64, 240], run: click("#rhythm-weekly") },
    { name: "glide", at: [64, 240], run: click("#focus-make") },
  ],
  "reading-trail": [
    {
      name: "default",
      run: click("#mode-default"),
    },
    {
      name: "scrolled",
      run: async (page) => {
        await page.evaluate(() => {
          const panel = document.querySelector("#trail-panel");
          const target = document.querySelector("#trail-connect");
          if (panel && target) {
            panel.scrollTop =
              target.getBoundingClientRect().top -
              panel.getBoundingClientRect().top -
              24;
          }
        });
        await page.waitForFunction(() =>
          document
            .querySelector("#trail [aria-current='location']")
            ?.textContent?.includes("Make a connection"),
        );
      },
    },
    {
      name: "bookmark",
      run: click("#mode-bookmark"),
    },
    {
      name: "bookmark-open",
      run: async (page) => {
        await page.click("#mode-bookmark");
        await page.click(".v-reading-trail__contents");
        await page.waitForSelector(".v-reading-trail__list a");
      },
    },
    {
      name: "overview",
      run: click("#mode-overview"),
    },
    {
      name: "click-chapter",
      run: async (page) => {
        await page.click("#trail a[data-trail-index='2']");
        await page.waitForFunction(() =>
          document
            .querySelector("#trail [aria-current='location']")
            ?.textContent?.includes("Leave a way back"),
        );
      },
    },
  ],
  resizable: [
    { name: "focus-handle", run: (page) => page.focus("#h-handle") },
    { name: "hover-handle", run: (page) => page.hover("#h-handle") },
    {
      name: "keyboard-right",
      run: async (page) => {
        await page.focus("#h-handle");
        await page.keyboard.press("ArrowRight");
      },
    },
    {
      name: "keyboard-left",
      run: async (page) => {
        await page.focus("#h-handle");
        await page.keyboard.press("ArrowLeft");
      },
    },
    {
      name: "keyboard-home",
      run: async (page) => {
        await page.focus("#h-handle");
        await page.keyboard.press("Home");
      },
    },
    {
      name: "keyboard-end",
      run: async (page) => {
        await page.focus("#h-handle");
        await page.keyboard.press("End");
      },
    },
    {
      name: "keyboard-vertical",
      run: async (page) => {
        await page.focus("#v-handle");
        await page.keyboard.press("ArrowDown");
      },
    },
    {
      name: "drag",
      run: async (page) => {
        const box = await page.locator("#h-handle").boundingBox();
        if (!box) return;
        const cx = box.x + box.width / 2;
        const cy = box.y + box.height / 2;
        await page.mouse.move(cx, cy);
        await page.mouse.down();
        await page.mouse.move(cx + 48, cy, { steps: 4 });
        await page.mouse.up();
      },
    },
  ],
  "ripple-distortion": [
    { name: "paused", run: (page) => page.getByRole("button", { name: "Pause effect" }).click() },
  ],
  "scroll-area": [
    {
      name: "scrolled",
      run: async (page) => {
        await page.evaluate(() => {
          const vp = document.querySelector("#default-area [data-radix-scroll-area-viewport]");
          if (vp) vp.scrollTop = 120;
        });
        await page.waitForTimeout(160);
      },
    },
    {
      name: "hover",
      run: (page) => page.hover("#default-area [data-slot='scroll-area-scrollbar']"),
    },
    {
      name: "drag",
      run: async (page) => {
        const box = await page.locator("#default-area [data-slot='scroll-area-scrollbar']").boundingBox();
        if (!box) return;
        await page.mouse.move(box.x + box.width / 2, box.y + 18);
        await page.mouse.down();
        await page.mouse.move(box.x + box.width / 2, box.y + box.height * 0.55);
        await page.waitForTimeout(160);
      },
    },
    {
      name: "keyboard",
      run: async (page) => {
        await page.focus("#default-area [data-radix-scroll-area-viewport]");
        await page.keyboard.press("PageDown");
        await page.keyboard.press("ArrowDown");
        await page.waitForTimeout(250);
      },
    },
    {
      name: "scrolling",
      at: [64, 160, 480],
      run: async (page, advance) => {
        await page.evaluate(() => {
          const vp = document.querySelector("#default-area [data-radix-scroll-area-viewport]");
          if (vp) vp.scrollTop = 10;
        });
        await page.waitForTimeout(30);
        await advance(800);
        await page.evaluate(() => {
          const vp = document.querySelector("#default-area [data-radix-scroll-area-viewport]");
          if (vp) vp.scrollTop = 50;
        });
        await page.waitForTimeout(30);
        await advance(64);
        await page.evaluate(() => {
          const vp = document.querySelector("#default-area [data-radix-scroll-area-viewport]");
          if (vp) vp.scrollTop = 170;
        });
        await page.waitForTimeout(30);
      },
    },
  ],
  "scroll-expand": [
    { name: "controlled", at: [64] },
    { name: "full", at: [400], run: (page) => page.locator('#expansion [data-slot="slider-thumb"]').press("End") },
    {
      name: "expanded",
      at: [400],
      run: (page) => page.evaluate(() => document.querySelector('#follow-scroll').click()),
    },
  ],
  "scroll-organism": [
    {
      name: "top",
      at: [2400],
      run: (page) => page.evaluate(() => {
        document.body.style.minHeight = "calc(100vh + 120px)";
        window.scrollTo(0, 0);
        window.dispatchEvent(new Event("scroll"));
      }),
    },
    {
      name: "halfway",
      at: [2400],
      run: (page) => page.evaluate(() => {
        // Give the compact example a short native scroll range while keeping it visible.
        document.body.style.minHeight = "calc(100vh + 120px)";
        const root = document.documentElement;
        window.scrollTo(0, (root.scrollHeight - root.clientHeight) / 2);
        window.dispatchEvent(new Event("scroll"));
      }),
    },
  ],
  "scroll-reveal": [
    { name: "pause", run: click("#sr-pause") },
    { name: "range-zero", run: (page) => page.locator("#sr-range").fill("0") },
    { name: "range-full", run: (page) => page.locator("#sr-range").fill("100") },
    { name: "size-lg", run: click("#sr-size-lg") },
    {
      name: "scroll-native",
      run: async (page) => {
        await page.evaluate(() => {
          const vp = document.querySelector("#sr-story [data-radix-scroll-area-viewport]");
          if (vp) {
            vp.scrollTop = 90;
            vp.dispatchEvent(new Event("scroll"));
          }
        });
        await page.evaluate(
          () => new Promise((resolve) => requestAnimationFrame(() => requestAnimationFrame(resolve))),
        );
      },
    },
  ],
  "sculpture-orbit": [
    { name: "turn-right", run: click('[aria-label="Turn right"]') },
    {
      name: "zoom-in",
      run: async (page) => {
        await page.focus('[data-slot="sculpture-orbit-viewport"]');
        await page.keyboard.press("=");
      },
    },
    { name: "disabled", run: click("#toggle-orbit") },
  ],
  select: [
    { name: "open", run: click("#sel-main") },
    { name: "open-rich", run: click("#sel-rich") },
    {
      name: "selected",
      run: async (page) => {
        await page.click("#sel-main");
        await page.getByRole("option", { name: "Quarterly" }).click();
      },
    },
    {
      name: "keyboard-nav",
      run: async (page) => {
        await page.focus("#sel-main");
        await page.keyboard.press("ArrowDown");
        await page.keyboard.press("ArrowDown");
      },
    },
    {
      name: "escape-close",
      run: async (page) => {
        await page.click("#sel-main");
        await page.keyboard.press("Escape");
      },
    },
    {
      name: "opening",
      at: [480],
      run: click("#sel-main"),
    },
  ],
  "semantic-bloom": [
    { name: "memory", run: click("#bloom-memory") },
    { name: "together", run: click("#bloom-together") },
    { name: "ink", run: click("#bloom-ink") },
    { name: "large", run: click("#bloom-large") },
    { name: "scatter", run: click("#bloom-scatter") },
    { name: "gather", run: async (page) => { await page.click("#bloom-scatter"); await page.click("#bloom-gather"); } },
    { name: "reset", run: async (page) => { await page.click("#bloom-scatter"); await page.click("#bloom-reset"); } },
    {
      name: "playing",
      at: [64, 240],
      run: (page) => page.evaluate(() => document.querySelector("#bloom-play").click()),
    },
  ],
  shape: [
    { name: "changed", run: click("#next") },
    { name: "changing", at: [0, 64, 160, 400, 1200], run: click("#next") },
    { name: "redirected", at: [64, 240, 1200], run: async (page, advance) => { await page.click("#next"); await advance(96); await page.click("#next"); } },
  ],
  "shape-artwork": [
    { name: "outline", run: click("#artwork-outline") },
    { name: "clover", run: (page) => page.getByRole("radio", { name: "Clover" }).click() },
    { name: "rotate", run: (page) => page.locator("#artwork-demo [role=slider]").press("ArrowRight") },
    { name: "face-only", run: async (page) => {
      const layers = page.locator("#artwork-demo [role=switch]");
      await layers.first().click();
      await layers.last().click();
    } },
    { name: "snippet", run: (page) => page.locator("#artwork-demo").evaluate((el) => { el.scrollTop = el.scrollHeight; }) },
  ],
  "shape-scene": [
    { name: "alternate", run: click("#scene-alternate") },
    { name: "cool", run: click("#scene-cool") },
    { name: "clay", run: click("#scene-clay") },
  ],
  sheet: [
    { name: "open-end", run: click("#open-end") },
    { name: "open-start", run: click("#open-start") },
    { name: "open-rtl-start", run: click("#open-rtl-start") },
    { name: "open-rtl-override", run: click("#open-rtl-override") },
    { name: "toggle-switch", run: async (page) => { await page.click("#open-end"); await page.click("#sheet-switch"); } },
    { name: "escape-close", run: async (page) => { await page.click("#open-end"); await page.keyboard.press("Escape"); } },
    { name: "backdrop-close", run: async (page) => { await page.click("#open-end"); await page.mouse.click(10, 10); } },
    { name: "close-button", run: async (page) => { await page.click("#open-start"); await page.click('[data-slot="sheet-close"][aria-label="Close"]'); } },
    { name: "opening", at: [64, 160, 480], run: click("#open-plain-end") },
    { name: "opening-start", at: [64, 160, 480], run: click("#open-start") },
  ],
  sidebar: [
    { name: "collapse", run: click("#sidebar-trigger") },
    { name: "expand", run: async (page) => { await page.click("#sidebar-trigger"); await page.click("#sidebar-trigger"); } },
    { name: "keyboard", run: async (page) => { await page.focus("#sidebar-trigger"); await page.keyboard.press("Enter"); await page.keyboard.press("Space"); } },
    {
      name: "collapsing",
      at: [64, 160, 400],
      run: (page) => page.evaluate(() => document.querySelector("#sidebar-trigger")?.click()),
    },
  ],
  skeleton: [
    { name: "loaded", run: click("#toggle") },
    { name: "loading-transition", at: [64, 240], run: click("#toggle") },
    { name: "shimmer", at: [160, 640] },
  ],
  slider: [
    { name: "focus", run: (page) => page.focus('#s-organic [data-slot="slider-thumb"]') },
    { name: "updated", run: click("#bump") },
    { name: "updating", at: [64, 160, 480], run: click("#bump") },
    {
      name: "keyboard",
      run: async (page) => {
        await page.focus('#s-organic [data-slot="slider-thumb"]');
        await page.keyboard.press("ArrowRight");
        await page.keyboard.press("Shift+ArrowRight");
        await page.focus('#s-range [data-thumb-index="0"]');
        await page.keyboard.press("ArrowLeft");
        await page.keyboard.press("ArrowLeft");
        await page.focus('#s-vertical [data-slot="slider-thumb"]');
        await page.keyboard.press("ArrowUp");
        await page.focus('#s-rtl [data-slot="slider-thumb"]');
        await page.keyboard.press("ArrowLeft");
      },
    },
    {
      name: "rubber-drag",
      run: async (page) => {
        const track = await page.locator('#s-rubber [data-slot="slider-track"]').boundingBox();
        const thumb = await page.locator('#s-rubber [data-slot="slider-thumb"]').boundingBox();
        await page.mouse.move(thumb.x + thumb.width / 2, thumb.y + thumb.height / 2);
        await page.mouse.down();
        await page.mouse.move(track.x + track.width * 0.85, track.y + track.height / 2, { steps: 6 });
        await page.mouse.move(track.x + track.width * 0.25, track.y + track.height / 2, { steps: 6 });
        await page.mouse.up();
      },
    },
  ],
  spinner: [{ name: "moving", at: [160, 480, 1600] }],
  "sprouts-background": [
    { name: "add-note", run: (page) => page.getByRole("button", { name: "Add a note" }).click() },
  ],
  strands: [
    { name: "paused", run: click('button:has-text("Pause effect")') },
  ],
  "sunwash-background": [
    { name: "add-note", run: (page) => page.getByRole("button", { name: "Add a note" }).click() },
  ],
  swapy: [
    { name: "list", run: click("#mode-list") },
    { name: "disabled", run: click("#toggle-disabled") },
    { name: "empty", run: click("#toggle-empty") },
    { name: "button-swap", run: click('#swapy-main [aria-label="Move Collect later"]') },
    {
      name: "keyboard",
      run: async (page) => {
        await page.focus('#swapy-main [aria-label="Move Collect"]');
        await page.keyboard.press("ArrowRight");
        await page.waitForFunction(
          () =>
            document.querySelector('#swapy-main [data-swap-id]')?.getAttribute("data-swap-id") ===
            "connect",
        );
      },
    },
    {
      name: "drag-hover",
      run: async (page) => {
        const handle = await page.locator('#swapy-main [aria-label="Move Collect"]').boundingBox();
        const target = await page.locator('#swapy-main [data-swap-id="connect"]').boundingBox();
        if (!handle || !target) return;
        await page.mouse.move(handle.x + handle.width / 2, handle.y + handle.height / 2);
        await page.mouse.down();
        await page.mouse.move(target.x + target.width / 2, target.y + target.height / 2, {
          steps: 4,
        });
      },
    },
    {
      name: "drag-swap",
      run: async (page) => {
        const handle = await page.locator('#swapy-main [aria-label="Move Collect"]').boundingBox();
        const target = await page.locator('#swapy-main [data-swap-id="connect"]').boundingBox();
        if (!handle || !target) return;
        await page.mouse.move(handle.x + handle.width / 2, handle.y + handle.height / 2);
        await page.mouse.down();
        await page.mouse.move(target.x + target.width / 2, target.y + target.height / 2, {
          steps: 6,
        });
        await page.mouse.up();
        await page.waitForFunction(
          () =>
            document.querySelector('#swapy-main [data-swap-id]')?.getAttribute("data-swap-id") ===
            "connect",
        );
      },
    },
    {
      name: "restore",
      run: async (page) => {
        await page.click('#swapy-main [aria-label="Move Collect later"]');
        await page.click("#restore-order");
      },
    },
    {
      name: "swapping",
      at: [64, 160, 400],
      run: click('#swapy-main [aria-label="Move Collect later"]'),
    },
  ],
  "swarm-cursor": [
    { name: "paused", run: click('button:has-text("Pause effect")') },
  ],
  switch: [
    { name: "focus", run: (page) => page.focus("#toggle") },
    { name: "checked", run: click("#toggle") },
    { name: "keyboard-space", run: async (page) => { await page.focus("#toggle"); await page.keyboard.press("Space"); } },
    { name: "keyboard-enter", run: async (page) => { await page.focus("#toggle"); await page.keyboard.press("Enter"); } },
    { name: "rocker-latch", run: async (page) => { await page.click("#rocker"); await page.click("#latch"); } },
    { name: "disabled", run: (page) => page.click("#disabled-switch", { force: true }) },
    { name: "switching", at: [64, 320], run: click("#toggle") },
  ],
  table: [
    { name: "select-row", run: click("#ledger-row-2") },
    { name: "hover-row", run: (page) => page.hover("#ledger-row-2") },
    { name: "focus-row", run: (page) => page.focus("#ledger-row-2") },
    { name: "focus-container", run: (page) => page.focus("#comparison-container") },
    { name: "rtl", run: click("#toggle-rtl") },
    {
      name: "scroll-mid",
      run: async (page) => {
        await page.evaluate(() => {
          const vp = document.querySelector("#rich-container");
          if (vp) vp.scrollLeft = 80;
        });
        await page.waitForTimeout(160);
      },
    },
    {
      name: "scroll-end",
      run: async (page) => {
        await page.evaluate(() => {
          const vp = document.querySelector("#rich-container");
          if (vp) vp.scrollLeft = vp.scrollWidth;
        });
        await page.waitForTimeout(160);
      },
    },
  ],
  tabs: [
    { name: "select", run: click('#tabs-underline [role="tab"]:nth-of-type(2)') },
    {
      name: "keyboard",
      run: async (page) => {
        await page.focus('#tabs-pills [role="tab"]:nth-of-type(1)');
        await page.keyboard.press("ArrowRight");
        await page.waitForFunction(
          () => document.querySelector('#tabs-pills [role="tab"]:nth-of-type(2)')?.getAttribute("aria-selected") === "true",
        );
        await page.keyboard.press("ArrowRight");
        await page.waitForFunction(
          () => document.querySelector('#tabs-pills [role="tab"]:nth-of-type(1)')?.getAttribute("aria-selected") === "true",
        );
        await page.focus('#tabs-rail [role="tab"]:nth-of-type(1)');
        // The gallery stacks the rail horizontally at 480px and below.
        const rail = page.locator('#tabs-rail [role="tablist"]');
        await page.keyboard.press((await rail.getAttribute("aria-orientation")) === "horizontal" ? "ArrowRight" : "ArrowDown");
        await page.waitForFunction(
          () => document.querySelector('#tabs-rail [role="tab"]:nth-of-type(2)')?.getAttribute("aria-selected") === "true",
        );
      },
    },
    { name: "focus", run: (page) => page.focus('#tabs-default [role="tab"]:nth-of-type(1)') },
    { name: "hover", run: (page) => page.hover('#tabs-lenses [role="tab"]:nth-of-type(2)') },
    {
      name: "glide",
      at: [64, 160, 480],
      run: async (page) => {
        await page.click('#tabs-underline [role="tab"]:nth-of-type(3)');
        await page.click('#tabs-notebook [role="tab"]:nth-of-type(2)');
      },
    },
  ],
  "target-cursor": [
    {
      name: "focus-first",
      run: (page) =>
        page.focus('[data-slot="target-cursor"] button:nth-of-type(1)'),
    },
    {
      name: "hover-second",
      run: (page) =>
        page.hover('[data-slot="target-cursor"] button:nth-of-type(2)'),
    },
    {
      name: "select-motion",
      run: click('[data-slot="target-cursor"] button:nth-of-type(3)'),
    },
  ],
  "text-reveal": [
    { name: "replay", run: click("#tr-replay") },
    { name: "bloom", run: click("#tr-variant-bloom") },
    { name: "line-split", run: click("#tr-split-line") },
    { name: "grapheme-split", run: click("#tr-split-grapheme") },
    { name: "down", run: click("#tr-dir") },
    {
      name: "revealing",
      at: [64, 180],
      run: (page) => page.evaluate(() => document.querySelector("#tr-replay").click()),
    },
  ],
  "text-ribbon": [
    { name: "focus", run: (page) => page.focus("#ribbon-wave") },
    {
      name: "reverse",
      run: async (page) => {
        await page.focus("#ribbon-wave");
        await page.keyboard.press("Shift+ArrowRight");
        await page.waitForSelector('#ribbon-wave[data-direction="backward"]');
      },
    },
    {
      name: "home",
      run: async (page) => {
        await page.focus("#ribbon-line");
        await page.keyboard.press("ArrowLeft");
        await page.keyboard.press("Home");
      },
    },
    {
      name: "drag",
      run: async (page) => {
        const box = await page.locator("#ribbon-line").boundingBox();
        const x = box.x + box.width / 2;
        const y = box.y + box.height / 2;
        await page.mouse.move(x, y);
        await page.mouse.down();
        await page.mouse.move(x + 36, y);
        await page.mouse.up();
        await page.waitForSelector('#ribbon-line[data-direction="backward"]');
      },
    },
  ],
  textarea: [
    { name: "focus", run: (page) => page.focus("#default-note") },
    {
      name: "typing",
      run: async (page) => {
        await page.focus("#composer-note");
        await page.evaluate(() => {
          const el = document.querySelector("#composer-note");
          if (el) el.setSelectionRange(el.value.length, el.value.length);
        });
        await page.keyboard.type(" Added a note.");
        await page.fill("#scroll-note", "Line 1\nLine 2\nLine 3\nLine 4\nLine 5\nLine 6\nLine 7\nLine 8\nLine 9\nLine 10\nLine 11\nLine 12\nLine 13\nLine 14\nLine 15\nLine 16\nLine 17\nLine 18");
        await page.waitForTimeout(160);
      },
    },
    {
      name: "scrolled",
      run: async (page) => {
        await page.evaluate(() => {
          const el = document.querySelector("#scroll-note");
          if (el) el.scrollTop = 60;
        });
        await page.waitForTimeout(160);
      },
    },
  ],
  "theme-toggle": [
    { name: "toggle", run: click("#toggle") },
    { name: "keyboard", run: async (page) => { await page.focus("#toggle"); await page.keyboard.press("Space"); await page.keyboard.press("Enter"); } },
    { name: "toggling", at: [64, 160], run: click("#flip-mode") },
  ],
  toggle: [
    { name: "pressed", run: click("#controlled-toggle") },
    { name: "hover", run: (page) => page.hover("#radius-toggle") },
    { name: "focus", run: (page) => page.focus("#controlled-toggle") },
    {
      name: "keyboard",
      run: async (page) => {
        await page.focus("#controlled-toggle");
        await page.keyboard.press("Space");
        await page.focus("#tool-toggle");
        await page.keyboard.press("Enter");
      },
    },
    { name: "disabled", run: (page) => page.click("#disabled-toggle", { force: true }) },
    {
      name: "appearances",
      run: async (page) => {
        await page.click("#bookmark-toggle");
        await page.click("#preference-toggle");
      },
    },
    { name: "hover-morph", at: [64, 160, 480], run: (page) => page.hover("#tool-toggle") },
  ],
  toast: [
    { name: "plain-open", run: click("#toast-plain-trigger") },
    { name: "action-undo", run: click("#toast-action-undo") },
    { name: "dismiss-and-reopen", run: async (page) => {
      await page.click("#toast-action-close");
      await page.waitForSelector("#toast-actionable", { state: "detached" });
      await page.click("#toast-save");
      await page.waitForSelector('#toast-actionable[data-state="open"]');
    }},
    { name: "escape-dismiss", run: async (page) => {
      await page.focus("#toast-actionable");
      await page.keyboard.press("Escape");
      await page.waitForSelector("#toast-actionable", { state: "detached" });
    }},
    { name: "f8-focus", run: async (page) => {
      await page.keyboard.press("F8");
    }},
    { name: "enter-motion", at: [64, 180], run: (page) => page.evaluate(() => document.getElementById("toast-plain-trigger")?.click()) },
    { name: "exit-motion", at: [64, 180], run: (page) => page.evaluate(() => document.getElementById("toast-action-close")?.click()) },
  ],
  "toggle-group": [
    { name: "single-select", run: click("#tone-warm") },
    { name: "seg-select", run: click("#shape-clover") },
    { name: "seg-glide", at: [64, 180], run: click("#shape-seed") },
    { name: "multi-toggle", run: click("#fmt-italic") },
    {
      name: "keyboard-single",
      run: async (page) => {
        await page.focus("#tone-balanced");
        await page.keyboard.press("ArrowRight");
        await page.waitForFunction(() => document.activeElement?.id === "tone-warm");
        await page.keyboard.press("Enter");
      },
    },
    {
      name: "keyboard-multi",
      run: async (page) => {
        await page.focus("#fmt-bold");
        await page.keyboard.press("ArrowRight");
        await page.waitForFunction(() => document.activeElement?.id === "fmt-italic");
        await page.keyboard.press("Space");
      },
    },
    { name: "disabled", run: (page) => page.click("#tone-cool", { force: true }) },
    { name: "hover", run: (page) => page.hover("#shape-clover") },
  ],
  tooltip: [
    { name: "plain-open", run: (page) => page.focus("#tip-plain") },
    { name: "callout-open", run: (page) => page.focus("#tip-callout") },
    { name: "shortcut-open", run: (page) => page.focus("#tip-shortcut") },
    { name: "annotation-open", run: (page) => page.focus("#tip-annotation") },
    { name: "inline-open", run: (page) => page.focus("#tip-inline") },
    { name: "edge-collision", run: (page) => page.focus("#tip-edge") },
    {
      name: "escape-close",
      run: async (page) => {
        await page.focus("#tip-callout");
        await page.keyboard.press("Escape");
      },
    },
    { name: "opening", at: [64, 160, 480], run: (page) => page.focus("#tip-plain") },
    {
      name: "hover-delayed",
      at: [64, 720],
      run: async (page) => {
        const box = await page.locator("#tip-plain").boundingBox();
        if (box) await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
      },
    },
  ],
  tree: [
    { name: "select", run: click('[data-tree-node-id="morning"] [data-slot="tree-select"]') },
    { name: "collapse", run: click('[data-tree-node-id="drafts"] > [data-slot="tree-row"] [data-slot="tree-expand"]') },
    { name: "expand", run: click('[data-tree-node-id="chapters"] > [data-slot="tree-row"] [data-slot="tree-expand"]') },
    { name: "retry", run: click('[data-slot="tree-retry"]') },
    { name: "more-action", run: click("#tree-more") },
    {
      name: "keyboard",
      run: async (page) => {
        await page.focus('[data-tree-node-id="empty"] > [data-slot="tree-row"] [data-slot="tree-expand"]');
        await page.keyboard.press("Space");
        await page.focus('[data-tree-node-id="morning"] [data-slot="tree-select"]');
        await page.keyboard.press("Enter");
      },
    },
    { name: "disabled", run: (page) => page.click('[data-tree-node-id="locked"] [data-slot="tree-select"]', { force: true }) },
    { name: "travel", at: [64, 180, 400], run: click('[data-tree-node-id="morning"] [data-slot="tree-select"]') },
  ],
  typography: [
    { name: "focus-link", run: (page) => page.focus("#prose-link") },
    { name: "hover-link", run: (page) => page.hover("#prose-link") },
  ],
  "typography-vortex": [
    { name: "paused", run: click("#vortex-pause") },
    { name: "focused", run: click("#vortex-rings-focused") },
    { name: "size-sm", run: click("#vortex-size-sm") },
    { name: "size-lg", run: click("#vortex-size-lg") },
    {
      name: "keyboard",
      run: async (page) => {
        await page.focus("#vortex-pause");
        await page.keyboard.press("Enter");
      },
    },
    { name: "orbit-moving", at: [64, 200, 400], run: click("#vortex-rings-focused") },
    { name: "suction-moving", at: [64, 320, 704], run: click("#vortex-pulse") },
    { name: "pointer-lens", at: [64], run: (page) => page.hover("#vortex-main") },
  ],
  "variable-proximity": [
    { name: "paused", run: click("#toggle-paused") },
    { name: "large", run: click("#toggle-size") },
    {
      name: "hover-weight",
      at: [64, 240],
      run: async (page) => {
        const box = await page.locator("#vp-weight [data-proximity-letter]").nth(3).boundingBox();
        if (box) await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
      },
    },
    {
      name: "hover-pressure",
      at: [64, 240],
      run: async (page) => {
        const box = await page.locator("#vp-pressure [data-proximity-letter]").nth(4).boundingBox();
        if (box) await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
      },
    },
    {
      name: "leave-reset",
      at: [64, 240],
      run: async (page, advance) => {
        const box = await page.locator("#vp-weight [data-proximity-letter]").nth(3).boundingBox();
        if (box) await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
        await advance(64);
        await page.mouse.move(0, 0);
      },
    },
  ],
  "warp-text": [
    { name: "size-lg", run: click("#warp-size-lg") },
    { name: "strong-warp", run: click("#warp-strength") },
    { name: "paused", run: click("#warp-pause") },
    {
      name: "warping",
      at: [64],
      run: (page) => page.evaluate(() => document.querySelector("#warp-strength").click()),
    },
  ],
  "wave-wipe": [
    { name: "active", run: click("#wave-wipe-toggle") },
    {
      name: "wiping",
      at: [160, 560, 1104],
      run: (page) => page.evaluate(() => document.querySelector("#wave-wipe-toggle")?.click()),
    },
  ],
  "weave-background": [
    { name: "add-note", run: (page) => page.getByRole("button", { name: "Add a note" }).click() },
  ],
  "word-relay": [
    { name: "next", run: click("#wr-next") },
    { name: "prev", run: click("#wr-prev") },
    { name: "paused", run: click("#wr-pause") },
    { name: "split-word", run: click("#wr-split-word") },
    { name: "split-grapheme", run: click("#wr-split-grapheme") },
    {
      name: "keyboard",
      run: async (page) => {
        await page.focus("#wr-next");
        await page.keyboard.press("Enter");
      },
    },
    {
      name: "transitioning",
      at: [64, 240, 640],
      run: (page) => page.evaluate(() => document.querySelector("#wr-next").click()),
    },
  ],
  "word-stream": [
    { name: "paused", run: click("#stream-pause") },
    { name: "alt", run: click("#stream-variant") },
    { name: "size-sm", run: click("#stream-size-sm") },
    { name: "size-lg", run: click("#stream-size-lg") },
    { name: "streaming", at: [240, 800, 2200], run: click("#stream-replay") },
  ],
  "work-side-panel": [
    { name: "toggle-task", run: click('[data-assembly-part="task-1"]') },
    { name: "reset", run: click('[data-assembly-part="secondary"]') },
    {
      name: "keyboard",
      run: async (page) => {
        await page.focus('[data-assembly-part="task-1"]');
        await page.keyboard.press("Enter");
      },
    },
  ],
  "writing-caret": [
    { name: "reduced", run: click("#replay") },
    {
      name: "blink",
      at: [64, 240, 528, 704, 944, 2672],
      run: (page) => page.evaluate(() => document.querySelector("#replay").click()),
    },
    {
      name: "replay",
      at: [64, 512],
      run: async (page, advance) => {
        await page.evaluate(() => document.querySelector("#replay").click());
        await advance(512);
        await page.evaluate(() => document.querySelector("#replay").click());
      },
    },
    {
      name: "stop",
      at: [64],
      run: async (page, advance) => {
        await page.evaluate(() => document.querySelector("#replay").click());
        await advance(512);
        await page.evaluate(() => document.querySelector("#stop").click());
      },
    },
  ],
  "zoom-words": [
    { name: "size-lg", run: click("#zoom-size-lg") },
    { name: "paused", run: click("#zoom-pause") },
    { name: "playing", at: [64, 650, 1400, 2200, 3000], run: click("#zoom-replay") },
  ],
};
