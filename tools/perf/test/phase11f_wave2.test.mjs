// Browser verification suite for Phase 11F Wave 2:
//   1. Editable Data Grid (/docs/editable-grid) on desktop (1280x900):
//      virtualization bounds (< 300 DOM cells for 1,000+ rows x 16 cols),
//      keyboard nav latency, non-drag range selection (Shift+Arrows and extend
//      toggle), contextual action, pointer drag range selection, inline edit
//      (Escape cancel, invalid "-5" rejection alert, valid commit + latency),
//      sort preserving stable row ID focus/selection, scroll out & jump back,
//      and pinned left/right column alignment across horizontal scroll.
//   2. Editable Data Grid (/docs/editable-grid) on mobile touch (390x844):
//      virtualization bounds, zero horizontal page overflow, tap cell, toggle
//      extend mode.
//   3. Visual Workflow Editor (/workflow-editor) on desktop (1280x900):
//      live status semantics, palette click + keyboard node creation with
//      latency, Arrow key + pointer drag movement, valid port-click connection,
//      invalid typed connection rejection, atomic delete + Undo/Redo preserving
//      exact IDs with latency, snapshot export/load/invalid rejection, and
//      editor-local shortcut isolation while typing in inspector inputs.
//   4. Visual Workflow Editor (/workflow-editor) on mobile touch (390x844):
//      zero horizontal page overflow and tap node creation.
//
// Set DOCS_PUBLIC_DIR to point at a built docs public bundle. When unset and
// DOCS_REQUIRED is not set, probes only this checkout's mirror via
// tools/mirror.sh --path and skips cleanly for unit-only runs.

import assert from "node:assert/strict";
import path from "node:path";
import { after, before, describe, test } from "node:test";
import { fileURLToPath } from "node:url";
import { launchBrowser, serveDir } from "../../browser.mjs";
import { requireOrSkipBundle, resolveDocsBundle } from "../bundle_provenance.mjs";
import { attachErrorCollectors, waitForDocsReady } from "../workloads/common.mjs";

const THIS_DIR = path.dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = path.resolve(THIS_DIR, "../../..");
const MIRROR_SCRIPT = path.join(REPO_ROOT, "tools", "mirror.sh");

function emitMetrics(suite, payload) {
  console.log(`[phase11f-w2-metrics] ${JSON.stringify({ suite, ...payload })}`);
}

function roundMs(value) {
  return Math.round(value * 100) / 100;
}

function attrSelector(attr, value) {
  return `[${attr}="${String(value).replaceAll("\\", "\\\\").replaceAll('"', '\\"')}"]`;
}

async function openRoute(browser, origin, routePath, label, errors, readySelectors, options = {}) {
  const context = await browser.newContext({
    viewport: { width: 1280, height: 900 },
    hasTouch: false,
    isMobile: false,
    reducedMotion: "no-preference",
    ...options,
  });
  const page = await context.newPage();
  attachErrorCollectors(page, label, errors);
  await page.goto(`${origin}${routePath}`, { waitUntil: "domcontentloaded" });
  await waitForDocsReady(page, { expectMainEmbed: false, expectedReadyEmbeds: 0 });
  for (const selector of readySelectors) {
    await page.locator(selector).first().waitFor({ state: "visible", timeout: 15000 });
  }
  return { context, page };
}

async function waitRafs(page, count = 2) {
  await page.evaluate(
    (n) =>
      new Promise((resolve) => {
        let remaining = n;
        const step = () => {
          remaining -= 1;
          if (remaining <= 0) resolve();
          else requestAnimationFrame(step);
        };
        requestAnimationFrame(step);
      }),
    count,
  );
}

async function readGridViewportMetrics(page) {
  return page.evaluate(() => {
    const vp = document.querySelector('[data-example-role="interactive"] [data-testid="editable-grid-showcase"] [data-slot="editable-grid-viewport"]');
    if (!vp) return null;
    const domCellCount = document.querySelectorAll('[data-example-role="interactive"] [data-testid="editable-grid-showcase"] [data-slot="editable-grid-cell"]').length;
    return {
      role: vp.getAttribute("role"),
      ariaRowCount: Number.parseInt(vp.getAttribute("aria-rowcount") ?? "0", 10),
      ariaColCount: Number.parseInt(vp.getAttribute("aria-colcount") ?? "0", 10),
      ariaMultiSelectable: vp.getAttribute("aria-multiselectable"),
      hasMorphIsolate: vp.hasAttribute("data-morph-isolate"),
      renderedRows: Number.parseInt(vp.getAttribute("data-rendered-rows") ?? "0", 10),
      renderedCols: Number.parseInt(vp.getAttribute("data-rendered-cols") ?? "0", 10),
      renderedCells: Number.parseInt(vp.getAttribute("data-rendered-cells") ?? "0", 10),
      domCellCount,
      focusRowId: vp.getAttribute("data-focus-row-id"),
      focusColId: vp.getAttribute("data-focus-col-id"),
      selectionCount: Number.parseInt(vp.getAttribute("data-selection-count") ?? "0", 10),
      scrollTop: vp.scrollTop,
      scrollLeft: vp.scrollLeft,
      scrollWidth: vp.scrollWidth,
      clientWidth: vp.clientWidth,
    };
  });
}

async function getUncoveredVisibleCells(page, { onlyEditable = false, preferColId = null } = {}) {
  return page.evaluate(
    ({ editableOnly, colIdPref }) => {
      const vp = document.querySelector('[data-example-role="interactive"] [data-testid="editable-grid-showcase"] [data-slot="editable-grid-viewport"]');
      if (!vp) return [];
      const vpRect = vp.getBoundingClientRect();
      const header = document.querySelector('[data-example-role="interactive"] [data-testid="editable-grid-showcase"] [data-slot="editable-grid-header"]');
      const headerBottom = header ? header.getBoundingClientRect().bottom : vpRect.top;
      const pinnedLeftRight = Math.max(
        vpRect.left,
        ...[...document.querySelectorAll('[data-example-role="interactive"] [data-testid="editable-grid-showcase"] [data-slot="editable-grid-head"][data-pinned="left"]')].map(
          (el) => el.getBoundingClientRect().right,
        ),
      );
      const pinnedRightLeft = Math.min(
        vpRect.right,
        ...[...document.querySelectorAll('[data-example-role="interactive"] [data-testid="editable-grid-showcase"] [data-slot="editable-grid-head"][data-pinned="right"]')].map(
          (el) => el.getBoundingClientRect().left,
        ),
      );

      const cells = [...document.querySelectorAll('[data-example-role="interactive"] [data-testid="editable-grid-showcase"] [data-slot="editable-grid-cell"]')];
      const out = [];
      for (const el of cells) {
        const pinned = el.getAttribute("data-pinned") ?? "none";
        if (pinned !== "none") continue;
        if (editableOnly && el.getAttribute("aria-readonly") !== "false") continue;
        const rect = el.getBoundingClientRect();
        if (rect.width <= 0 || rect.height <= 0) continue;
        const cx = rect.left + rect.width / 2;
        const cy = rect.top + rect.height / 2;
        if (
          cx <= pinnedLeftRight + 2 ||
          cx >= pinnedRightLeft - 2 ||
          cy <= headerBottom + 2 ||
          cy >= vpRect.bottom - 2
        ) {
          continue;
        }
        const row = el.closest('[data-slot="editable-grid-row"]');
        const rowIdx = Number.parseInt(
          row?.getAttribute("aria-rowindex") ?? el.getAttribute("aria-rowindex") ?? "0",
          10,
        );
        const colIdx = Number.parseInt(el.getAttribute("aria-colindex") ?? "0", 10);
        out.push({
          rowId: el.getAttribute("data-row-id"),
          colId: el.getAttribute("data-col-id"),
          rowIdx,
          colIdx,
          readonly: el.getAttribute("aria-readonly"),
          text: el.textContent?.trim() ?? "",
          x: cx,
          y: cy,
          preferred: colIdPref != null && el.getAttribute("data-col-id") === colIdPref,
        });
      }
      out.sort((a, b) => a.y - b.y || a.x - b.x);
      return out;
    },
    { editableOnly: onlyEditable, colIdPref: preferColId },
  );
}

