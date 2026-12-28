// P3 workload: Dropdowns, Select, Menubar, and Host Pickers.
// Explicitly tags `controlScope` ("host" | "embed" | "isolated") and
// `controlName` on every record. Covers:
// 1. Host Variant Select & Stage Background Picker on `/docs/organism-assembly`
// 2. Embedded Sort notes DropdownMenu (`/docs/dropdown-menu` vs isolated embed)
//    including pointer sweep, repeated same-item movement, keyboard typeahead,
//    outside-click dismissal + scrollbar stability, collision flip, rapid reopen
// 3. Embedded Select (`#embed-rhythm-select`) skipping disabled option
// 4. Embedded Menubar (`File` -> `Edit`, `Save` / `Undo`)
// 5. Isolated gallery DropdownMenu submenu (`?only=dropdown-menu`)
// 6. 20 open/close memory lifetime cycles + idle trace (visit 0 desktop-1280)
// 7. Dedicated traced attribution pass

import {
  capturePairedIdleTraces,
  collectColdLoadMetrics,
  collectMemorySnapshot,
  createPageContext,
  createResultBucket,
  deterministicVisitOrder,
  dispatchCheckedClick,
  getMainEmbedFrame,
  measureMenuInteraction,
  startCdpTrace,
  stopCdpTrace,
  waitForPrimaryControlReady,
} from "./common.mjs";

const SORT_ITEMS = ["Title", "Last edited", "Created", "Word count"];

async function getScope(page, condition) {
  if (condition === "isolated") return page.mainFrame();
  return getMainEmbedFrame(page);
}

async function performSameItemSweep(page, scope, { markName = "same-item-sweep" } = {}) {
  const openClick = await dispatchCheckedClick(page, scope, {
    selector: '[data-slot="dropdown-menu-trigger"]',
    scrollIfNeeded: true,
  });
  const content = scope.locator('[data-slot="dropdown-menu-content"][data-state="open"]').first();
  if (!openClick.clicked) {
    return {
      opened: false,
      closed: false,
      sweptItems: 0,
      sameItemMoves: 0,
      openFailure: openClick.reason,
      openTarget: {
        hostHitDescriptor: openClick.target?.hostHitDescriptor ?? null,
        frameHitDescriptor: openClick.target?.frameHitDescriptor ?? null,
      },
    };
  }
  const opened = await content
    .waitFor({ state: "visible", timeout: 4000 })
    .then(() => true)
    .catch(() => false);
  if (!opened) {
    return {
      opened: false,
      closed: false,
      sweptItems: 0,
      sameItemMoves: 0,
      openFailure: "DropdownMenu content did not become visible within 4000ms after checked click",
      openTarget: {
        hostHitDescriptor: openClick.target?.hostHitDescriptor ?? null,
        frameHitDescriptor: openClick.target?.frameHitDescriptor ?? null,
      },
    };
  }

  await scope.evaluate((mName) => {
    try {
      performance.mark(mName);
    } catch {
      // Ignore mark failure.
    }
  }, markName);

  // Sweep across all 4 items.
  for (const label of SORT_ITEMS) {
    const item = content.locator('[data-slot="dropdown-menu-item"]').filter({ hasText: label }).first();
    const box = await item.boundingBox().catch(() => null);
    if (box) {
      await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
      await page.waitForTimeout(20);
    }
  }

  // Repeated same-item pointer movement (10 small moves inside "Last edited").
  const lastEdited = content
    .locator('[data-slot="dropdown-menu-item"]')
    .filter({ hasText: "Last edited" })
    .first();
  const box = await lastEdited.boundingBox().catch(() => null);
  let moves = 0;
  if (box) {
    const cx = box.x + box.width / 2;
    const cy = box.y + box.height / 2;
    for (let i = 0; i < 10; i++) {
      await page.mouse.move(cx + (i % 2 === 0 ? -4 : 4), cy + ((i % 3) - 1) * 2);
      moves += 1;
      await page.waitForTimeout(16);
    }
  }

  await page.keyboard.press("Escape");
  const closed = await content
    .waitFor({ state: "hidden", timeout: 3000 })
    .then(() => true)
    .catch(() => false);
  return {
    opened: true,
    closed,
    sweptItems: SORT_ITEMS.length,
    sameItemMoves: moves,
    openFailure: null,
    closeFailure: closed ? null : "DropdownMenu did not close within 3000ms after Escape",
  };
}

async function performRapidReopen(page, scope, { markName = "rapid-reopen" } = {}) {
  const content = scope.locator('[data-slot="dropdown-menu-content"][data-state="open"]').first();
  const firstClick = await dispatchCheckedClick(page, scope, {
    selector: '[data-slot="dropdown-menu-trigger"]',
    scrollIfNeeded: true,
  });
  const firstOpened = firstClick.clicked
    ? await content
        .waitFor({ state: "visible", timeout: 4000 })
        .then(() => true)
        .catch(() => false)
    : false;
  if (!firstOpened) {
    return {
      firstOpened: false,
      reopened: false,
      closed: false,
      itemCount: 0,
      failure: firstClick.reason ?? "Initial rapid-reopen click did not open menu within 4000ms",
    };
  }
  await scope.evaluate((mName) => {
    try {
      performance.mark(mName);
    } catch {
      // Ignore mark error.
    }
  }, markName);
  await page.keyboard.press("Escape");
  await page.waitForTimeout(40);
  const secondClick = await dispatchCheckedClick(page, scope, {
    selector: '[data-slot="dropdown-menu-trigger"]',
    scrollIfNeeded: false,
  });
  const reopened = secondClick.clicked
    ? await content
        .waitFor({ state: "visible", timeout: 4000 })
        .then(() => true)
        .catch(() => false)
    : false;
  const itemCount = reopened
    ? await content.locator('[data-slot="dropdown-menu-item"]').count().catch(() => 0)
    : 0;
  await page.keyboard.press("Escape");
  const closed = await content
    .waitFor({ state: "hidden", timeout: 3000 })
    .then(() => true)
    .catch(() => false);
  return {
    firstOpened,
    reopened,
    closed,
    itemCount,
    failure: !secondClick.clicked
      ? secondClick.reason
      : !reopened
        ? "Menu did not reopen within 4000ms"
        : !closed
          ? "Menu did not close after rapid reopen within 3000ms"
          : null,
  };
}

