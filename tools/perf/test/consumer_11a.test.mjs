// Phase 11A external consumer integration tests (settings-primitives + overlay-nested).
// Env overrides:
//   CONSUMER_EMBEDDED=1              enable `embedded-styles` + `AriadyneRoot` wrapper
//   CONSUMER_PROFILE=dev-web         Cargo/dx profile (dev-web|release-fast|release)
//   CONSUMER_TAILWIND=none           host Tailwind sheet (none|prefixed|unprefixed-shadcn)
//   CONSUMER_KEEP_TEMP=1             retain the generated external workspace after exit
//   CONSUMER_PATH=<dir>              override path to ariadyne-ui crate
//   CONSUMER_GIT=<url> CONSUMER_REV=<sha>  build from a clean Git install

import assert from "node:assert/strict";
import { after, before, describe, test } from "node:test";
import { launchBrowser, serveDir } from "../../browser.mjs";
import { buildConsumers } from "../../consumer-check.mjs";

const EMBEDDED = process.env.CONSUMER_EMBEDDED === "1" || process.env.CONSUMER_EMBEDDED === "true";
const PROFILE = process.env.CONSUMER_PROFILE || "dev-web";
const TAILWIND = process.env.CONSUMER_TAILWIND || "none";
const KEEP_TEMP =
  process.env.CONSUMER_KEEP_TEMP === "1" || process.env.CONSUMER_KEEP_TEMP === "true";

function attachErrors(page) {
  const errors = [];
  page.on("pageerror", (err) => errors.push(`pageerror: ${err.message}`));
  page.on("console", (msg) => {
    if (msg.type() === "error") errors.push(`console.error: ${msg.text()}`);
  });
  return errors;
}

async function installInitGuard(page) {
  await page.addInitScript(() => {
    window.__consumerInitErrors = [];
    const rootTag = document.documentElement?.tagName ?? null;
    window.__consumerInitRootTag = rootTag;
    window.addEventListener("error", (event) => {
      window.__consumerInitErrors.push(String(event.message || event.error || "unknown error"));
    });
    window.addEventListener("unhandledrejection", (event) => {
      window.__consumerInitErrors.push(String(event.reason || "unhandled rejection"));
    });
  });
}

async function measureHostStyles(page, disableAriadyneSheets) {
  return page.evaluate(async (disable) => {
    const toggled = [];
    for (const sheet of Array.from(document.styleSheets)) {
      const href = sheet.href || "";
      if (href.includes("ariadyne")) {
        toggled.push({ sheet, prev: sheet.disabled });
        sheet.disabled = disable;
      }
    }
    // Force style recalculation after toggling stylesheet state.
    void document.documentElement?.offsetHeight;
    await new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)));

    const h1 = document.getElementById("host-heading");
    const btn = document.getElementById("host-button");
    const h1Style = h1 ? getComputedStyle(h1) : null;
    const btnStyle = btn ? getComputedStyle(btn) : null;
    const snapshot = {
      h1: h1Style
        ? { fontSize: h1Style.fontSize, fontWeight: h1Style.fontWeight }
        : null,
      button: btnStyle
        ? {
            borderTopWidth: btnStyle.borderTopWidth,
            borderTopStyle: btnStyle.borderTopStyle,
            borderTopColor: btnStyle.borderTopColor,
            paddingTop: btnStyle.paddingTop,
            paddingRight: btnStyle.paddingRight,
            paddingBottom: btnStyle.paddingBottom,
            paddingLeft: btnStyle.paddingLeft,
          }
        : null,
      ariadyneSheetCount: toggled.length,
    };

    for (const { sheet, prev } of toggled) {
      sheet.disabled = prev;
    }
    void document.documentElement?.offsetHeight;
    return snapshot;
  }, disableAriadyneSheets);
}