async function readWfMetrics(page) {
  return page.evaluate(() => {
    const el = document.querySelector('[data-testid="wf-ed-metrics"]');
    if (!el) return null;
    return {
      nodeCount: Number.parseInt(el.getAttribute("data-node-count") ?? "0", 10),
      edgeCount: Number.parseInt(el.getAttribute("data-edge-count") ?? "0", 10),
      undoDepth: Number.parseInt(el.getAttribute("data-undo-depth") ?? "0", 10),
      redoDepth: Number.parseInt(el.getAttribute("data-redo-depth") ?? "0", 10),
    };
  });
}

async function readWfGraphState(page) {
  return page.evaluate(() => {
    const nodes = [...document.querySelectorAll('[data-slot="workflow-editor-node"]')]
      .map((el) => ({
        id: el.getAttribute("data-node-id"),
        kind: el.getAttribute("data-node-kind"),
        x: el.getAttribute("data-x"),
        y: el.getAttribute("data-y"),
        selected: el.getAttribute("data-selected") === "true",
      }))
      .sort((a, b) => String(a.id).localeCompare(String(b.id)));
    const edges = [...document.querySelectorAll('[data-slot="workflow-editor-edge"]')]
      .map((el) => ({
        id: el.getAttribute("data-edge-id"),
        from: el.getAttribute("data-from"),
        to: el.getAttribute("data-to"),
      }))
      .sort((a, b) => String(a.id).localeCompare(String(b.id)));
    const ports = [...document.querySelectorAll('[data-slot="workflow-editor-port"]')].map((el) => {
      const rect = el.getBoundingClientRect();
      return {
        nodeId: el.getAttribute("data-node-id"),
        portId: el.getAttribute("data-port-id"),
        dir: el.getAttribute("data-port-dir"),
        type: el.getAttribute("data-port-type"),
        testid: el.getAttribute("data-testid"),
        visible: rect.width > 0 && rect.height > 0,
      };
    });
    return { nodes, edges, ports };
  });
}

async function findSafeNodeDragPoint(page, nodeId) {
  return page.evaluate((id) => {
    const node = document.querySelector(`[data-testid="wf-ed-node-${CSS.escape(id)}"]`);
    if (!node) return null;
    const rect = node.getBoundingClientRect();
    const candidates = [
      { x: rect.left + rect.width * 0.5, y: rect.top + Math.min(18, rect.height * 0.28) },
      { x: rect.left + rect.width * 0.5, y: rect.top + rect.height * 0.5 },
      { x: rect.left + rect.width * 0.35, y: rect.top + rect.height * 0.5 },
    ];
    for (const pt of candidates) {
      const hit = document.elementFromPoint(pt.x, pt.y);
      if (hit && !hit.closest('[data-slot="workflow-editor-port"]') && node.contains(hit)) {
        return pt;
      }
    }
    return candidates[1];
  }, nodeId);
}

function createsCycle(edges, fromNodeId, toNodeId) {
  if (fromNodeId === toNodeId) return true;
  const adj = new Map();
  for (const edge of edges) {
    const src = String(edge.from ?? "").split(":")[0];
    const dst = String(edge.to ?? "").split(":")[0];
    if (!src || !dst) continue;
    if (!adj.has(src)) adj.set(src, []);
    adj.get(src).push(dst);
  }
  const visited = new Set([toNodeId]);
  const stack = [toNodeId];
  while (stack.length > 0) {
    const cur = stack.pop();
    if (cur === fromNodeId) return true;
    for (const next of adj.get(cur) ?? []) {
      if (!visited.has(next)) {
        visited.add(next);
        stack.push(next);
      }
    }
  }
  return false;
}