export async function runP3Dropdowns(ctx) {
  const result = createResultBucket("p3");
  const { browser, baseUrl, basePath, galleryBaseUrl, profiles, conditions, options, installConditionRoute, writeTraceGzip } = ctx;
  const visits = options.visits ?? 1;
  const warmReps = options.warmReps ?? 5;
  const openings = options.preset === "openings";

  const pushAssertion = (profile, condition, visit, name, passed, detail = null) => {
    result.assertions.push({
      workload: "p3",
      profile: profile.id,
      condition,
      visit,
      name,
      passed: passed === null || passed === undefined ? null : Boolean(passed),
      detail,
    });
  };

  for (const profile of profiles) {
    const inputKind = profile.hasTouch ? "touch" : "pointer";
    for (let visit = 0; visit < visits; visit++) {
      const seenFullPage = new Set();
      const orderedConditions = deterministicVisitOrder(conditions, visit, options.seed);
      for (const condition of orderedConditions) {
        // 1. Host pickers on /docs/organism-assembly (skip isolated).
        if (condition !== "isolated" && !(openings && condition === "full-page")) {
          let hostSession = null;
          try {
            hostSession = await createPageContext(browser, profile, {
              condition,
              basePath,
              installConditionRoute,
              errors: result.errors,
              label: `p3-host:${profile.id}:${condition}:v${visit}`,
            });
            const { page } = hostSession;
            await page.goto(`${baseUrl}/docs/organism-assembly`, { waitUntil: "domcontentloaded" });
            const hostReadiness = await waitForPrimaryControlReady(page, {
              workload: "p3",
              condition,
              expectMainEmbed: true,
              primaryRootSelector: '[data-slot="organism-assembly"]',
              primaryControlSelector: ".v-organism-assembly__transport button",
              hostControlSelector: "#studio-variant",
              probeResponse: null,
            });
            pushAssertion(
              profile,
              condition,
              visit,
              "primary-control-ready",
              hostReadiness.ready,
              {
                stage: "host-pickers",
                version: hostReadiness.version,
                timedOut: hostReadiness.timedOut,
                primaryControlReadyMs: hostReadiness.primaryControlReadyMs,
                failureReason: hostReadiness.failureReason,
              },
            );
            if (!hostReadiness.ready) {
              throw new Error(hostReadiness.failureReason || "P3 host-pickers primary control not ready");
            }
            const hostControls = [
              {
                controlName: "host-variant-select",
                triggerSelector: "#studio-variant",
                contentSelector: '[data-slot="select-content"][data-state="open"]',
                itemSelector: '[data-slot="select-item"]',
              },
              {
                controlName: "host-background-picker",
                triggerSelector: 'button[aria-label^="Stage background:"]',
                contentSelector: ".docs-bg-popover",
                itemSelector: "button",
              },
            ];
            for (const ctrl of openings ? hostControls.slice(0, 1) : hostControls) {
              result.interactions.push(
                await measureMenuInteraction({
                  page,
                  targetFrame: page.mainFrame(),
                  triggerSelector: ctrl.triggerSelector,
                  contentSelector: ctrl.contentSelector,
                  itemSelector: ctrl.itemSelector,
                  inputKind,
                  markName: `p3-${profile.id}-${condition}-${ctrl.controlName}-first`,
                  dismissMode: "escape",
                  phase: "first-input",
                  controlScope: "host",
                  controlName: ctrl.controlName,
                  workload: "p3",
                  condition,
                  profile: profile.id,
                  visit,
                  rep: 0,
                }),
              );
              for (let rep = 0; rep < warmReps; rep++) {
                result.interactions.push(
                  await measureMenuInteraction({
                    page,
                    targetFrame: page.mainFrame(),
                    triggerSelector: ctrl.triggerSelector,
                    contentSelector: ctrl.contentSelector,
                    itemSelector: ctrl.itemSelector,
                    inputKind,
                    markName: `p3-${profile.id}-${condition}-${ctrl.controlName}-warm-${rep}`,
                    dismissMode: "escape",
                    phase: "warm",
                    controlScope: "host",
                    controlName: ctrl.controlName,
                    workload: "p3",
                    condition,
                    profile: profile.id,
                    visit,
                    rep,
                  }),
                );
              }
            }
          } catch (err) {
            result.rejectedRuns.push({
              workload: "p3",
              profile: profile.id,
              condition,
              visit,
              stage: "host-pickers",
              reason: err?.message ?? String(err),
            });
          } finally {
            if (hostSession?.context) await hostSession.context.close().catch(() => {});
          }
        }

        if (openings && condition !== "full-page" && condition !== "isolated") continue;

        // 2. Embedded Sort notes DropdownMenu.
        const dmCondition = condition === "isolated" ? "isolated" : "full-page";
        const dmScopeTag = condition === "isolated" ? "isolated" : "embed";
        const fullPageKey = `${profile.id}|${visit}`;
        const runSingleEmbeds = dmCondition === "isolated" || !seenFullPage.has(fullPageKey);
        if (dmCondition !== "isolated" && runSingleEmbeds) {
          seenFullPage.add(fullPageKey);
        }
        const dmUrl =
          condition === "isolated"
            ? `${baseUrl}/embed/?name=dropdown-menu&revision=0&compact=false`
            : `${baseUrl}/docs/dropdown-menu`;
        const selUrl =
          condition === "isolated"
            ? `${baseUrl}/embed/?name=select&revision=0&compact=false`
            : `${baseUrl}/docs/select`;
        const mbUrl =
          condition === "isolated"
            ? `${baseUrl}/embed/?name=menubar&revision=0&compact=false`
            : `${baseUrl}/docs/menubar`;
        dropdown: if (runSingleEmbeds) {
        let dmSession = null;
        try {
          dmSession = await createPageContext(browser, profile, {
            condition,
            basePath,
            installConditionRoute,
            errors: result.errors,
            label: `p3-dm:${profile.id}:${condition}:v${visit}`,
          });
          const { page, cdp, routeController } = dmSession;
          const navStart = Date.now();
          await page.goto(dmUrl, { waitUntil: "domcontentloaded" });
          const dmReadiness = await waitForPrimaryControlReady(page, {
            workload: "p3",
            condition: dmCondition,
            navStartMs: navStart,
            expectMainEmbed: condition !== "isolated",
            primaryRootSelector: '[data-slot="dropdown-menu-trigger"]',
            primaryControlSelector: '[data-slot="dropdown-menu-trigger"]',
            hostControlSelector: null,
            probeResponse: null,
          });
          pushAssertion(
            profile,
            dmCondition,
            visit,
            "primary-control-ready",
            dmReadiness.ready,
            {
              stage: "dropdown-menu",
              version: dmReadiness.version,
              timedOut: dmReadiness.timedOut,
              primaryControlReadyMs: dmReadiness.primaryControlReadyMs,
              failureReason: dmReadiness.failureReason,
            },
          );
          const routeStats = typeof routeController?.getStats === "function" ? routeController.getStats() : null;
          result.coldLoads.push(
            await collectColdLoadMetrics(page, {
              workload: "p3",
              condition: dmCondition,
              profile: profile.id,
              visit,
              url: dmUrl,
              firstUsableControlMs: dmReadiness.primaryControlReadyMs,
              routeStats,
              primaryReadiness: dmReadiness,
              preScrollSnapshot: dmReadiness.preScrollSnapshot,
              preScrollMemory: dmReadiness.preScrollMemory,
            }),
          );
          if (!dmReadiness.ready) {
            throw new Error(dmReadiness.failureReason || "P3 dropdown-menu primary control not ready");
          }
          const scope = dmReadiness.scope;

          if (!scope) {
            pushAssertion(profile, dmCondition, visit, "dropdown-menu-scope-present", false);
          } else {
            // First-input + warm opens + Escape + focus return.
            result.interactions.push(
              await measureMenuInteraction({
                page,
                targetFrame: scope,
                triggerSelector: '[data-slot="dropdown-menu-trigger"]',
                contentSelector: '[data-slot="dropdown-menu-content"][data-state="open"]',
                itemSelector: '[data-slot="dropdown-menu-item"]',
                inputKind,
                markName: `p3-${profile.id}-${condition}-sort-first`,
                dismissMode: "escape",
                phase: "first-input",
                controlScope: dmScopeTag,
                controlName: "sort-notes-dropdown-menu",
                workload: "p3",
                condition: dmCondition,
                profile: profile.id,
                visit,
                rep: 0,
              }),
            );
            for (let rep = 0; rep < warmReps; rep++) {
              result.interactions.push(
                await measureMenuInteraction({
                  page,
                  targetFrame: scope,
                  triggerSelector: '[data-slot="dropdown-menu-trigger"]',
                  contentSelector: '[data-slot="dropdown-menu-content"][data-state="open"]',
                  itemSelector: '[data-slot="dropdown-menu-item"]',
                  inputKind,
                  markName: `p3-${profile.id}-${condition}-sort-warm-${rep}`,
                  dismissMode: "escape",
                  phase: "warm",
                  controlScope: dmScopeTag,
                  controlName: "sort-notes-dropdown-menu",
                  workload: "p3",
                  condition: dmCondition,
                  profile: profile.id,
                  visit,
                  rep,
                }),
              );
            }

            // End the focused Sort notes pass, close this context in finally,
            // then measure Select in its own fresh context below.
            if (openings) break dropdown;

            // Pointer sweep & repeated same-item movement (desktop/non-touch).
            if (!profile.hasTouch) {
              const sweepDiag = await performSameItemSweep(page, scope, {
                markName: `p3-${profile.id}-${condition}-sort-sweep`,
              });
              pushAssertion(
                profile,
                dmCondition,
                visit,
                "sort-notes-same-item-sweep",
                sweepDiag.opened && sweepDiag.sameItemMoves === 10 && sweepDiag.closed,
                sweepDiag,
              );
            }

            // Keyboard ArrowDown/ArrowUp + typeahead "w" -> "Word count" + Enter.
            const trig = scope.locator('[data-slot="dropdown-menu-trigger"]').first();
            await trig.focus();
            await page.keyboard.press("Enter");
            const content = scope
              .locator('[data-slot="dropdown-menu-content"][data-state="open"]')
              .first();
            const kbOpened = await content
              .waitFor({ state: "visible", timeout: 4000 })
              .then(() => true)
              .catch(() => false);
            if (kbOpened) {
              await page.keyboard.press("ArrowDown");
              await page.keyboard.press("ArrowUp");
              await page.keyboard.type("w");
              await page.waitForTimeout(80);
              const highlightedText = await scope
                .evaluate(() => {
                  const el = document.querySelector(
                    '[data-slot="dropdown-menu-content"][data-state="open"] [data-highlighted], [data-slot="dropdown-menu-content"][data-state="open"] :focus',
                  );
                  return el?.textContent?.trim() ?? null;
                })
                .catch(() => null);
              await page.keyboard.press("Enter");
              const kbClosed = await content
                .waitFor({ state: "hidden", timeout: 3000 })
                .then(() => true)
                .catch(() => false);
              const outputText = await scope
                .locator("output.embed-status")
                .first()
                .innerText({ timeout: 3000 })
                .catch(() => "");
              pushAssertion(
                profile,
                dmCondition,
                visit,
                "sort-notes-keyboard-typeahead-select",
                outputText.includes("Sorted by Word count") && kbClosed,
                { highlightedText, outputText: outputText.trim(), closed: kbClosed },
              );
            } else {
              pushAssertion(profile, dmCondition, visit, "sort-notes-keyboard-typeahead-select", false, "Menu did not open on Enter");
            }

            // Outside-click dismissal + scrollbar stability.
            result.interactions.push(
              await measureMenuInteraction({
                page,
                targetFrame: scope,
                triggerSelector: '[data-slot="dropdown-menu-trigger"]',
                contentSelector: '[data-slot="dropdown-menu-content"][data-state="open"]',
                itemSelector: '[data-slot="dropdown-menu-item"]',
                inputKind,
                markName: `p3-${profile.id}-${condition}-sort-outside`,
                dismissMode: "outside",
                expectFocusReturn: false,
                checkScrollStability: true,
                phase: "warm",
                controlScope: dmScopeTag,
                controlName: "sort-notes-dropdown-menu",
                workload: "p3",
                condition: dmCondition,
                profile: profile.id,
                visit,
                rep: 0,
              }),
            );

            // Collision flip check: resize temporarily shorter and verify withinViewport.
            const origViewport = profile.viewport;
            await page.setViewportSize({ width: origViewport.width, height: 340 });
            await page.waitForTimeout(120);
            if (scope !== page.mainFrame()) {
              const frameEl = await scope.frameElement().catch(() => null);
              if (frameEl) {
                await frameEl
                  .evaluate((el) => {
                    el.scrollIntoView({ block: "center", inline: "nearest", behavior: "instant" });
                  })
                  .catch(() => {});
                await page.waitForTimeout(40);
              }
            }
            const flipRec = await measureMenuInteraction({
              page,
              targetFrame: scope,
              triggerSelector: '[data-slot="dropdown-menu-trigger"]',
              contentSelector: '[data-slot="dropdown-menu-content"][data-state="open"]',
              itemSelector: '[data-slot="dropdown-menu-item"]',
              inputKind,
              markName: `p3-${profile.id}-${condition}-sort-collision`,
              dismissMode: "escape",
              phase: "collision",
              controlScope: dmScopeTag,
              controlName: "sort-notes-dropdown-menu",
              workload: "p3",
              condition: dmCondition,
              profile: profile.id,
              visit,
              rep: 0,
            });
            result.interactions.push(flipRec);
            pushAssertion(
              profile,
              dmCondition,
              visit,
              "sort-notes-collision-within-viewport",
              flipRec.assertions.withinViewport === true,
              flipRec.geometry.contentRect,
            );
            await page.setViewportSize(origViewport);
            if (scope !== page.mainFrame()) {
              await page
                .evaluate(() => window.scrollTo({ top: 0, behavior: "instant" }))
                .catch(() => {});
            }
            await page.waitForTimeout(100);

            // Rapid reopen during exit.
            const rapidDiag = await performRapidReopen(page, scope, {
              markName: `p3-${profile.id}-${condition}-sort-rapid`,
            });
            pushAssertion(
              profile,
              dmCondition,
              visit,
              "sort-notes-rapid-reopen",
              rapidDiag.firstOpened && rapidDiag.reopened && rapidDiag.itemCount >= 4 && rapidDiag.closed,
              rapidDiag,
            );

            // Memory lifetime check: 20 open/close cycles on visit 0 desktop-1280.
            // Every single cycle open and close is verified (no swallowed timeouts).
            if (visit === 0 && profile.id === "desktop-1280") {
              if (options.skipMemoryCycles !== true) {
                const beforeMem = await collectMemorySnapshot(page);
                result.memorySnapshots.push({
                  workload: "p3",
                  profile: profile.id,
                  condition: dmCondition,
                  visit,
                  stage: "pre-20-cycles",
                  ...beforeMem,
                });
                const totalCycles = 20;
                let openedCycles = 0;
                let closedCycles = 0;
                const cycleFailures = [];
                for (let c = 0; c < totalCycles; c++) {
                  const openClick = await dispatchCheckedClick(page, scope, {
                    selector: '[data-slot="dropdown-menu-trigger"]',
                    scrollIfNeeded: true,
                  });
                  const cycOpened = openClick.clicked
                    ? await content
                        .waitFor({ state: "visible", timeout: 3000 })
                        .then(() => true)
                        .catch(() => false)
                    : false;
                  if (cycOpened) {
                    openedCycles += 1;
                  } else {
                    cycleFailures.push({
                      cycle: c,
                      step: "open",
                      reason: openClick.reason ?? "Content did not become visible within 3000ms",
                    });
                  }
                  await page.keyboard.press("Escape");
                  const cycClosed = await content
                    .waitFor({ state: "hidden", timeout: 3000 })
                    .then(() => true)
                    .catch(() => false);
                  if (cycClosed) {
                    closedCycles += 1;
                  } else {
                    cycleFailures.push({
                      cycle: c,
                      step: "close",
                      reason: "Content did not become hidden within 3000ms after Escape",
                    });
                  }
                }
                pushAssertion(
                  profile,
                  dmCondition,
                  visit,
                  "sort-notes-20-cycle-open-close",
                  openedCycles === totalCycles &&
                    closedCycles === totalCycles &&
                    cycleFailures.length === 0,
                  { totalCycles, openedCycles, closedCycles, cycleFailures },
                );
                const afterMem = await collectMemorySnapshot(page);
                result.memorySnapshots.push({
                  workload: "p3",
                  profile: profile.id,
                  condition: dmCondition,
                  visit,
                  stage: "post-20-cycles",
                  ...afterMem,
                });
              }
              const traceNameBase = `p3-${profile.id}-${dmCondition}`;
              await capturePairedIdleTraces({
                page,
                cdp,
                writeTraceGzip,
                result,
                traceNameBase,
                workload: "p3",
                condition: dmCondition,
                profile: profile.id,
                visit,
                neutralWaitMs: 1500,
                outsideWaitMs: 700,
                durationMs: 1000,
              });
            }
          }
        } catch (err) {
          result.rejectedRuns.push({
            workload: "p3",
            profile: profile.id,
            condition: dmCondition,
            visit,
            stage: "sort-notes-dropdown-menu",
            reason: err?.message ?? String(err),
          });
        } finally {
          if (dmSession?.context) await dmSession.context.close().catch(() => {});
        }

        }

        if (runSingleEmbeds) {
        // 3. Embedded Select (`#embed-rhythm-select`).
        let selSession = null;
        try {
          selSession = await createPageContext(browser, profile, {
            condition,
            basePath,
            installConditionRoute,
            errors: result.errors,
            label: `p3-sel:${profile.id}:${condition}:v${visit}`,
          });
          const { page } = selSession;
          await page.goto(selUrl, { waitUntil: "domcontentloaded" });
          const selReadiness = await waitForPrimaryControlReady(page, {
            workload: "p3",
            condition: dmCondition,
            expectMainEmbed: condition !== "isolated",
            primaryRootSelector: "#embed-rhythm-select",
            primaryControlSelector: "#embed-rhythm-select",
            hostControlSelector: null,
            probeResponse: null,
          });
          pushAssertion(
            profile,
            dmCondition,
            visit,
            "primary-control-ready",
            selReadiness.ready,
            {
              stage: "select",
              version: selReadiness.version,
              timedOut: selReadiness.timedOut,
              primaryControlReadyMs: selReadiness.primaryControlReadyMs,
              failureReason: selReadiness.failureReason,
            },
          );
          if (!selReadiness.ready) {
            throw new Error(selReadiness.failureReason || "P3 select primary control not ready");
          }
          const scope = selReadiness.scope;
          if (scope) {
            result.interactions.push(
              await measureMenuInteraction({
                page,
                targetFrame: scope,
                triggerSelector: "#embed-rhythm-select",
                contentSelector: '[data-slot="select-content"][data-state="open"]',
                itemSelector: '[data-slot="select-item"]',
                inputKind,
                markName: `p3-${profile.id}-${condition}-select-open`,
                dismissMode: "escape",
                preserveInitialPosition: true,
                phase: "warm",
                controlScope: dmScopeTag,
                controlName: "embed-rhythm-select",
                workload: "p3",
                condition: dmCondition,
                profile: profile.id,
                visit,
                rep: 0,
              }),
            );
            // Measure "Weekly" selection FIRST at the real initial position
            // (no trigger focus scroll, no scrollIntoView, checked touch/pointer coords).
            const selRec = await measureMenuInteraction({
              page,
              targetFrame: scope,
              triggerSelector: "#embed-rhythm-select",
              contentSelector: '[data-slot="select-content"][data-state="open"]',
              itemSelector: '[data-slot="select-item"]',
              inputKind,
              markName: `p3-${profile.id}-${condition}-select-weekly`,
              selectItemText: "Weekly",
              verifyOutputSelector: "p.embed-status",
              verifyOutputIncludes: "review the week together",
              preserveInitialPosition: true,
              expectFocusReturn: false,
              phase: "warm",
              controlScope: dmScopeTag,
              controlName: "embed-rhythm-select",
              workload: "p3",
              condition: dmCondition,
              profile: profile.id,
              visit,
              rep: 1,
            });
            result.interactions.push(selRec);
            if (openings) continue;

            // Verify disabled option "Monthly · unavailable" skipped via ArrowDown.
            const trig = scope.locator("#embed-rhythm-select").first();
            await trig.focus();
            await page.keyboard.press("Enter");
            const content = scope
              .locator('[data-slot="select-content"][data-state="open"]')
              .first();
            await content.waitFor({ state: "visible", timeout: 4000 });
            const seenDisabled = [];
            for (let k = 0; k < 5; k++) {
              await page.keyboard.press("ArrowDown");
              await page.waitForTimeout(40);
              const activeText = await scope
                .evaluate(() => {
                  const el = document.querySelector(
                    '[data-slot="select-content"][data-state="open"] [data-highlighted], [data-slot="select-content"][data-state="open"] :focus',
                  );
                  return el?.textContent?.trim() ?? "";
                })
                .catch(() => "");
              if (activeText.includes("Monthly")) seenDisabled.push(activeText);
            }
            await page.keyboard.press("Escape");
            const selClosed = await content
              .waitFor({ state: "hidden", timeout: 3000 })
              .then(() => true)
              .catch(() => false);

            pushAssertion(
              profile,
              dmCondition,
              visit,
              "embed-select-skips-disabled-and-selects-weekly",
              seenDisabled.length === 0 && selRec.assertions.selectionVerified === true && selClosed,
              {
                seenDisabled,
                closed: selClosed,
                outputText: selRec.outputText,
                selectedItemHitTest: selRec.geometry?.selectedItemHitTest ?? null,
              },
            );
          }
        } catch (err) {
          result.rejectedRuns.push({
            workload: "p3",
            profile: profile.id,
            condition: dmCondition,
            visit,
            stage: "embed-select",
            reason: err?.message ?? String(err),
          });
        } finally {
          if (selSession?.context) await selSession.context.close().catch(() => {});
        }

        if (openings) continue;

        // 4. Embedded Menubar.
        let mbSession = null;
        try {
          mbSession = await createPageContext(browser, profile, {
            condition,
            basePath,
            installConditionRoute,
            errors: result.errors,
            label: `p3-mb:${profile.id}:${condition}:v${visit}`,
          });
          const { page } = mbSession;
          await page.goto(mbUrl, { waitUntil: "domcontentloaded" });
          const mbReadiness = await waitForPrimaryControlReady(page, {
            workload: "p3",
            condition: dmCondition,
            expectMainEmbed: condition !== "isolated",
            primaryRootSelector: '[data-slot="menubar-trigger"]',
            primaryControlSelector: '[data-slot="menubar-trigger"]',
            hostControlSelector: null,
            probeResponse: null,
          });
          pushAssertion(
            profile,
            dmCondition,
            visit,
            "primary-control-ready",
            mbReadiness.ready,
            {
              stage: "menubar",
              version: mbReadiness.version,
              timedOut: mbReadiness.timedOut,
              primaryControlReadyMs: mbReadiness.primaryControlReadyMs,
              failureReason: mbReadiness.failureReason,
            },
          );
          if (!mbReadiness.ready) {
            throw new Error(mbReadiness.failureReason || "P3 menubar primary control not ready");
          }
          const scope = mbReadiness.scope;
          if (scope) {
            const fileClick = await dispatchCheckedClick(page, scope, {
              selector: '[data-slot="menubar-trigger"]',
              textIncludes: "File",
              scrollIfNeeded: true,
            });
            const mbContent = scope
              .locator('[data-slot="menubar-content"][data-state="open"]')
              .first();
            const fileOpened = fileClick.clicked
              ? await mbContent
                  .waitFor({ state: "visible", timeout: 4000 })
                  .then(() => true)
                  .catch(() => false)
              : false;
            let editVisible = false;
            let mbClosed = false;
            if (fileOpened) {
              await page.keyboard.press("ArrowRight");
              await page.waitForTimeout(80);
              editVisible = await mbContent
                .locator('[data-slot="menubar-item"]')
                .filter({ hasText: "Undo" })
                .first()
                .isVisible()
                .catch(() => false);
              await page.keyboard.press("Escape");
              mbClosed = await mbContent
                .waitFor({ state: "hidden", timeout: 3000 })
                .then(() => true)
                .catch(() => false);
            }

            const saveRec = await measureMenuInteraction({
              page,
              targetFrame: scope,
              triggerSelector: '[data-slot="menubar-trigger"]',
              contentSelector: '[data-slot="menubar-content"][data-state="open"]',
              itemSelector: '[data-slot="menubar-item"]',
              inputKind,
              markName: `p3-${profile.id}-${condition}-menubar-save`,
              selectItemText: "Save",
              verifyOutputSelector: "output",
              verifyOutputIncludes: "Save",
              expectFocusReturn: false,
              phase: "warm",
              controlScope: dmScopeTag,
              controlName: "embed-menubar",
              workload: "p3",
              condition: dmCondition,
              profile: profile.id,
              visit,
              rep: 0,
            });
            result.interactions.push(saveRec);
            pushAssertion(
              profile,
              dmCondition,
              visit,
              "embed-menubar-file-edit-save",
              fileOpened && editVisible && mbClosed && saveRec.assertions.selectionVerified === true,
              {
                fileOpened,
                fileClickReason: fileClick.reason,
                editVisible,
                closed: mbClosed,
                outputText: saveRec.outputText,
              },
            );
          }
        } catch (err) {
          result.rejectedRuns.push({
            workload: "p3",
            profile: profile.id,
            condition: dmCondition,
            visit,
            stage: "embed-menubar",
            reason: err?.message ?? String(err),
          });
        } finally {
          if (mbSession?.context) await mbSession.context.close().catch(() => {});
        }
        }

        // Dedicated traced attribution pass on visit 0.
        if (options.captureTraces && visit === 0) {
          let traceSession = null;
          try {
            traceSession = await createPageContext(browser, profile, {
              condition,
              basePath,
              installConditionRoute,
              errors: result.errors,
              label: `p3-trace:${profile.id}:${condition}`,
            });
            const { page, cdp } = traceSession;
            await startCdpTrace(cdp);
            const marks = [];

            if (condition !== "isolated") {
              await page.goto(`${baseUrl}/docs/organism-assembly`, { waitUntil: "domcontentloaded" });
              const hostTraceReadiness = await waitForPrimaryControlReady(page, {
                workload: "p3",
                condition,
                expectMainEmbed: true,
                primaryRootSelector: '[data-slot="organism-assembly"]',
                primaryControlSelector: ".v-organism-assembly__transport button",
                hostControlSelector: "#studio-variant",
                probeResponse: null,
              });
              if (!hostTraceReadiness.ready) {
                throw new Error(hostTraceReadiness.failureReason || "P3 trace host-pickers not ready");
              }
              marks.push(`p3-trace-${profile.id}-${condition}-variant`);
              result.interactions.push(
                await measureMenuInteraction({
                  page,
                  targetFrame: page.mainFrame(),
                  triggerSelector: "#studio-variant",
                  contentSelector: '[data-slot="select-content"][data-state="open"]',
                  itemSelector: '[data-slot="select-item"]',
                  inputKind,
                  markName: marks[marks.length - 1],
                  dismissMode: "escape",
                  phase: "warm",
                  controlScope: "host",
                  controlName: "host-variant-select",
                  workload: "p3",
                  condition,
                  profile: profile.id,
                  visit,
                  rep: 0,
                  traced: true,
                }),
              );
              marks.push(`p3-trace-${profile.id}-${condition}-bg-picker`);
              result.interactions.push(
                await measureMenuInteraction({
                  page,
                  targetFrame: page.mainFrame(),
                  triggerSelector: 'button[aria-label^="Stage background:"]',
                  contentSelector: ".docs-bg-popover",
                  itemSelector: "button",
                  inputKind,
                  markName: marks[marks.length - 1],
                  dismissMode: "escape",
                  phase: "warm",
                  controlScope: "host",
                  controlName: "host-background-picker",
                  workload: "p3",
                  condition,
                  profile: profile.id,
                  visit,
                  rep: 0,
                  traced: true,
                }),
              );
            }

            if (runSingleEmbeds) {
              // Sort notes DropdownMenu trace.
              await page.goto(dmUrl, { waitUntil: "domcontentloaded" });
            const dmTraceReadiness = await waitForPrimaryControlReady(page, {
              workload: "p3",
              condition: dmCondition,
              expectMainEmbed: condition !== "isolated",
              primaryRootSelector: '[data-slot="dropdown-menu-trigger"]',
              primaryControlSelector: '[data-slot="dropdown-menu-trigger"]',
              hostControlSelector: null,
              probeResponse: null,
            });
            if (!dmTraceReadiness.ready) {
              throw new Error(dmTraceReadiness.failureReason || "P3 trace dropdown-menu not ready");
            }
            const dmScope = dmTraceReadiness.scope;
            if (dmScope) {
              marks.push(`p3-trace-${profile.id}-${condition}-sort-open`);
              result.interactions.push(
                await measureMenuInteraction({
                  page,
                  targetFrame: dmScope,
                  triggerSelector: '[data-slot="dropdown-menu-trigger"]',
                  contentSelector: '[data-slot="dropdown-menu-content"][data-state="open"]',
                  itemSelector: '[data-slot="dropdown-menu-item"]',
                  inputKind,
                  markName: marks[marks.length - 1],
                  dismissMode: "escape",
                  phase: "warm",
                  controlScope: dmScopeTag,
                  controlName: "sort-notes-dropdown-menu",
                  workload: "p3",
                  condition: dmCondition,
                  profile: profile.id,
                  visit,
                  rep: 0,
                  traced: true,
                }),
              );
              if (!profile.hasTouch) {
                marks.push(`p3-trace-${profile.id}-${condition}-sort-sweep`);
                await performSameItemSweep(page, dmScope, { markName: marks[marks.length - 1] });
              }
              marks.push(`p3-trace-${profile.id}-${condition}-sort-rapid`);
              await performRapidReopen(page, dmScope, { markName: marks[marks.length - 1] });
            }

            // Embedded Select trace.
            await page.goto(selUrl, { waitUntil: "domcontentloaded" });
            const selTraceReadiness = await waitForPrimaryControlReady(page, {
              workload: "p3",
              condition: dmCondition,
              expectMainEmbed: condition !== "isolated",
              primaryRootSelector: "#embed-rhythm-select",
              primaryControlSelector: "#embed-rhythm-select",
              hostControlSelector: null,
              probeResponse: null,
            });
            if (!selTraceReadiness.ready) {
              throw new Error(selTraceReadiness.failureReason || "P3 trace select not ready");
            }
            const selScope = selTraceReadiness.scope;
            if (selScope) {
              marks.push(`p3-trace-${profile.id}-${condition}-select`);
              result.interactions.push(
                await measureMenuInteraction({
                  page,
                  targetFrame: selScope,
                  triggerSelector: "#embed-rhythm-select",
                  contentSelector: '[data-slot="select-content"][data-state="open"]',
                  itemSelector: '[data-slot="select-item"]',
                  inputKind,
                  markName: marks[marks.length - 1],
                  dismissMode: "escape",
                  phase: "warm",
                  controlScope: dmScopeTag,
                  controlName: "embed-rhythm-select",
                  workload: "p3",
                  condition: dmCondition,
                  profile: profile.id,
                  visit,
                  rep: 0,
                  traced: true,
                }),
              );
            }

            // Embedded Menubar trace.
            await page.goto(mbUrl, { waitUntil: "domcontentloaded" });
            const mbTraceReadiness = await waitForPrimaryControlReady(page, {
              workload: "p3",
              condition: dmCondition,
              expectMainEmbed: condition !== "isolated",
              primaryRootSelector: '[data-slot="menubar-trigger"]',
              primaryControlSelector: '[data-slot="menubar-trigger"]',
              hostControlSelector: null,
              probeResponse: null,
            });
            if (!mbTraceReadiness.ready) {
              throw new Error(mbTraceReadiness.failureReason || "P3 trace menubar not ready");
            }
            const mbScope = mbTraceReadiness.scope;
            if (mbScope) {
              marks.push(`p3-trace-${profile.id}-${condition}-menubar`);
              result.interactions.push(
                await measureMenuInteraction({
                  page,
                  targetFrame: mbScope,
                  triggerSelector: '[data-slot="menubar-trigger"]',
                  contentSelector: '[data-slot="menubar-content"][data-state="open"]',
                  itemSelector: '[data-slot="menubar-item"]',
                  inputKind,
                  markName: marks[marks.length - 1],
                  dismissMode: "escape",
                  phase: "warm",
                  controlScope: dmScopeTag,
                  controlName: "embed-menubar",
                  workload: "p3",
                  condition: dmCondition,
                  profile: profile.id,
                  visit,
                  rep: 0,
                  traced: true,
                }),
              );
            }
            }

            const traceData = await stopCdpTrace(cdp);
            const traceName = `p3-${profile.id}-${condition}-attribution`;
            const traceMeta = {
              workload: "p3",
              kind: "attribution",
              profile: profile.id,
              condition,
              marks,
            };
            const saved = await writeTraceGzip(traceName, traceData, traceMeta);
            result.traces.push({
              name: traceName,
              ...traceMeta,
              eventCount: traceData.traceEvents.length,
              path: saved?.path ?? saved ?? null,
            });
          } catch (err) {
            result.rejectedRuns.push({
              workload: "p3",
              profile: profile.id,
              condition,
              visit,
              stage: "trace",
              reason: err?.message ?? String(err),
            });
          } finally {
            if (traceSession?.context) await traceSession.context.close().catch(() => {});
          }
        }
      }
    }
  }

  if (openings) return result;

  // 5. Isolated gallery DropdownMenu submenu check.
  const subProfile = profiles[0];
  if (galleryBaseUrl) {
    let subSession = null;
    try {
      subSession = await createPageContext(browser, subProfile, {
        condition: "isolated-gallery",
        basePath: "",
        installConditionRoute,
        errors: result.errors,
        label: `p3-submenu:${subProfile.id}`,
      });
      const { page } = subSession;
      await page.goto(`${galleryBaseUrl}/?only=dropdown-menu`, { waitUntil: "domcontentloaded" });
      await page.waitForSelector("#open", { timeout: 15000 });
      await page.locator("#open").click();
      const parentContent = page.locator('[data-slot="dropdown-menu-content"][data-state="open"]').first();
      await parentContent.waitFor({ state: "visible", timeout: 4000 });

      const subTrigger = page.locator("#sub-share").first();
      await subTrigger.focus();
      await page.keyboard.press("ArrowRight");
      const subContent = page
        .locator('[data-slot="dropdown-menu-sub-content"][data-state="open"]')
        .first();
      const subOpened = await subContent
        .waitFor({ state: "visible", timeout: 4000 })
        .then(() => true)
        .catch(() => false);

      let firstEscapeSubOnly = false;
      let focusOnSubTrigger = false;
      let secondEscapeParent = false;
      let focusOnOpen = false;
      if (subOpened) {
        await page.keyboard.press("Escape");
        const subClosed = await subContent
          .waitFor({ state: "hidden", timeout: 3000 })
          .then(() => true)
          .catch(() => false);
        const parentStillOpen = await parentContent.isVisible().catch(() => false);
        firstEscapeSubOnly = subClosed && parentStillOpen;
        focusOnSubTrigger = await page
          .evaluate(() => document.activeElement?.id === "sub-share")
          .catch(() => false);

        await page.keyboard.press("Escape");
        secondEscapeParent = await parentContent
          .waitFor({ state: "hidden", timeout: 3000 })
          .then(() => true)
          .catch(() => false);
        focusOnOpen = await page
          .evaluate(() => document.activeElement?.id === "open")
          .catch(() => false);
      }

      pushAssertion(
        subProfile,
        "isolated-gallery",
        0,
        "gallery-submenu-nested-escape-focus",
        subOpened && firstEscapeSubOnly && focusOnSubTrigger && secondEscapeParent && focusOnOpen,
        { subOpened, firstEscapeSubOnly, focusOnSubTrigger, secondEscapeParent, focusOnOpen },
      );
    } catch (err) {
      result.rejectedRuns.push({
        workload: "p3",
        profile: subProfile.id,
        condition: "isolated-gallery",
        visit: 0,
        stage: "submenu",
        reason: err?.message ?? String(err),
      });
    } finally {
      if (subSession?.context) await subSession.context.close().catch(() => {});
    }
  } else {
    result.notes.push("Skipped isolated gallery DropdownMenu submenu check: galleryBaseUrl is null.");
    pushAssertion(subProfile, "isolated-gallery", 0, "gallery-submenu-nested-escape-focus", null, {
      skipped: true,
      reason: "galleryBaseUrl is null",
    });
  }

  return result;
}
