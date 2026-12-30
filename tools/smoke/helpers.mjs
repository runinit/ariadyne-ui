export const attachErrors = (page, label, errors) => {
  page.on("pageerror", (e) => errors.push(`${label} pageerror: ${e.message}`));
  page.on("console", (m) => {
    if (m.type() === "error" && !m.text().includes("_dioxus")) {
      errors.push(`${label} console.error: ${m.text()}`);
    }
  });
};

export async function waitEmbeds(page, { onlyInView = false } = {}) {
  await page.waitForFunction(
    (inView) => {
      const frames = [...document.querySelectorAll("iframe.docs-embed-frame")];
      return frames.every((f) => {
        const rect = f.getBoundingClientRect();
        const style = getComputedStyle(f);
        if (
          style.display === "none" ||
          style.visibility === "hidden" ||
          rect.width === 0 ||
          rect.height === 0
        ) {
          return true;
        }
        if (inView && (rect.bottom < -120 || rect.top > window.innerHeight + 120)) {
          return true;
        }
        const doc = f.contentDocument;
        if (!doc || doc.readyState !== "complete" || doc.fonts.status !== "loaded") return false;
        const stage = doc.getElementById("embed-stage");
        return Boolean(stage && stage.childElementCount > 0);
      });
    },
    onlyInView,
    { timeout: 15000 },
  );
}

export async function untilReady(page, url, { home = false, catalog = false } = {}) {
  await page.goto(url, { waitUntil: "domcontentloaded" });
  if (catalog) {
    await page.waitForFunction(
      () => Boolean(document.querySelector(".docs-catalog-card")),
      undefined,
      { timeout: 15000 },
    );
    await page.evaluate(() => document.fonts.ready);
    return;
  }
  await page.waitForFunction(
    () =>
      Boolean(document.querySelector(".docs-preview-stage .docs-specimen, .launch-shape-studio-wrap")),
    undefined,
    { timeout: 15000 },
  );
  await page.evaluate(() => document.fonts.ready);
  await waitEmbeds(page, { onlyInView: home });
  await waitForSettled(page.locator(home ? ".launch-shape-studio-wrap" : ".docs-preview-stage").first());
}

export async function primaryScope(page) {
  const embedded = (await page.locator(".docs-preview-stage iframe.docs-embed-frame").count()) > 0;
  return {
    embedded,
    scope: embedded
      ? page.frameLocator(".docs-preview-stage iframe.docs-embed-frame").first()
      : page.locator(".docs-preview-stage").first(),
  };
}

const MONTHS = [
  "january",
  "february",
  "march",
  "april",
  "may",
  "june",
  "july",
  "august",
  "september",
  "october",
  "november",
  "december",
];

function parseMonthYear(text) {
  const match = text.match(
    /\b(january|february|march|april|may|june|july|august|september|october|november|december)\s+(\d{4})\b/i,
  );
  if (!match) return null;
  const month = MONTHS.indexOf(match[1].toLowerCase()) + 1;
  const year = Number(match[2]);
  return year * 12 + (month - 1);
}

export async function navigateCalendarTo(root, targetYear, targetMonth) {
  const target = targetYear * 12 + (targetMonth - 1);
  for (let i = 0; i < 36; i++) {
    const caption = root.locator('[data-slot="calendar-caption"]').first();
    const captionText = (await caption.innerText()).trim();
    const current = parseMonthYear(captionText);
    if (current === target) return captionText;
    if (current === null) throw new Error(`unparseable calendar caption: "${captionText}"`);
    const navSel = current < target ? '[data-slot="calendar-next"]' : '[data-slot="calendar-previous"]';
    await root.locator(navSel).first().click();
    await caption.waitFor({ state: "visible" });
    await waitForTextChange(caption, captionText);
  }
  throw new Error(`could not navigate calendar to ${targetYear}-${String(targetMonth).padStart(2, "0")}`);
}