describe("Phase 11F Wave 2 — Editable Data Grid & Visual Workflow Editor", () => {
  let docsBundle = null;
  let server = null;
  let browser = null;

  before(async () => {
    docsBundle = resolveDocsBundle({ mirrorScript: MIRROR_SCRIPT });
    if (!docsBundle) return;
    console.log(
      `[phase11f_wave2] bundle=${docsBundle.dir} source=${docsBundle.source} host=${docsBundle.hostWasmSha256} embed=${docsBundle.embedWasmSha256}`,
    );
    server = await serveDir(docsBundle.dir);
    browser = await launchBrowser();
  });

  after(async () => {
    await browser?.close();
    await server?.close();
  });

  test("Suite 1: Editable Data Grid (/docs/editable-grid) desktop workflows", async (t) => {
    if (requireOrSkipBundle(t, docsBundle)) return;
    const errors = [];
    const { context, page } = await openRoute(
      browser,
      server.origin,
      "/docs/editable-grid",
      "grid-desktop",
      errors,
      [
        '[data-example-role="interactive"] [data-testid="editable-grid-showcase"]',
        '[data-slot="editable-grid-viewport"]',
        '[data-slot="editable-grid-cell"]',
      ],
    );
    try {
      // 1. Virtualization & ARIA grid contract.
      const initial = await readGridViewportMetrics(page);
      assert.ok(initial, "editable-grid viewport missing");
      assert.equal(initial.role, "grid");
      assert.equal(initial.hasMorphIsolate, true, "viewport must declare data-morph-isolate");
      assert.equal(initial.ariaMultiSelectable, "true");
      assert.ok(
        initial.ariaRowCount >= 1000,
        `expected >= 1000 logical rows, got aria-rowcount=${initial.ariaRowCount}`,
      );
      assert.equal(initial.ariaColCount, 16, `expected 16 columns, got ${initial.ariaColCount}`);
      assert.ok(
        initial.domCellCount > 0 && initial.domCellCount < 300,
        `expected < 300 DOM cells, got ${initial.domCellCount}`,
      );
      assert.ok(
        initial.renderedRows > 0 &&
          initial.renderedCols > 0 &&
          initial.renderedCells > 0 &&
          initial.renderedCells < 300,
        `unexpected rendered bounds: ${JSON.stringify(initial)}`,
      );
      assert.equal(
        initial.domCellCount,
        initial.renderedCells,
        `DOM cell count (${initial.domCellCount}) must match data-rendered-cells (${initial.renderedCells})`,
      );
      await page.locator('[data-example-role="interactive"] [data-testid="grid-metrics-hud"]').waitFor({ state: "visible" });
      await page.locator('[data-example-role="interactive"] [data-testid="editable-grid-showcase"] [data-slot="editable-grid-context-bar"]').waitFor({ state: "visible" });

      // 2. Keyboard navigation latency across 4 Arrow moves.
      const visibleCells = await getUncoveredVisibleCells(page);
      assert.ok(visibleCells.length >= 4, "expected at least 4 uncovered visible grid cells");
      const anchor = visibleCells[0];
      const anchorLoc = page.locator(
        `[data-example-role="interactive"] [data-testid="editable-grid-showcase"] [data-slot="editable-grid-cell"]${attrSelector("data-row-id", anchor.rowId)}${attrSelector("data-col-id", anchor.colId)}`,
      );
      await anchorLoc.click();
      await page.waitForFunction(
        ({ r, c }) => {
          const vp = document.querySelector('[data-example-role="interactive"] [data-testid="editable-grid-showcase"] [data-slot="editable-grid-viewport"]');
          return (
            vp?.getAttribute("data-focus-row-id") === r &&
            vp?.getAttribute("data-focus-col-id") === c
          );
        },
        { r: anchor.rowId, c: anchor.colId },
      );

      const navLatenciesMs = [];
      let prevFocus = { r: anchor.rowId, c: anchor.colId };
      for (const key of ["ArrowRight", "ArrowDown", "ArrowRight", "ArrowDown"]) {
        const t0 = performance.now();
        await page.keyboard.press(key);
        await page.waitForFunction(
          ({ r, c }) => {
            const vp = document.querySelector('[data-example-role="interactive"] [data-testid="editable-grid-showcase"] [data-slot="editable-grid-viewport"]');
            if (!vp) return false;
            return (
              vp.getAttribute("data-focus-row-id") !== r ||
              vp.getAttribute("data-focus-col-id") !== c
            );
          },
          prevFocus,
        );
        navLatenciesMs.push(roundMs(performance.now() - t0));
        const next = await readGridViewportMetrics(page);
        prevFocus = { r: next.focusRowId, c: next.focusColId };
      }

      // 3. Non-drag range selection: Shift+Arrows, then extend toggle without Shift, then contextual action.
      await anchorLoc.click();
      await page.waitForFunction(
        ({ r, c }) => {
          const vp = document.querySelector('[data-example-role="interactive"] [data-testid="editable-grid-showcase"] [data-slot="editable-grid-viewport"]');
          return (
            vp?.getAttribute("data-focus-row-id") === r &&
            vp?.getAttribute("data-focus-col-id") === c &&
            vp?.getAttribute("data-selection-count") === "1"
          );
        },
        { r: anchor.rowId, c: anchor.colId },
      );

      let shiftPrev = { r: anchor.rowId, c: anchor.colId };
      for (const chord of ["Shift+ArrowDown", "Shift+ArrowRight"]) {
        await page.keyboard.press(chord);
        await page.waitForFunction(
          ({ r, c }) => {
            const vp = document.querySelector('[data-example-role="interactive"] [data-testid="editable-grid-showcase"] [data-slot="editable-grid-viewport"]');
            return (
              vp?.getAttribute("data-focus-row-id") !== r ||
              vp?.getAttribute("data-focus-col-id") !== c
            );
          },
          shiftPrev,
        );
        const cur = await readGridViewportMetrics(page);
        shiftPrev = { r: cur.focusRowId, c: cur.focusColId };
      }
      const shiftSel = await readGridViewportMetrics(page);
      assert.ok(
        shiftSel.selectionCount > 1,
        `expected Shift+Arrows selection > 1, got ${shiftSel.selectionCount}`,
      );
      await page.locator('[data-example-role="interactive"] [data-testid="editable-grid-showcase"] [data-slot="editable-grid-selection-summary"]').waitFor({ state: "visible" });

      // Reset to single cell and exercise extend toggle without Shift.
      await anchorLoc.click();
      await page.waitForFunction(() => {
        const vp = document.querySelector('[data-example-role="interactive"] [data-testid="editable-grid-showcase"] [data-slot="editable-grid-viewport"]');
        return vp?.getAttribute("data-selection-count") === "1";
      });
      const extendToggle = page.locator('[data-example-role="interactive"] [data-testid="editable-grid-showcase"] [data-slot="editable-grid-extend-toggle"]');
      assert.equal(await extendToggle.getAttribute("aria-pressed"), "false");
      await extendToggle.click();
      await page.waitForFunction(
        () =>
          document
            .querySelector('[data-example-role="interactive"] [data-testid="editable-grid-showcase"] [data-slot="editable-grid-extend-toggle"]')
            ?.getAttribute("aria-pressed") === "true",
      );

      let extPrev = { r: anchor.rowId, c: anchor.colId };
      for (const key of ["ArrowDown", "ArrowRight"]) {
        await page.keyboard.press(key);
        await page.waitForFunction(
          ({ r, c }) => {
            const vp = document.querySelector('[data-example-role="interactive"] [data-testid="editable-grid-showcase"] [data-slot="editable-grid-viewport"]');
            return (
              vp?.getAttribute("data-focus-row-id") !== r ||
              vp?.getAttribute("data-focus-col-id") !== c
            );
          },
          extPrev,
        );
        const cur = await readGridViewportMetrics(page);
        extPrev = { r: cur.focusRowId, c: cur.focusColId };
      }
      const extendSel = await readGridViewportMetrics(page);
      assert.ok(
        extendSel.selectionCount > 1,
        `expected extend-mode selection > 1 without Shift, got ${extendSel.selectionCount}`,
      );

      await extendToggle.click();
      await page.waitForFunction(
        () =>
          document
            .querySelector('[data-example-role="interactive"] [data-testid="editable-grid-showcase"] [data-slot="editable-grid-extend-toggle"]')
            ?.getAttribute("aria-pressed") === "false",
      );

      const lastActionEl = page.locator('[data-example-role="interactive"] [data-testid="grid-last-action"]');
      const lastActionBefore = (await lastActionEl.textContent())?.trim() ?? "";
      const actionBtn = page.locator('[data-example-role="interactive"] [data-testid="editable-grid-showcase"] [data-slot="editable-grid-action"]').first();
      await actionBtn.waitFor({ state: "visible" });
      await actionBtn.click();
      await page.waitForFunction(
        (prev) => {
          const text = document.querySelector('[data-example-role="interactive"] [data-testid="grid-last-action"]')?.textContent?.trim() ?? "";
          return text.length > 0 && text !== prev;
        },
        lastActionBefore,
      );
      const lastActionAfter = (await lastActionEl.textContent())?.trim() ?? "";
      assert.notEqual(lastActionAfter, lastActionBefore);

      // 4. Pointer drag range selection across diagonal uncovered cells.
      const dragCandidates = await getUncoveredVisibleCells(page);
      const dragStart = dragCandidates[0];
      const dragEnd = dragCandidates.find(
        (c) =>
          c.rowId !== dragStart.rowId &&
          c.colId !== dragStart.colId &&
          Math.abs(c.y - dragStart.y) >= 24 &&
          Math.abs(c.x - dragStart.x) >= 40,
      );
      assert.ok(dragEnd, "could not find diagonally separated visible cells for drag selection");

      await page
        .locator(
          `[data-example-role="interactive"] [data-testid="editable-grid-showcase"] [data-slot="editable-grid-cell"]${attrSelector("data-row-id", dragStart.rowId)}${attrSelector("data-col-id", dragStart.colId)}`,
        )
        .click();
      await page.waitForFunction(() => {
        const vp = document.querySelector('[data-example-role="interactive"] [data-testid="editable-grid-showcase"] [data-slot="editable-grid-viewport"]');
        return vp?.getAttribute("data-selection-count") === "1";
      });
      await page.mouse.move(dragStart.x, dragStart.y);
      await page.mouse.down();
      await page.mouse.move(dragEnd.x, dragEnd.y, { steps: 6 });
      await page.mouse.up();
      await page.waitForFunction(() => {
        const vp = document.querySelector('[data-example-role="interactive"] [data-testid="editable-grid-showcase"] [data-slot="editable-grid-viewport"]');
        return Number.parseInt(vp?.getAttribute("data-selection-count") ?? "0", 10) > 1;
      });
      const dragSel = await readGridViewportMetrics(page);
      assert.ok(dragSel.selectionCount > 1);

      // 5. Inline editing on numeric qty column: Escape cancel, invalid "-5", valid commit "777".
      let qtyCells = await getUncoveredVisibleCells(page, {
        onlyEditable: true,
        preferColId: "qty",
      });
      let targetCell = qtyCells.find((c) => c.colId === "qty");
      if (!targetCell) {
        const qtyHeader = page.locator('[data-example-role="interactive"] [data-testid="editable-grid-showcase"] [data-slot="editable-grid-head"][data-col-id="qty"]');
        if ((await qtyHeader.count()) > 0) {
          await qtyHeader.scrollIntoViewIfNeeded();
          await waitRafs(page, 2);
          qtyCells = await getUncoveredVisibleCells(page, {
            onlyEditable: true,
            preferColId: "qty",
          });
          targetCell = qtyCells.find((c) => c.colId === "qty");
        }
      }
      if (!targetCell) {
        // Fallback to any matching editable numeric-looking cell if qty is named differently.
        const anyQty = await page.evaluate(() => {
          const el = [...document.querySelectorAll('[data-example-role="interactive"] [data-testid="editable-grid-showcase"] [data-slot="editable-grid-cell"][aria-readonly="false"]')].find(
            (c) => /qty|quantity|shares|units/i.test(c.getAttribute("data-col-id") ?? ""),
          );
          if (!el) return null;
          return {
            rowId: el.getAttribute("data-row-id"),
            colId: el.getAttribute("data-col-id"),
            text: el.textContent?.trim() ?? "",
          };
        });
        targetCell = anyQty ?? qtyCells[0];
      }
      assert.ok(targetCell, "expected an editable qty cell in the grid");

      const editedRowId = targetCell.rowId;
      const editedColId = targetCell.colId;
      const editCellLoc = page.locator(
        `[data-example-role="interactive"] [data-testid="editable-grid-showcase"] [data-slot="editable-grid-cell"]${attrSelector("data-row-id", editedRowId)}${attrSelector("data-col-id", editedColId)}`,
      );
      await editCellLoc.scrollIntoViewIfNeeded();
      await waitRafs(page, 2);
      await editCellLoc.click();
      await page.waitForFunction(
        ({ r, c }) => {
          const vp = document.querySelector('[data-example-role="interactive"] [data-testid="editable-grid-showcase"] [data-slot="editable-grid-viewport"]');
          return (
            vp?.getAttribute("data-focus-row-id") === r &&
            vp?.getAttribute("data-focus-col-id") === c
          );
        },
        { r: editedRowId, c: editedColId },
      );
      const originalValue = (await editCellLoc.textContent())?.trim() ?? "";
      const editorLoc = page.locator('[data-example-role="interactive"] [data-testid="editable-grid-showcase"] input[data-slot="editable-grid-editor"]');
      const errorLoc = page.locator('[data-example-role="interactive"] [data-testid="editable-grid-showcase"] [data-slot="editable-grid-error"][role="alert"]');

      // 5a. Open via F2, type temporary text, cancel via Escape.
      await page.keyboard.press("F2");
      await editorLoc.waitFor({ state: "visible", timeout: 5000 });
      await editorLoc.fill("99999");
      await page.keyboard.press("Escape");
      await editorLoc.waitFor({ state: "hidden", timeout: 5000 });
      assert.equal(await editCellLoc.getAttribute("data-editing"), "false");
      assert.equal((await editCellLoc.textContent())?.trim() ?? "", originalValue);

      // 5b. Open via double-click, submit invalid "-5", verify alert + draft preserved, cancel via Escape.
      await editCellLoc.dblclick();
      await editorLoc.waitFor({ state: "visible", timeout: 5000 });
      await editorLoc.fill("-5");
      await page.keyboard.press("Enter");
      await errorLoc.waitFor({ state: "visible", timeout: 5000 });
      assert.equal(await editorLoc.isVisible(), true, "editor must stay open after invalid Enter");
      assert.equal(await editorLoc.getAttribute("aria-invalid"), "true");
      assert.equal(await editorLoc.inputValue(), "-5", "invalid draft must be preserved");
      assert.equal(await editCellLoc.getAttribute("data-invalid"), "true");
      await page.keyboard.press("Escape");
      await editorLoc.waitFor({ state: "hidden", timeout: 5000 });
      assert.equal((await editCellLoc.textContent())?.trim() ?? "", originalValue);

      // 5c. Open via F2, commit valid "777", measure commit latency.
      await page.keyboard.press("F2");
      await editorLoc.waitFor({ state: "visible", timeout: 5000 });
      await editorLoc.fill("777");
      const tCommit0 = performance.now();
      await page.keyboard.press("Enter");
      await editorLoc.waitFor({ state: "hidden", timeout: 5000 });
      await page.waitForFunction(
        ({ r, c, expected }) => {
          const cell = document.querySelector(
            `[data-example-role="interactive"] [data-testid="editable-grid-showcase"] [data-slot="editable-grid-cell"][data-row-id="${CSS.escape(r)}"][data-col-id="${CSS.escape(c)}"]`,
          );
          return cell?.textContent?.trim() === expected;
        },
        { r: editedRowId, c: editedColId, expected: "777" },
      );
      const editCommitLatencyMs = roundMs(performance.now() - tCommit0);
      assert.equal((await editCellLoc.textContent())?.trim(), "777");
      const lastCommitText = (await page.locator('[data-example-role="interactive"] [data-testid="grid-last-commit"]').textContent())?.trim() ?? "";
      assert.ok(
        lastCommitText.length > 0 &&
          (lastCommitText.includes(editedRowId) || lastCommitText.includes("777")),
        `expected grid-last-commit to mention row ID "${editedRowId}" or "777", got "${lastCommitText}"`,
      );

      // 6. Sort while preserving edited row focus against stable data-row-id.
      const sortBtnInfo = await page.evaluate((avoidCol) => {
        const btns = [...document.querySelectorAll('[data-example-role="interactive"] [data-testid="editable-grid-showcase"] [data-slot="editable-grid-sort-btn"]')];
        const chosen =
          btns.find((b) => b.getAttribute("data-col-id") !== avoidCol) ?? btns[0] ?? null;
        if (!chosen) return null;
        const colId = chosen.getAttribute("data-col-id");
        const head = chosen.closest('[data-slot="editable-grid-head"]');
        return { colId, sortBefore: head?.getAttribute("aria-sort") ?? "none" };
      }, editedColId);
      assert.ok(sortBtnInfo, "expected at least one sortable column button");
      await page
        .locator(`[data-example-role="interactive"] [data-testid="editable-grid-showcase"] [data-slot="editable-grid-sort-btn"]${attrSelector("data-col-id", sortBtnInfo.colId)}`)
        .click();
      await page.waitForFunction(
        ({ colId, before }) => {
          const head = document.querySelector(
            `[data-example-role="interactive"] [data-testid="editable-grid-showcase"] [data-slot="editable-grid-head"][data-col-id="${CSS.escape(colId)}"]`,
          );
          const now = head?.getAttribute("aria-sort") ?? "none";
          return now !== before;
        },
        { colId: sortBtnInfo.colId, before: sortBtnInfo.sortBefore },
      );
      const afterSort = await readGridViewportMetrics(page);
      assert.equal(
        afterSort.focusRowId,
        editedRowId,
        `sort dropped focus row stability: expected ${editedRowId}, got ${afterSort.focusRowId}`,
      );
      assert.equal(afterSort.focusColId, editedColId);
      assert.ok(afterSort.selectionCount >= 1);

      // 7. Scroll edited row out of viewport and jump back to confirm value persistence.
      await page.locator('[data-example-role="interactive"] [data-testid="grid-scroll-mid"]').click();
      await page.waitForFunction(() => {
        const vp = document.querySelector('[data-example-role="interactive"] [data-testid="editable-grid-showcase"] [data-slot="editable-grid-viewport"]');
        return vp && vp.scrollTop > 100;
      });
      await waitRafs(page, 2);
      const midScroll = await readGridViewportMetrics(page);
      assert.ok(midScroll.scrollTop > 100);
      assert.ok(midScroll.domCellCount > 0 && midScroll.domCellCount < 300);
      const editedRowVirtualizedOut = await page.evaluate(
        (r) =>
          document.querySelector(
            `[data-example-role="interactive"] [data-testid="editable-grid-showcase"] [data-slot="editable-grid-row"][data-row-id="${CSS.escape(r)}"]`,
          ) == null,
        editedRowId,
      );

      await page.locator('[data-example-role="interactive"] [data-testid="grid-jump-focus"]').click();
      await page.waitForFunction(
        ({ r, c }) => {
          const cell = document.querySelector(
            `[data-example-role="interactive"] [data-testid="editable-grid-showcase"] [data-slot="editable-grid-cell"][data-row-id="${CSS.escape(r)}"][data-col-id="${CSS.escape(c)}"]`,
          );
          return cell?.textContent?.trim() === "777";
        },
        { r: editedRowId, c: editedColId },
      );

      await page.locator('[data-example-role="interactive"] [data-testid="grid-scroll-top"]').click();
      await page.waitForFunction(() => {
        const vp = document.querySelector('[data-example-role="interactive"] [data-testid="editable-grid-showcase"] [data-slot="editable-grid-viewport"]');
        return vp && vp.scrollTop <= 5;
      });

      // 8. Pinned left/right column alignment across horizontal scroll.
      await page.evaluate(() => {
        const vp = document.querySelector('[data-example-role="interactive"] [data-testid="editable-grid-showcase"] [data-slot="editable-grid-viewport"]');
        if (vp) vp.scrollLeft = 0;
      });
      await waitRafs(page, 2);

      const pinnedPair = await page.evaluate(() => {
        const pickCol = (side) => {
          const heads = [
            ...document.querySelectorAll(`[data-example-role="interactive"] [data-testid="editable-grid-showcase"] [data-slot="editable-grid-head"][data-pinned="${side}"]`),
          ];
          const preferred =
            heads.find((h) => h.getAttribute("data-pin-edge") === side) ??
            (side === "right" ? heads.at(-1) : heads[0]);
          if (!preferred) return null;
          const colId = preferred.getAttribute("data-col-id");
          const cell = document.querySelector(
            `[data-example-role="interactive"] [data-testid="editable-grid-showcase"] [data-slot="editable-grid-cell"][data-pinned="${side}"][data-col-id="${CSS.escape(colId)}"]`,
          );
          return cell ? colId : null;
        };
        return { leftColId: pickCol("left"), rightColId: pickCol("right") };
      });
      assert.ok(pinnedPair.leftColId, "expected a pinned-left header and body cell");
      assert.ok(pinnedPair.rightColId, "expected a pinned-right header and body cell");

      const measurePinned = () =>
        page.evaluate(({ leftColId, rightColId }) => {
          const vp = document.querySelector('[data-example-role="interactive"] [data-testid="editable-grid-showcase"] [data-slot="editable-grid-viewport"]');
          const lHead = document.querySelector(
            `[data-example-role="interactive"] [data-testid="editable-grid-showcase"] [data-slot="editable-grid-head"][data-col-id="${CSS.escape(leftColId)}"]`,
          );
          const lCell = document.querySelector(
            `[data-example-role="interactive"] [data-testid="editable-grid-showcase"] [data-slot="editable-grid-cell"][data-col-id="${CSS.escape(leftColId)}"]`,
          );
          const rHead = document.querySelector(
            `[data-example-role="interactive"] [data-testid="editable-grid-showcase"] [data-slot="editable-grid-head"][data-col-id="${CSS.escape(rightColId)}"]`,
          );
          const rCell = document.querySelector(
            `[data-example-role="interactive"] [data-testid="editable-grid-showcase"] [data-slot="editable-grid-cell"][data-col-id="${CSS.escape(rightColId)}"]`,
          );
          return {
            scrollLeft: vp?.scrollLeft ?? 0,
            headLeft: lHead?.getBoundingClientRect().left ?? NaN,
            cellLeft: lCell?.getBoundingClientRect().left ?? NaN,
            headRight: rHead?.getBoundingClientRect().right ?? NaN,
            cellRight: rCell?.getBoundingClientRect().right ?? NaN,
            domCellCount: document.querySelectorAll('[data-example-role="interactive"] [data-testid="editable-grid-showcase"] [data-slot="editable-grid-cell"]').length,
          };
        }, pinnedPair);

      const pinBefore = await measurePinned();
      await page.evaluate(() => {
        const vp = document.querySelector('[data-example-role="interactive"] [data-testid="editable-grid-showcase"] [data-slot="editable-grid-viewport"]');
        if (vp) vp.scrollLeft = 400;
      });
      await waitRafs(page, 3);
      const pinAfter = await measurePinned();
      assert.ok(pinAfter.scrollLeft > 0, `expected horizontal scroll > 0, got ${pinAfter.scrollLeft}`);
      assert.ok(pinAfter.domCellCount > 0 && pinAfter.domCellCount < 300);
      assert.ok(
        Math.abs(pinBefore.headLeft - pinBefore.cellLeft) <= 2,
        `pinned-left misaligned before scroll: head=${pinBefore.headLeft} cell=${pinBefore.cellLeft}`,
      );
      assert.ok(
        Math.abs(pinAfter.headLeft - pinAfter.cellLeft) <= 2,
        `pinned-left misaligned after scroll: head=${pinAfter.headLeft} cell=${pinAfter.cellLeft}`,
      );
      assert.ok(
        Math.abs(pinAfter.headLeft - pinBefore.headLeft) <= 2,
        `pinned-left drifted on scroll: before=${pinBefore.headLeft} after=${pinAfter.headLeft}`,
      );
      assert.ok(
        Math.abs(pinBefore.headRight - pinBefore.cellRight) <= 2,
        `pinned-right misaligned before scroll: head=${pinBefore.headRight} cell=${pinBefore.cellRight}`,
      );
      assert.ok(
        Math.abs(pinAfter.headRight - pinAfter.cellRight) <= 2,
        `pinned-right misaligned after scroll: head=${pinAfter.headRight} cell=${pinAfter.cellRight}`,
      );
      assert.ok(
        Math.abs(pinAfter.headRight - pinBefore.headRight) <= 2,
        `pinned-right drifted on scroll: before=${pinBefore.headRight} after=${pinAfter.headRight}`,
      );

      const avgNavMs = roundMs(
        navLatenciesMs.reduce((acc, v) => acc + v, 0) / navLatenciesMs.length,
      );
      emitMetrics("editable-grid-desktop", {
        ariaRowCount: initial.ariaRowCount,
        ariaColCount: initial.ariaColCount,
        renderedRows: initial.renderedRows,
        renderedCols: initial.renderedCols,
        renderedCells: initial.renderedCells,
        domCellCount: initial.domCellCount,
        navLatenciesMs,
        navAvgMs: avgNavMs,
        navMaxMs: Math.max(...navLatenciesMs),
        shiftSelectionCount: shiftSel.selectionCount,
        extendSelectionCount: extendSel.selectionCount,
        dragSelectionCount: dragSel.selectionCount,
        lastActionAfter,
        editedRowId,
        editedColId,
        editCommitLatencyMs,
        lastCommitText,
        midScrollTop: Math.round(midScroll.scrollTop),
        editedRowVirtualizedOut,
        pinnedScrollLeft: Math.round(pinAfter.scrollLeft),
        pinnedLeftDriftPx: roundMs(Math.abs(pinAfter.headLeft - pinBefore.headLeft)),
        pinnedRightDriftPx: roundMs(Math.abs(pinAfter.headRight - pinBefore.headRight)),
      });
    } finally {
      await context.close();
    }
    assert.equal(errors.length, 0, `Unexpected runtime errors: ${errors.join(" | ")}`);
  });

  test("Suite 2: Editable Data Grid (/docs/editable-grid) mobile touch (390x844)", async (t) => {
    if (requireOrSkipBundle(t, docsBundle)) return;
    const errors = [];
    const { context, page } = await openRoute(
      browser,
      server.origin,
      "/docs/editable-grid",
      "grid-mobile",
      errors,
      [
        '[data-example-role="interactive"] [data-testid="editable-grid-showcase"]',
        '[data-slot="editable-grid-viewport"]',
        '[data-slot="editable-grid-cell"]',
      ],
      {
        viewport: { width: 390, height: 844 },
        hasTouch: true,
        isMobile: true,
      },
    );
    try {
      const metrics = await readGridViewportMetrics(page);
      assert.ok(metrics.domCellCount > 0 && metrics.domCellCount < 300);

      const overflow = await page.evaluate(() => ({
        scrollWidth: document.documentElement.scrollWidth,
        innerWidth: window.innerWidth,
      }));
      const hasOverflow = overflow.scrollWidth > overflow.innerWidth + 1;
      assert.equal(
        hasOverflow,
        false,
        `mobile editable-grid overflowed: scrollWidth=${overflow.scrollWidth} innerWidth=${overflow.innerWidth}`,
      );

      const cell = page.locator('[data-example-role="interactive"] [data-testid="editable-grid-showcase"] [data-slot="editable-grid-cell"]').first();
      await cell.tap();
      await page.waitForFunction(() => {
        const vp = document.querySelector('[data-example-role="interactive"] [data-testid="editable-grid-showcase"] [data-slot="editable-grid-viewport"]');
        return Boolean(vp?.getAttribute("data-focus-row-id"));
      });
      const extendToggle = page.locator('[data-example-role="interactive"] [data-testid="editable-grid-showcase"] [data-slot="editable-grid-extend-toggle"]');
      await extendToggle.tap();
      await page.waitForFunction(
        () =>
          document
            .querySelector('[data-example-role="interactive"] [data-testid="editable-grid-showcase"] [data-slot="editable-grid-extend-toggle"]')
            ?.getAttribute("aria-pressed") === "true",
      );

      emitMetrics("editable-grid-mobile", {
        renderedCells: metrics.renderedCells,
        domCellCount: metrics.domCellCount,
        scrollWidth: overflow.scrollWidth,
        innerWidth: overflow.innerWidth,
        horizontalOverflow: hasOverflow,
      });
    } finally {
      await context.close();
    }
    assert.equal(errors.length, 0, `Unexpected runtime errors: ${errors.join(" | ")}`);
  });

  test("Suite 3: Visual Workflow Editor (/workflow-editor) desktop workflows", async (t) => {
    if (requireOrSkipBundle(t, docsBundle)) return;
    const errors = [];
    const { context, page } = await openRoute(
      browser,
      server.origin,
      "/workflow-editor",
      "wf-desktop",
      errors,
      ['[data-testid="workflow-editor-root"]', '[data-testid="wf-ed-canvas"]'],
    );
    try {
      const root = page.locator('[data-testid="workflow-editor-root"]');
      const canvas = page.locator('[data-testid="wf-ed-canvas"]');
      const liveStatus = page.locator('[data-testid="wf-ed-live-status"]');
      const errorAlert = page.locator('[data-testid="wf-ed-error"][role="alert"]');

      assert.equal(await root.getAttribute("data-slot"), "workflow-editor");
      assert.equal(await canvas.getAttribute("data-slot"), "workflow-editor-canvas");
      assert.equal(await canvas.getAttribute("tabindex"), "0");
      assert.equal(await liveStatus.getAttribute("role"), "status");
      assert.equal(await liveStatus.getAttribute("aria-live"), "polite");

      const init = await readWfMetrics(page);
      assert.ok(init && init.nodeCount > 0, `unexpected initial metrics: ${JSON.stringify(init)}`);

      // 1. Node creation via palette button click + keyboard shortcut "2" (Transform).
      const beforeKinds = await page.evaluate(() => ({
        notify: document.querySelectorAll('[data-slot="workflow-editor-node"][data-node-kind="notify"]').length,
        transform: document.querySelectorAll('[data-slot="workflow-editor-node"][data-node-kind="transform"]').length,
      }));
      const tAddClick0 = performance.now();
      await page.locator('[data-testid="wf-ed-add-notify"]').click();
      await page.waitForFunction(
        (expected) =>
          Number.parseInt(
            document.querySelector('[data-testid="wf-ed-metrics"]')?.getAttribute("data-node-count") ?? "0",
            10,
          ) === expected,
        init.nodeCount + 1,
      );
      const addClickLatencyMs = roundMs(performance.now() - tAddClick0);

      await canvas.focus();
      const tAddKey0 = performance.now();
      await page.keyboard.press("2");
      await page.waitForFunction(
        (expected) =>
          Number.parseInt(
            document.querySelector('[data-testid="wf-ed-metrics"]')?.getAttribute("data-node-count") ?? "0",
            10,
          ) === expected,
        init.nodeCount + 2,
      );
      const addKeyLatencyMs = roundMs(performance.now() - tAddKey0);

      const afterKinds = await page.evaluate(() => ({
        notify: document.querySelectorAll('[data-slot="workflow-editor-node"][data-node-kind="notify"]').length,
        transform: document.querySelectorAll('[data-slot="workflow-editor-node"][data-node-kind="transform"]').length,
      }));
      assert.equal(afterKinds.notify, beforeKinds.notify + 1);
      assert.equal(afterKinds.transform, beforeKinds.transform + 1);

      // 2. Move selected node via Arrow keys AND pointer drag (+60, +30).
      let state = await readWfGraphState(page);
      let moveNode = state.nodes.find((n) => n.selected) ?? state.nodes.at(-1);
      assert.ok(moveNode, "expected a node to move");
      const x0 = Number(moveNode.x);
      const y0 = Number(moveNode.y);

      await canvas.focus();
      await page.keyboard.press("ArrowRight");
      await page.waitForFunction(
        ({ id, prevX }) => {
          const el = document.querySelector(`[data-testid="wf-ed-node-${CSS.escape(id)}"]`);
          return el && Number(el.getAttribute("data-x")) !== prevX;
        },
        { id: moveNode.id, prevX: x0 },
      );
      await page.keyboard.press("Shift+ArrowDown");
      await page.waitForFunction(
        ({ id, prevY }) => {
          const el = document.querySelector(`[data-testid="wf-ed-node-${CSS.escape(id)}"]`);
          return el && Number(el.getAttribute("data-y")) !== prevY;
        },
        { id: moveNode.id, prevY: y0 },
      );

      state = await readWfGraphState(page);
      const afterKeys = state.nodes.find((n) => n.id === moveNode.id);
      const xAfterKeys = Number(afterKeys.x);
      const yAfterKeys = Number(afterKeys.y);
      assert.notEqual(xAfterKeys, x0, "ArrowRight did not move node data-x");
      assert.notEqual(yAfterKeys, y0, "Shift+ArrowDown did not move node data-y");

      await page.locator(`[data-testid="wf-ed-node-${moveNode.id}"] .wf-ed-node-header`).scrollIntoViewIfNeeded();
      await waitRafs(page, 2);
      const dragPt = await findSafeNodeDragPoint(page, moveNode.id);
      assert.ok(dragPt, `could not compute safe drag point for node ${moveNode.id}`);
      await page.mouse.move(dragPt.x, dragPt.y);
      await page.mouse.down();
      await page.mouse.move(dragPt.x + 60, dragPt.y + 30, { steps: 6 });
      await page.mouse.up();
      await page.waitForFunction(
        ({ id, prevX, prevY }) => {
          const el = document.querySelector(`[data-testid="wf-ed-node-${CSS.escape(id)}"]`);
          if (!el) return false;
          return Number(el.getAttribute("data-x")) !== prevX || Number(el.getAttribute("data-y")) !== prevY;
        },
        { id: moveNode.id, prevX: xAfterKeys, prevY: yAfterKeys },
      );
      state = await readWfGraphState(page);
      const afterDrag = state.nodes.find((n) => n.id === moveNode.id);
      assert.ok(
        Number(afterDrag.x) > xAfterKeys && Number(afterDrag.y) > yAfterKeys,
        `expected drag (+60,+30) to increase coords from (${xAfterKeys},${yAfterKeys}), got (${afterDrag.x},${afterDrag.y})`,
      );

      // 3. Valid connection via port clicks using matching data-port-type without cycles.
      const beforeConnect = await readWfMetrics(page);
      const outPorts = state.ports.filter((p) => p.dir === "out" && p.visible);
      const inPorts = state.ports.filter((p) => p.dir === "in" && p.visible);
      let validPair = null;
      for (const outP of outPorts) {
        for (const inP of inPorts) {
          if (outP.nodeId === inP.nodeId || outP.type !== inP.type) continue;
          const from = `${outP.nodeId}:${outP.portId}`;
          const to = `${inP.nodeId}:${inP.portId}`;
          if (state.edges.some((e) => e.from === from && e.to === to)) continue;
          if (createsCycle(state.edges, outP.nodeId, inP.nodeId)) continue;
          validPair = { outP, inP, from, to };
          break;
        }
        if (validPair) break;
      }
      assert.ok(validPair, "expected an unconnected type-compatible acyclic port pair");

      await page.locator(`[data-testid="${validPair.outP.testid}"]`).click();
      await page.locator(`[data-testid="${validPair.inP.testid}"]`).click();
      await page.waitForFunction(
        (expected) =>
          Number.parseInt(
            document.querySelector('[data-testid="wf-ed-metrics"]')?.getAttribute("data-edge-count") ?? "0",
            10,
          ) === expected,
        beforeConnect.edgeCount + 1,
      );
      state = await readWfGraphState(page);
      const createdEdge = state.edges.find(
        (e) => e.from === validPair.from && e.to === validPair.to,
      );
      assert.ok(
        createdEdge,
        `expected new edge ${validPair.from} -> ${validPair.to}, edges=${JSON.stringify(state.edges)}`,
      );
      await page.locator(`[data-testid="wf-ed-edge-btn-${createdEdge.id}"]`).waitFor({ state: "attached" });

      // 4. Invalid typed connection rejection via keyboard connect form.
      const mismatchedPair = await page.evaluate(() => {
        const ports = [...document.querySelectorAll('[data-slot="workflow-editor-port"]')].map((el) => ({
          key: `${el.getAttribute("data-node-id")}:${el.getAttribute("data-port-id")}`,
          nodeId: el.getAttribute("data-node-id"),
          portId: el.getAttribute("data-port-id"),
          dir: el.getAttribute("data-port-dir"),
          type: el.getAttribute("data-port-type"),
        }));
        const readOpts = (sel) => {
          const select = document.querySelector(sel);
          if (!select) return [];
          return [...select.querySelectorAll("option")].map((o) => ({
            value: o.value,
            label: o.textContent?.trim() ?? "",
          }));
        };
        const resolvePort = (opt, dir) =>
          ports.find((p) => p.dir === dir && p.key === opt.value) ??
          ports.find(
            (p) =>
              p.dir === dir &&
              opt.value.includes(p.nodeId ?? "__") &&
              opt.value.includes(p.portId ?? "__"),
          ) ??
          null;
        const srcOpts = readOpts('[data-testid="wf-ed-connect-source"]');
        const dstOpts = readOpts('[data-testid="wf-ed-connect-target"]');
        for (const s of srcOpts) {
          const sp = resolvePort(s, "out");
          if (!sp) continue;
          for (const d of dstOpts) {
            const dp = resolvePort(d, "in");
            if (!dp) continue;
            if (sp.nodeId !== dp.nodeId && sp.type !== dp.type) {
              return { source: s.value, target: d.value, sourceType: sp.type, targetType: dp.type };
            }
          }
        }
        return null;
      });
      assert.ok(mismatchedPair, "expected mismatched-type options in keyboard connect selects");
      const beforeReject = await readWfMetrics(page);
      await page.locator('[data-testid="wf-ed-connect-source"]').selectOption(mismatchedPair.source);
      await page.locator('[data-testid="wf-ed-connect-target"]').selectOption(mismatchedPair.target);
      await page.locator('[data-testid="wf-ed-connect-submit"]').click();
      await errorAlert.waitFor({ state: "visible", timeout: 5000 });
      assert.ok(((await errorAlert.textContent())?.trim() ?? "").length > 0);
      const afterReject = await readWfMetrics(page);
      assert.equal(afterReject.edgeCount, beforeReject.edgeCount, "rejected connect must not add edge");

      // 5. Atomic delete + Undo/Redo preserving exact node and incident edge IDs.
      state = await readWfGraphState(page);
      const targetNodeId = validPair.outP.nodeId;
      const incidentEdgeIds = state.edges
        .filter(
          (e) =>
            String(e.from ?? "").startsWith(`${targetNodeId}:`) ||
            String(e.to ?? "").startsWith(`${targetNodeId}:`),
        )
        .map((e) => e.id);
      assert.ok(incidentEdgeIds.length >= 1, "expected connected node to have >= 1 incident edge");

      const beforeDelete = await readWfMetrics(page);
      await page.locator(`[data-testid="wf-ed-node-${targetNodeId}"] .wf-ed-node-select`).click();
      await page.waitForFunction(
        (id) =>
          document
            .querySelector(`[data-testid="wf-ed-node-${CSS.escape(id)}"]`)
            ?.getAttribute("data-selected") === "true",
        targetNodeId,
      );

      await page.locator('[data-testid="wf-ed-delete"]').click();
      await page.waitForFunction(
        ({ id, expectedNodes }) =>
          document.querySelector(`[data-testid="wf-ed-node-${CSS.escape(id)}"]`) == null &&
          Number.parseInt(
            document.querySelector('[data-testid="wf-ed-metrics"]')?.getAttribute("data-node-count") ?? "0",
            10,
          ) === expectedNodes,
        { id: targetNodeId, expectedNodes: beforeDelete.nodeCount - 1 },
      );
      const afterDeleteState = await readWfGraphState(page);
      for (const eid of incidentEdgeIds) {
        assert.equal(
          afterDeleteState.edges.some((e) => e.id === eid),
          false,
          `incident edge ${eid} must be removed on atomic delete`,
        );
      }

      const tUndo0 = performance.now();
      await page.locator('[data-testid="wf-ed-undo"]').click();
      await page.waitForFunction(
        ({ id, expectedNodes }) =>
          document.querySelector(`[data-testid="wf-ed-node-${CSS.escape(id)}"]`) != null &&
          Number.parseInt(
            document.querySelector('[data-testid="wf-ed-metrics"]')?.getAttribute("data-node-count") ?? "0",
            10,
          ) === expectedNodes,
        { id: targetNodeId, expectedNodes: beforeDelete.nodeCount },
      );
      const undoLatencyMs = roundMs(performance.now() - tUndo0);
      const afterUndoState = await readWfGraphState(page);
      for (const eid of incidentEdgeIds) {
        assert.equal(
          afterUndoState.edges.some((e) => e.id === eid),
          true,
          `undo must restore exact edge ID ${eid}`,
        );
      }

      const tRedo0 = performance.now();
      await page.locator('[data-testid="wf-ed-redo"]').click();
      await page.waitForFunction(
        ({ id, expectedNodes }) =>
          document.querySelector(`[data-testid="wf-ed-node-${CSS.escape(id)}"]`) == null &&
          Number.parseInt(
            document.querySelector('[data-testid="wf-ed-metrics"]')?.getAttribute("data-node-count") ?? "0",
            10,
          ) === expectedNodes,
        { id: targetNodeId, expectedNodes: beforeDelete.nodeCount - 1 },
      );
      const redoLatencyMs = roundMs(performance.now() - tRedo0);
      const afterRedoState = await readWfGraphState(page);
      for (const eid of incidentEdgeIds) {
        assert.equal(afterRedoState.edges.some((e) => e.id === eid), false);
      }

      await page.locator('[data-testid="wf-ed-undo"]').click();
      await page.waitForFunction(
        ({ id, expectedNodes }) =>
          document.querySelector(`[data-testid="wf-ed-node-${CSS.escape(id)}"]`) != null &&
          Number.parseInt(
            document.querySelector('[data-testid="wf-ed-metrics"]')?.getAttribute("data-node-count") ?? "0",
            10,
          ) === expectedNodes,
        { id: targetNodeId, expectedNodes: beforeDelete.nodeCount },
      );

      // 6. Snapshot export, reload preserving exact IDs/coords, and invalid snapshot rejection.
      const savedGraph = await readWfGraphState(page);
      const savedNormalized = {
        nodes: savedGraph.nodes.map(({ id, kind, x, y }) => ({ id, kind, x, y })),
        edges: savedGraph.edges,
      };
      const snapshotTextarea = page.locator('[data-testid="wf-ed-snapshot-json"]');
      await page.locator('[data-testid="wf-ed-snapshot-export"]').click();
      await page.waitForFunction(() => {
        const ta = document.querySelector('[data-testid="wf-ed-snapshot-json"]');
        return Boolean(ta && ta.value.trim().length > 2);
      });
      const exportedJson = await snapshotTextarea.inputValue();
      JSON.parse(exportedJson);

      await page.locator('[data-testid="wf-ed-add-trigger"]').click();
      await page.waitForFunction(
        (expected) =>
          Number.parseInt(
            document.querySelector('[data-testid="wf-ed-metrics"]')?.getAttribute("data-node-count") ?? "0",
            10,
          ) === expected,
        savedNormalized.nodes.length + 1,
      );

      await snapshotTextarea.fill(exportedJson);
      await page.locator('[data-testid="wf-ed-snapshot-load"]').click();
      await page.waitForFunction(
        ({ nodes, edges }) => {
          const m = document.querySelector('[data-testid="wf-ed-metrics"]');
          return (
            Number.parseInt(m?.getAttribute("data-node-count") ?? "0", 10) === nodes &&
            Number.parseInt(m?.getAttribute("data-edge-count") ?? "0", 10) === edges
          );
        },
        { nodes: savedNormalized.nodes.length, edges: savedNormalized.edges.length },
      );
      const restoredGraph = await readWfGraphState(page);
      const restoredNormalized = {
        nodes: restoredGraph.nodes.map(({ id, kind, x, y }) => ({ id, kind, x, y })),
        edges: restoredGraph.edges,
      };
      assert.deepEqual(
        restoredNormalized,
        savedNormalized,
        "snapshot load did not restore exact node/edge IDs and coordinates",
      );

      const prevErrorText = (await errorAlert.isVisible().catch(() => false))
        ? ((await errorAlert.textContent())?.trim() ?? "")
        : "";
      await page.locator('[data-testid="wf-ed-snapshot-invalid"]').click();
      await errorAlert.waitFor({ state: "visible", timeout: 5000 });
      await page.waitForFunction(
        (prev) => {
          const el = document.querySelector('[data-testid="wf-ed-error"][role="alert"]');
          const text = el?.textContent?.trim() ?? "";
          if (!text) return false;
          return !prev || text !== prev || /snapshot|json|invalid|parse|schema/i.test(text);
        },
        prevErrorText,
        { timeout: 5000 },
      );
      const afterInvalidSnap = await readWfMetrics(page);
      assert.equal(afterInvalidSnap.nodeCount, savedNormalized.nodes.length);
      assert.equal(afterInvalidSnap.edgeCount, savedNormalized.edges.length);

      // 7. Shortcut isolation while typing inside inspector input.
      const labelInput = page.locator('[data-testid="wf-ed-label-input"]');
      if (!(await labelInput.isVisible().catch(() => false))) {
        const firstId = restoredNormalized.nodes[0].id;
        const pt = await findSafeNodeDragPoint(page, firstId);
        await page.mouse.click(pt.x, pt.y);
        await labelInput.waitFor({ state: "visible", timeout: 5000 });
      }
      const beforeTyping = await readWfMetrics(page);
      await labelInput.click();
      await page.keyboard.press("End");
      await labelInput.pressSequentially("123");
      await page.keyboard.press("Backspace");
      await page.waitForTimeout(150);
      const afterTyping = await readWfMetrics(page);
      assert.equal(
        afterTyping.nodeCount,
        beforeTyping.nodeCount,
        "editor shortcuts leaked while typing '123' in wf-ed-label-input",
      );
      assert.equal(
        afterTyping.edgeCount,
        beforeTyping.edgeCount,
        "Backspace leaked while focused in wf-ed-label-input",
      );
      assert.ok((await labelInput.inputValue()).endsWith("12"));

      emitMetrics("workflow-editor-desktop", {
        initialNodeCount: init.nodeCount,
        initialEdgeCount: init.edgeCount,
        addClickLatencyMs,
        addKeyLatencyMs,
        undoLatencyMs,
        redoLatencyMs,
        connectedEdge: `${validPair.from}->${validPair.to}`,
        rejectedPair: `${mismatchedPair.source}(${mismatchedPair.sourceType})->${mismatchedPair.target}(${mismatchedPair.targetType})`,
        deletedNodeId: targetNodeId,
        incidentEdgeIds,
        restoredNodeCount: restoredNormalized.nodes.length,
        restoredEdgeCount: restoredNormalized.edges.length,
      });
    } finally {
      await context.close();
    }
    assert.equal(errors.length, 0, `Unexpected runtime errors: ${errors.join(" | ")}`);
  });

  test("Suite 4: Visual Workflow Editor (/workflow-editor) mobile touch (390x844)", async (t) => {
    if (requireOrSkipBundle(t, docsBundle)) return;
    const errors = [];
    const { context, page } = await openRoute(
      browser,
      server.origin,
      "/workflow-editor",
      "wf-mobile",
      errors,
      ['[data-testid="workflow-editor-root"]', '[data-testid="wf-ed-canvas"]'],
      {
        viewport: { width: 390, height: 844 },
        hasTouch: true,
        isMobile: true,
      },
    );
    try {
      const overflowBefore = await page.evaluate(() => ({
        scrollWidth: document.documentElement.scrollWidth,
        innerWidth: window.innerWidth,
      }));
      const hasOverflowBefore = overflowBefore.scrollWidth > overflowBefore.innerWidth + 1;
      assert.equal(
        hasOverflowBefore,
        false,
        `mobile workflow-editor overflowed: scrollWidth=${overflowBefore.scrollWidth} innerWidth=${overflowBefore.innerWidth}`,
      );

      const init = await readWfMetrics(page);
      await page.locator('[data-testid="wf-ed-add-notify"]').tap();
      await page.waitForFunction(
        (expected) =>
          Number.parseInt(
            document.querySelector('[data-testid="wf-ed-metrics"]')?.getAttribute("data-node-count") ?? "0",
            10,
          ) === expected,
        init.nodeCount + 1,
      );

      const overflowAfter = await page.evaluate(() => ({
        scrollWidth: document.documentElement.scrollWidth,
        innerWidth: window.innerWidth,
      }));
      const hasOverflowAfter = overflowAfter.scrollWidth > overflowAfter.innerWidth + 1;
      assert.equal(
        hasOverflowAfter,
        false,
        `mobile workflow-editor overflowed after add: scrollWidth=${overflowAfter.scrollWidth} innerWidth=${overflowAfter.innerWidth}`,
      );

      emitMetrics("workflow-editor-mobile", {
        initialNodeCount: init.nodeCount,
        afterTapNodeCount: init.nodeCount + 1,
        scrollWidth: overflowAfter.scrollWidth,
        innerWidth: overflowAfter.innerWidth,
        horizontalOverflow: hasOverflowBefore || hasOverflowAfter,
      });
    } finally {
      await context.close();
    }
    assert.equal(errors.length, 0, `Unexpected runtime errors: ${errors.join(" | ")}`);
  });
});