describe(`Phase 11A external consumers (embedded=${EMBEDDED}, profile=${PROFILE}, tailwind=${TAILWIND})`, () => {
  let workspace = null;
  let browser = null;
  const servers = new Map();

  before(async () => {
    workspace = buildConsumers({
      profile: PROFILE,
      embedded: EMBEDDED,
      tailwind: TAILWIND,
      keepTemp: KEEP_TEMP,
      path: process.env.CONSUMER_PATH || undefined,
      git: process.env.CONSUMER_GIT || undefined,
      rev: process.env.CONSUMER_REV || undefined,
    });
    for (const app of workspace.apps) {
      servers.set(app.name, await serveDir(app.publicDir));
    }
    browser = await launchBrowser();
  });

  after(async () => {
    await browser?.close();
    for (const server of servers.values()) {
      await server.close();
    }
    if (workspace && !KEEP_TEMP) {
      workspace.cleanup();
    }
  });

  test("settings-primitives: unique tab IDs, ARIA integrity, keyboard nav, FormData, ThemeScope, and host styles", async (t) => {
    const server = servers.get("settings-primitives");
    assert.ok(server, "settings-primitives server missing");
    const context = await browser.newContext({ viewport: { width: 1280, height: 900 } });
    try {
      const page = await context.newPage();
      await installInitGuard(page);
      const errors = attachErrors(page);
      await page.goto(server.url, { waitUntil: "networkidle" });
      await page.waitForSelector("#settings-form", { timeout: 10000 });
      await page.waitForSelector('#section-profile [role="tab"]', { timeout: 10000 });

      // 1. Unique IDs across sibling Tabs sharing duplicate values ("account", "password").
      const idAudit = await page.evaluate(() => {
        const nodes = [...document.querySelectorAll('[data-slot="tabs-trigger"], [data-slot="tabs-content"]')];
        const seen = new Map();
        const duplicates = [];
        for (const el of nodes) {
          const id = el.id;
          if (!id) continue;
          if (seen.has(id)) duplicates.push({ id, slot: el.getAttribute("data-slot") });
          seen.set(id, true);
        }
        return { total: nodes.length, duplicates };
      });
      assert.ok(idAudit.total >= 12, `Expected at least 12 tab triggers/panels, got ${idAudit.total}`);
      assert.deepEqual(idAudit.duplicates, [], `Duplicate tab IDs found: ${JSON.stringify(idAudit.duplicates)}`);

      // 2. Named tablists and aria-controls integrity (active + force-mounted asserted; inactive reported).
      const ariaAudit = await page.evaluate(() => {
        const tablists = [...document.querySelectorAll('[role="tablist"]')].map((el) => ({
          name: (el.getAttribute("aria-label") || el.getAttribute("aria-labelledby") || "").trim(),
        }));
        const danglingActive = [];
        const danglingForceMounted = [];
        const inactiveReport = [];
        for (const trigger of document.querySelectorAll('[role="tab"]')) {
          const controlsId = trigger.getAttribute("aria-controls");
          const targetPresent = controlsId ? Boolean(document.getElementById(controlsId)) : false;
          const isSelected = trigger.getAttribute("aria-selected") === "true";
          const inForceMountedSection = Boolean(
            trigger.closest("#section-team, #section-notebook, #section-rail"),
          );
          const tablistName =
            trigger.closest('[role="tablist"]')?.getAttribute("aria-label") || "unnamed";
          if (isSelected && !targetPresent) {
            danglingActive.push({ tablistName, triggerId: trigger.id, controlsId });
          } else if (inForceMountedSection && !targetPresent) {
            danglingForceMounted.push({ tablistName, triggerId: trigger.id, controlsId });
          } else if (!isSelected && !inForceMountedSection) {
            inactiveReport.push({ tablistName, triggerId: trigger.id, controlsId, targetPresent });
          }
        }
        return { tablists, danglingActive, danglingForceMounted, inactiveReport };
      });
      assert.equal(ariaAudit.tablists.length, 4, "Expected 4 tablists (Profile, Team, Notebook, Rail)");
      for (const list of ariaAudit.tablists) {
        assert.ok(list.name.length > 0, "Every tablist must have an accessible name");
      }
      assert.deepEqual(ariaAudit.danglingActive, [], `Dangling active aria-controls: ${JSON.stringify(ariaAudit.danglingActive)}`);
      assert.deepEqual(ariaAudit.danglingForceMounted, [], `Dangling force_mount aria-controls: ${JSON.stringify(ariaAudit.danglingForceMounted)}`);
      t.diagnostic(`inactive aria-controls report: ${JSON.stringify(ariaAudit.inactiveReport)}`);

      // 3. Keyboard ArrowRight + Tab enters active panel, zero accidental form submits.
      const profileFirstTab = page.locator('#section-profile [role="tab"]').first();
      await profileFirstTab.focus();
      await page.keyboard.press("ArrowRight");
      await page.waitForFunction(() => {
        const second = document.querySelectorAll('#section-profile [role="tab"]')[1];
        return second?.getAttribute("aria-selected") === "true";
      });
      await page.keyboard.press("Tab");
      const focusedInActivePanel = await page.evaluate(() => {
        const tabs = [...document.querySelectorAll('#section-profile [role="tab"]')];
        const active = tabs.find((el) => el.getAttribute("aria-selected") === "true");
        const panelId = active?.getAttribute("aria-controls");
        const panel = panelId ? document.getElementById(panelId) : null;
        return Boolean(
          panel && (document.activeElement === panel || panel.contains(document.activeElement)),
        );
      });
      assert.ok(focusedInActivePanel, "Tab from active Profile trigger must move focus into active panel");

      // Switch Profile back to Account, enter draft, switch away -> default unmounting drops input & FormData.
      await profileFirstTab.click();
      await page.waitForSelector('input[name="profile_account"]', { state: "visible" });
      await page.fill('input[name="profile_account"]', "alice-unmounted");
      await page.locator('#section-profile [role="tab"]').nth(1).click();
      await page.waitForSelector('input[name="profile_account"]', { state: "detached", timeout: 4000 });
      const unmountedFormCheck = await page.evaluate(() => {
        const form = document.getElementById("settings-form");
        const fd = new FormData(form);
        return fd.has("profile_account");
      });
      assert.equal(unmountedFormCheck, false, "Default unmounted Profile panel input must leave FormData");

      // 4. Controlled force_mount: true + hidden preserves drafts and keeps FormData live.
      await page.fill('input[name="team_account"]', "team-draft-42");
      await page.locator('#section-team [role="tab"]').nth(1).click();
      await page.waitForSelector('input[name="team_password"]', { state: "visible" });
      await page.waitForFunction(
        () => document.getElementById("live-form-data")?.textContent?.includes("team-draft-42"),
        null,
        { timeout: 4000 },
      );
      const teamHiddenState = await page.evaluate(() => {
        const acctInput = document.querySelector('input[name="team_account"]');
        const acctPanel = acctInput?.closest('[role="tabpanel"]');
        const fd = new FormData(document.getElementById("settings-form"));
        return {
          stillMounted: Boolean(acctInput),
          value: acctInput?.value ?? null,
          panelHidden: Boolean(acctPanel?.hasAttribute("hidden")),
          formDataValue: fd.get("team_account"),
          liveReadout: document.getElementById("live-form-data")?.textContent ?? "",
        };
      });
      assert.equal(teamHiddenState.stillMounted, true, "force_mount Team account input must stay mounted");
      assert.equal(teamHiddenState.value, "team-draft-42", "force_mount Team account draft must be preserved");
      assert.equal(teamHiddenState.panelHidden, true, "Inactive force_mount Team panel must be hidden");
      assert.equal(teamHiddenState.formDataValue, "team-draft-42", "Hidden force_mount Team input must stay in FormData");
      assert.ok(
        teamHiddenState.liveReadout.includes("team-draft-42"),
        `Live FormData readout should include team-draft-42, got: ${teamHiddenState.liveReadout}`,
      );

      await page.fill('input[name="team_password"]', "secret-99");
      await page.locator('#section-team [role="tab"]').first().click();
      await page.waitForSelector('input[name="team_account"]', { state: "visible" });
      assert.equal(await page.inputValue('input[name="team_account"]'), "team-draft-42");
      const hiddenPwdValue = await page.evaluate(
        () => document.querySelector('input[name="team_password"]')?.value ?? null,
      );
      assert.equal(hiddenPwdValue, "secret-99", "Team password draft must remain preserved when hidden");

      // Notebook and Rail force_mount checks.
      for (const section of ["#section-notebook", "#section-rail"]) {
        const initialPanels = await page.locator(`${section} [role="tabpanel"]`).count();
        assert.equal(initialPanels, 2, `${section} should keep both force_mount panels mounted`);
        await page.locator(`${section} [role="tab"]`).nth(1).click();
        const afterSwitch = await page.evaluate((sel) => {
          const panels = [...document.querySelectorAll(`${sel} [role="tabpanel"]`)];
          return panels.map((p) => p.hasAttribute("hidden"));
        }, section);
        assert.deepEqual(afterSwitch, [true, false], `${section} hidden flags should toggle on tab switch`);
      }

      // Zero accidental submits during all tab interactions.
      assert.equal(await page.textContent("#submit-count"), "0", "Tab clicks must never submit the form");

      // Explicit Save submits once with preserved force_mount FormData.
      await page.click("#save-btn");
      await page.waitForFunction(() => document.getElementById("submit-count")?.textContent === "1");
      const submittedText = await page.textContent("#submitted-form-data");
      assert.ok(
        submittedText?.includes("team_account=team-draft-42"),
        `Submitted FormData missing team_account: ${submittedText}`,
      );
      assert.ok(
        submittedText?.includes("team_password=secret-99"),
        `Submitted FormData missing team_password: ${submittedText}`,
      );

      // 5. Nested ThemeScope light/dark toggle without accidental form submit.
      assert.equal(await page.getAttribute("#nested-theme-scope", "data-mode"), "light");
      await page.click("#scope-mode-toggle");
      await page.waitForFunction(
        () => document.getElementById("nested-theme-scope")?.getAttribute("data-mode") === "dark",
      );
      assert.equal(await page.textContent("#submit-count"), "1", "ThemeScope toggle must not submit the form");

      // 6. Plain host <h1> and <button> style diff with ARIADYNE stylesheet enabled vs disabled.
      const withStyles = await measureHostStyles(page, false);
      const withoutStyles = await measureHostStyles(page, true);
      t.diagnostic(
        `host style diff (embedded=${EMBEDDED}, tailwind=${TAILWIND}): enabled=${JSON.stringify(withStyles)} disabled=${JSON.stringify(withoutStyles)}`,
      );
      assert.ok(withStyles.ariadyneSheetCount > 0, "Expected at least one ARIADYNE stylesheet link");
      if (EMBEDDED) {
        assert.deepEqual(
          withStyles.h1,
          withoutStyles.h1,
          "Embedded mode must leave plain host <h1> typography unchanged",
        );
        assert.deepEqual(
          withStyles.button,
          withoutStyles.button,
          "Embedded mode must leave plain host <button> border/padding unchanged",
        );
      }

      const initErrors = await page.evaluate(() => window.__consumerInitErrors ?? []);
      assert.deepEqual(initErrors, [], `Init errors: ${JSON.stringify(initErrors)}`);
      assert.deepEqual(errors, [], `Browser errors: ${JSON.stringify(errors)}`);
    } finally {
      await context.close();
    }
  });

  test("settings-primitives: 390px touch viewport with reduced motion has zero horizontal overflow", async () => {
    const server = servers.get("settings-primitives");
    assert.ok(server, "settings-primitives server missing");
    const context = await browser.newContext({
      viewport: { width: 390, height: 844 },
      hasTouch: true,
      reducedMotion: "reduce",
    });
    try {
      const page = await context.newPage();
      await installInitGuard(page);
      const errors = attachErrors(page);
      await page.goto(server.url, { waitUntil: "networkidle" });
      await page.waitForSelector("#settings-form", { timeout: 10000 });
      const overflow = await page.evaluate(() => ({
        scrollWidth: document.documentElement?.scrollWidth ?? 0,
        innerWidth: window.innerWidth,
      }));
      assert.ok(
        overflow.scrollWidth <= overflow.innerWidth + 1,
        `Horizontal overflow at 390px: scrollWidth=${overflow.scrollWidth} innerWidth=${overflow.innerWidth}`,
      );
      assert.deepEqual(errors, [], `Mobile browser errors: ${JSON.stringify(errors)}`);
    } finally {
      await context.close();
    }
  });

  test("overlay-nested: scroll lock, single-layer Escape, focus restoration, and unmount-while-open cleanup", async () => {
    const server = servers.get("overlay-nested");
    assert.ok(server, "overlay-nested server missing");
    const context = await browser.newContext({ viewport: { width: 1280, height: 900 } });
    try {
      const page = await context.newPage();
      await installInitGuard(page);
      const errors = attachErrors(page);
      await page.goto(server.url, { waitUntil: "networkidle" });
      await page.waitForSelector("#open-dialog-btn", { timeout: 10000 });

      // Scroll down on tall host page before opening Dialog.
      await page.locator("#open-dialog-btn").scrollIntoViewIfNeeded();
      await page.waitForFunction(() => window.scrollY > 0);
      const initialBodyStyle = await page.evaluate(() => ({
        overflow: document.body.style.overflow,
        pointerEvents: document.body.style.pointerEvents,
      }));

      // Open Dialog -> scroll lock active.
      await page.click("#open-dialog-btn");
      await page.waitForSelector('[data-slot="dialog-content"][data-state="open"]', { timeout: 4000 });
      const lockedOverflow = await page.evaluate(() => document.body.style.overflow);
      assert.equal(lockedOverflow, "hidden", "Opening modal Dialog must lock document.body.style.overflow");

      // Open nested Select inside Dialog.
      await page.click("#nested-select-trigger");
      await page.waitForSelector('[data-slot="select-content"][data-state="open"]', { timeout: 4000 });

      // First Escape closes Select ONLY; Dialog stays open.
      await page.keyboard.press("Escape");
      await page.waitForFunction(
        () => document.querySelectorAll('[data-slot="select-content"][data-state="open"]').length === 0,
        null,
        { timeout: 4000 },
      );
      const dialogStillOpen = await page
        .locator('[data-slot="dialog-content"][data-state="open"]')
        .count();
      assert.equal(dialogStillOpen, 1, "First Escape must close only nested Select, leaving Dialog open");

      // Second Escape closes Dialog, restores focus to trigger, and restores scroll lock.
      await page.keyboard.press("Escape");
      await page.waitForFunction(
        (expectedOverflow) =>
          document.querySelectorAll('[data-slot="dialog-content"][data-state="open"]').length === 0 &&
          document.activeElement?.id === "open-dialog-btn" &&
          document.body.style.overflow === expectedOverflow,
        initialBodyStyle.overflow,
        { timeout: 4000 },
      );
      const afterClose = await page.evaluate(() => ({
        activeId: document.activeElement?.id ?? null,
        overflow: document.body.style.overflow,
        pointerEvents: document.body.style.pointerEvents,
      }));
      assert.equal(afterClose.activeId, "open-dialog-btn", "Closing Dialog must restore focus to trigger");
      assert.equal(afterClose.overflow, initialBodyStyle.overflow, "Closing Dialog must restore body overflow");
      assert.equal(afterClose.pointerEvents, initialBodyStyle.pointerEvents, "Closing Dialog must restore body pointer-events");

      // Reopen Dialog and unmount it directly while open -> scroll lock must clean up.
      await page.click("#open-dialog-btn");
      await page.waitForSelector('[data-slot="dialog-content"][data-state="open"]', { timeout: 4000 });
      assert.equal(await page.evaluate(() => document.body.style.overflow), "hidden");
      await page.click("#unmount-open-dialog-btn");
      await page.waitForFunction(
        (expectedOverflow) =>
          document.querySelectorAll('[data-slot="dialog-content"]').length === 0 &&
          document.body.style.overflow === expectedOverflow,
        initialBodyStyle.overflow,
        { timeout: 4000 },
      );
      const afterUnmount = await page.evaluate(() => ({
        overflow: document.body.style.overflow,
        pointerEvents: document.body.style.pointerEvents,
      }));
      assert.equal(
        afterUnmount.overflow,
        initialBodyStyle.overflow,
        "Unmounting open Dialog must restore document.body.style.overflow",
      );
      assert.equal(
        afterUnmount.pointerEvents,
        initialBodyStyle.pointerEvents,
        "Unmounting open Dialog must restore document.body.style.pointerEvents",
      );

      assert.deepEqual(errors, [], `Browser errors: ${JSON.stringify(errors)}`);
    } finally {
      await context.close();
    }
  });

  test("overlay-nested: 390px touch viewport with reduced motion has zero horizontal overflow", async () => {
    const server = servers.get("overlay-nested");
    assert.ok(server, "overlay-nested server missing");
    const context = await browser.newContext({
      viewport: { width: 390, height: 844 },
      hasTouch: true,
      reducedMotion: "reduce",
    });
    try {
      const page = await context.newPage();
      await installInitGuard(page);
      const errors = attachErrors(page);
      await page.goto(server.url, { waitUntil: "networkidle" });
      await page.waitForSelector("#open-dialog-btn", { timeout: 10000 });
      const overflow = await page.evaluate(() => ({
        scrollWidth: document.documentElement?.scrollWidth ?? 0,
        innerWidth: window.innerWidth,
      }));
      assert.ok(
        overflow.scrollWidth <= overflow.innerWidth + 1,
        `Horizontal overflow at 390px: scrollWidth=${overflow.scrollWidth} innerWidth=${overflow.innerWidth}`,
      );
      assert.deepEqual(errors, [], `Mobile browser errors: ${JSON.stringify(errors)}`);
    } finally {
      await context.close();
    }
  });
});