export async function checkNonOverlappingWeekDays(root) {
  return root.locator('[data-slot="calendar-grid"] tbody tr').evaluateAll((rows) => {
    const overlaps = [];
    rows.forEach((row, rowIndex) => {
      const rects = [...row.querySelectorAll('[data-slot="calendar-day"]')]
        .filter((el) => el.getBoundingClientRect().width > 0)
        .map((el) => {
          const r = el.getBoundingClientRect();
          return { text: el.textContent?.trim() || "", left: r.left, right: r.right };
        });
      for (let i = 0; i + 1 < rects.length; i++) {
        if (rects[i].right > rects[i + 1].left + 0.5) {
          overlaps.push({ rowIndex, a: rects[i], b: rects[i + 1] });
        }
      }
    });
    return { rowCount: rows.length, overlaps };
  });
}

export async function recordGlideTrace(tabList, clickFn, durationMs = 700) {
  await tabList.evaluate((el, dur) => {
    const samples = [];
    const read = () =>
      (el.querySelector(":scope > .v-glide__pill") || el).style.getPropertyValue("--glide-x");
    let complete;
    window.__glideTrace = new Promise((resolve) => { complete = resolve; });
    const start = performance.now();
    const tick = () => {
      samples.push({ t: Math.round(performance.now() - start), raw: read() });
      if (performance.now() - start < dur) requestAnimationFrame(tick);
      else complete(samples);
    };
    requestAnimationFrame(tick);
  }, durationMs);
  await clickFn();
  return tabList.evaluate(async (el) => ({
    samples: await window.__glideTrace,
    finalRaw: (el.querySelector(":scope > .v-glide__pill") || el).style.getPropertyValue(
      "--glide-x",
    ),
  }));
}

export async function ensureDatePickerOpen(page) {
  const popup = page.locator('[data-slot="date-picker-content"]').first();
  if (!(await popup.isVisible().catch(() => false))) {
    const trigger = page.locator('[data-slot="date-picker-trigger"]').first();
    await trigger.evaluate((el) => el.scrollIntoView({ block: "center", behavior: "instant" }));
    await waitForSettled(trigger);
    await trigger.tap();
    await popup.waitFor({ state: "visible" });
    await waitForSettled(popup);
  }
  return popup;
}

// Read in the element's own document, including inline previews and embed frames.
export async function waitForSettled(locator) {
  await locator.waitFor({ state: "visible" });
  await locator.evaluate(async (el) => {
    const deadline = performance.now() + 5000;
    let previous;
    let stable = 0;
    do {
      await new Promise(requestAnimationFrame);
      const { x, y, width, height } = el.getBoundingClientRect();
      const current = [x, y, width, height, scrollY].join(",");
      stable = current === previous ? stable + 1 : 0;
      if (stable >= 2 && el.isConnected) return;
      previous = current;
    } while (performance.now() < deadline);
    throw new Error(`Layout did not settle for ${el.tagName} ${el.className}`);
  });
}

// Re-resolve the locator on each frame because Dioxus may replace the node.
export async function waitForChange(page, read, before, label) {
  const deadline = performance.now() + 5000;
  do {
    await page.evaluate(() => new Promise(requestAnimationFrame));
    const current = await read();
    if (current != null && current !== before) return current;
  } while (performance.now() < deadline);
  throw new Error(`${label} did not change from ${before}`);
}

export function waitForAttributeChange(page, locator, attr, before) {
  return waitForChange(page, () => locator.getAttribute(attr), before, attr);
}

export function waitForTransformChange(page, selector, before) {
  return page.waitForFunction(([selector, before]) => {
    const el = document.querySelector(selector);
    return el && getComputedStyle(el).transform !== before;
  }, [selector, before], { timeout: 5000 });
}

export async function waitForTextChange(locator, before) {
  await waitForChange(locator.page(), async () => (await locator.innerText()).trim(), before.trim(), "text");
}

export async function chooseOption(page, name, index = 0) {
  const trigger = page.locator('[data-slot="select-trigger"]').nth(index);
  await trigger.click();
  await page.getByRole("option", { name, exact: true }).click();
  await trigger.filter({ hasText: name }).waitFor();
  await page.locator('[data-slot="select-content"]').waitFor({ state: "detached" });
}
