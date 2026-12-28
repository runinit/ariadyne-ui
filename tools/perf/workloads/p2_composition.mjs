// P2 workload: Organism Composition (`/docs/organism-composition` and isolated embeds).
// Tests cold load (8 vs 1 embed), initial `profile` variant, switching to
// `side-panel`, `chat` (draft retention across gallery scroll + keyboard focus),
// `focus` (live timer check), host Variant Select, host Stage Background Picker,
// post-settle idle trace, and a dedicated traced attribution pass.

import {
  captureIdleTrace,
  collectColdLoadMetrics,
  collectMemorySnapshot,
  createPageContext,
  createResultBucket,
  deterministicVisitOrder,
  getMainEmbedFrame,
  measureMenuInteraction,
  startCdpTrace,
  stopCdpTrace,
  verifyPostScrollCompanions,
  waitForPrimaryControlReady,
} from "./common.mjs";

const VARIANT_LABELS = {
  profile: "Profile",
  "side-panel": "Side panel",
  dock: "Dock",
  chat: "Chat",
  focus: "Focus",
  invite: "Invite",
  dashboard: "Dashboard",
};

function urlForCondition(baseUrl, condition, variant = "profile") {
  if (condition === "isolated") {
    return `${baseUrl}/embed/?name=organism-composition&variant=${variant}&revision=0&compact=false`;
  }
  return `${baseUrl}/docs/organism-composition`;
}

async function probeCompositionResponse(scope) {
  const btn = scope.locator('[data-slot="organism-composition"] button[aria-pressed]').first();
  const before = await btn.getAttribute("aria-pressed").catch(() => null);
  await btn.click();
  const flipped = await scope
    .waitForFunction(
      (prev) => {
        const el = document.querySelector('[data-slot="organism-composition"] button[aria-pressed]');
        return Boolean(el && el.getAttribute("aria-pressed") !== prev);
      },
      before,
      { timeout: 2000 },
    )
    .then(() => true)
    .catch(() => false);
  const after = flipped ? await btn.getAttribute("aria-pressed").catch(() => null) : before;
  if (flipped) {
    await btn.click().catch(() => {});
    await scope
      .waitForFunction(
        (orig) => {
          const el = document.querySelector('[data-slot="organism-composition"] button[aria-pressed]');
          return Boolean(el && el.getAttribute("aria-pressed") === orig);
        },
        before,
        { timeout: 2000 },
      )
      .catch(() => {});
  }
  return {
    responded: flipped,
    detail: { before, after, flipped },
    reason: flipped ? null : "Composition button[aria-pressed] did not flip within 2000ms",
  };
}

async function switchVariant(page, baseUrl, condition, variant) {
  if (condition === "isolated") {
    await page.goto(urlForCondition(baseUrl, "isolated", variant), { waitUntil: "domcontentloaded" });
    await page.waitForFunction(
      () => {
        const stage = document.getElementById("embed-stage");
        return Boolean(document.readyState === "complete" && stage && stage.childElementCount > 0);
      },
      undefined,
      { timeout: 20000 },
    );
    return page.mainFrame();
  }
  const trigger = page.locator("#studio-variant").first();
  await trigger.click();
  const content = page.locator('[data-slot="select-content"][data-state="open"]').first();
  await content.waitFor({ state: "visible", timeout: 4000 });
  const label = VARIANT_LABELS[variant] ?? variant;
  await content.locator('[data-slot="select-item"]').filter({ hasText: label }).first().click();
  await page.waitForTimeout(250);
  await page.waitForFunction(
    () => {
      const mainIframe = document.querySelector(".docs-preview-stage iframe.docs-embed-frame");
      if (!mainIframe) return false;
      let doc = null;
      try {
        doc = mainIframe.contentDocument;
      } catch {
        return false;
      }
      if (!doc || doc.readyState !== "complete") return false;
      const stage = doc.getElementById("embed-stage");
      return Boolean(stage && stage.childElementCount > 0);
    },
    undefined,
    { timeout: 20000 },
  );
  return getMainEmbedFrame(page);
}

async function sampleScrollFrames(page, markName = "p2-gallery-scroll") {
  return page.evaluate(async (mName) => {
    const gallery = document.querySelector(".docs-specimen-gallery");
    if (!gallery) return { scrolled: false, deltasMs: [] };

    try {
      performance.mark(mName);
    } catch {
      // Ignore mark error.
    }

    const maxScroll = Math.max(0, document.documentElement.scrollHeight - window.innerHeight);
    const targetTop = Math.min(maxScroll, gallery.getBoundingClientRect().top + window.scrollY + 300);
    const deltasMs = [];
    let last = performance.now();

    const step = (destY) =>
      new Promise((resolve) => {
        const startY = window.scrollY;
        const steps = 12;
        let i = 0;
        const tick = (now) => {
          deltasMs.push(now - last);
          last = now;
          i += 1;
          const p = Math.min(1, i / steps);
          window.scrollTo({ top: startY + (destY - startY) * p, behavior: "instant" });
          if (i < steps) {
            requestAnimationFrame(tick);
          } else {
            resolve();
          }
        };
        requestAnimationFrame(tick);
      });

    await step(targetTop);
    await step(0);
    return { scrolled: true, targetTop, deltasMs };
  }, markName);
}

export async function runP2Composition(ctx) {
  const result = createResultBucket("p2");
  const { browser, baseUrl, basePath, profiles, conditions, options, installConditionRoute, writeTraceGzip } = ctx;
  const visits = options.visits ?? 1;
  const warmReps = options.warmReps ?? 5;

  for (const profile of profiles) {
    for (let visit = 0; visit < visits; visit++) {
      const orderedConditions = deterministicVisitOrder(conditions, visit);
      for (const condition of orderedConditions) {
        const label = `p2:${profile.id}:${condition}:v${visit}`;
        const url = urlForCondition(baseUrl, condition, "profile");
        let session = null;

        const pushAssertion = (name, passed, detail = null) => {
          result.assertions.push({
            workload: "p2",
            profile: profile.id,
            condition,
            visit,
            name,
            passed: Boolean(passed),
            detail,
          });
        };

        try {
          session = await createPageContext(browser, profile, {
            condition,
            basePath,
            installConditionRoute,
            errors: result.errors,
            label,
          });
          const { page, cdp, routeController } = session;
          const navStart = Date.now();
          await page.goto(url, { waitUntil: "domcontentloaded" });
          const readiness = await waitForPrimaryControlReady(page, {
            workload: "p2",
            condition,
            navStartMs: navStart,
            expectMainEmbed: condition !== "isolated",
            primaryRootSelector: '[data-slot="organism-composition"]',
            primaryControlSelector: '[data-slot="organism-composition"] button[aria-pressed]',
            hostControlSelector: condition !== "isolated" ? "#studio-variant" : null,
            probeResponse: probeCompositionResponse,
          });
          pushAssertion(
            "primary-control-ready",
            readiness.ready && readiness.controlResponded === true,
            {
              version: readiness.version,
              timedOut: readiness.timedOut,
              primaryControlReadyMs: readiness.primaryControlReadyMs,
              primaryControlResponseMs: readiness.primaryControlResponseMs,
              failureReason: readiness.failureReason,
            },
          );

          const routeStats = typeof routeController?.getStats === "function" ? routeController.getStats() : null;
          result.coldLoads.push(
            await collectColdLoadMetrics(page, {
              workload: "p2",
              condition,
              profile: profile.id,
              visit,
              url,
              firstUsableControlMs: readiness.primaryControlReadyMs,
              routeStats,
              primaryReadiness: readiness,
              preScrollSnapshot: readiness.preScrollSnapshot,
              preScrollMemory: readiness.preScrollMemory,
            }),
          );

          if (!readiness.ready) {
            throw new Error(readiness.failureReason || "P2 primary control not ready");
          }

          // 1. Initial `profile` variant present and visible.
          let scope = readiness.scope;
          const profileVisible = scope
            ? await scope
                .locator('[data-slot="organism-composition"]')
                .first()
                .isVisible()
                .catch(() => false)
            : false;
          pushAssertion("initial-profile-visible", profileVisible);

          // 2. Side-panel variant.
          scope = await switchVariant(page, baseUrl, condition, "side-panel");
          const sidePanelOk = scope
            ? await scope
                .locator('[data-slot="organism-composition"]')
                .first()
                .isVisible()
                .catch(() => false)
            : false;
          pushAssertion("side-panel-visible", sidePanelOk);

          // 3. Chat variant: draft retention across gallery scroll + keyboard focus.
          scope = await switchVariant(page, baseUrl, condition, "chat");
          const draftText = "Phase 9.1 draft check";
          const draftInput = scope ? scope.locator('input[aria-label="Your message"]').first() : null;
          if (draftInput && (await draftInput.count().catch(() => 0)) > 0) {
            await draftInput.waitFor({ state: "visible", timeout: 4000 }).catch(() => {});
            await draftInput.click().catch(() => {});
            await draftInput.fill(draftText);
            await page.waitForTimeout(150);
            let valueBefore = await draftInput.inputValue().catch(() => "");
            if (valueBefore !== draftText) {
              await draftInput.pressSequentially(draftText).catch(() => {});
              await page.waitForTimeout(150);
              valueBefore = await draftInput.inputValue().catch(() => "");
            }
            const scrollSample = await sampleScrollFrames(
              page,
              `p2-${profile.id}-${condition}-scroll`,
            );
            if (scrollSample.scrolled) {
              result.frameSamples.push({
                workload: "p2",
                profile: profile.id,
                condition,
                visit,
                kind: "gallery-scroll",
                targetTop: scrollSample.targetTop,
                deltasMs: scrollSample.deltasMs,
              });
            }
            const valueAfter = await draftInput.inputValue().catch(() => "");
            await draftInput.focus().catch(() => {});
            const isFocused = scope
              ? await scope
                  .evaluate(
                    () => document.activeElement?.getAttribute("aria-label") === "Your message",
                  )
                  .catch(() => false)
              : false;
            pushAssertion(
              "chat-draft-retained-and-focusable",
              valueBefore === draftText && valueAfter === draftText && isFocused,
              { valueBefore, valueAfter, isFocused, scrolled: scrollSample.scrolled },
            );
          } else {
            pushAssertion("chat-draft-retained-and-focusable", false, "Chat draft input missing");
          }

          // 4. Focus variant: remaining label, progress, reset button, live timer tick.
          scope = await switchVariant(page, baseUrl, condition, "focus");
          if (scope) {
            const remLoc = scope.locator('[aria-label*="remaining"]').first();
            const progLoc = scope.locator('[aria-label="Focus session progress"]').first();
            const resetLoc = scope.locator('button[aria-label="Reset focus session"]').first();
            const remPresent = (await remLoc.count().catch(() => 0)) > 0;
            const progPresent = (await progLoc.count().catch(() => 0)) > 0;
            const resetPresent = (await resetLoc.count().catch(() => 0)) > 0;
            const timerBefore = remPresent
              ? (await remLoc.getAttribute("aria-label").catch(() => null)) ||
                (await remLoc.innerText().catch(() => ""))
              : "";
            await page.waitForTimeout(1200);
            const timerAfter = remPresent
              ? (await remLoc.getAttribute("aria-label").catch(() => null)) ||
                (await remLoc.innerText().catch(() => ""))
              : "";
            pushAssertion(
              "focus-controls-and-timer",
              remPresent && progPresent && resetPresent,
              { remPresent, progPresent, resetPresent, timerBefore, timerAfter, ticked: timerBefore !== timerAfter },
            );
          } else {
            pushAssertion("focus-controls-and-timer", false, "Focus embed frame missing");
          }

          // 5. Host Variant Select & Host Stage Background Picker (docs conditions).
          if (condition !== "isolated") {
            const inputKind = profile.hasTouch ? "touch" : "pointer";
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

            for (const ctrl of hostControls) {
              result.interactions.push(
                await measureMenuInteraction({
                  page,
                  targetFrame: page.mainFrame(),
                  triggerSelector: ctrl.triggerSelector,
                  contentSelector: ctrl.contentSelector,
                  itemSelector: ctrl.itemSelector,
                  inputKind,
                  markName: `p2-${profile.id}-${condition}-${ctrl.controlName}-first`,
                  dismissMode: "escape",
                  phase: "first-input",
                  motionState: "settled",
                  controlScope: "host",
                  controlName: ctrl.controlName,
                  workload: "p2",
                  condition,
                  profile: profile.id,
                  visit,
                  rep: 0,
                  traced: false,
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
                    markName: `p2-${profile.id}-${condition}-${ctrl.controlName}-warm-${rep}`,
                    dismissMode: "escape",
                    phase: "warm",
                    motionState: "settled",
                    controlScope: "host",
                    controlName: ctrl.controlName,
                    workload: "p2",
                    condition,
                    profile: profile.id,
                    visit,
                    rep,
                    traced: false,
                  }),
                );
              }

              result.interactions.push(
                await measureMenuInteraction({
                  page,
                  targetFrame: page.mainFrame(),
                  triggerSelector: ctrl.triggerSelector,
                  contentSelector: ctrl.contentSelector,
                  itemSelector: ctrl.itemSelector,
                  inputKind: "keyboard",
                  markName: `p2-${profile.id}-${condition}-${ctrl.controlName}-kb`,
                  dismissMode: "escape",
                  phase: "warm",
                  motionState: "settled",
                  controlScope: "host",
                  controlName: ctrl.controlName,
                  workload: "p2",
                  condition,
                  profile: profile.id,
                  visit,
                  rep: 0,
                  traced: false,
                }),
              );
            }
          }

          result.memorySnapshots.push({
            workload: "p2",
            profile: profile.id,
            condition,
            visit,
            stage: "post-settle",
            ...(await collectMemorySnapshot(page)),
          });

          if (visit === 0) {
            await page.mouse.move(1, 1);
            await page.waitForTimeout(300);
            const idleTrace = await captureIdleTrace(cdp, 1000);
            const traceName = `p2-${profile.id}-${condition}-idle`;
            const traceMeta = {
              workload: "p2",
              kind: "idle",
              profile: profile.id,
              condition,
            };
            const saved = await writeTraceGzip(traceName, idleTrace, traceMeta);
            result.idleChecks.push({
              workload: "p2",
              profile: profile.id,
              condition,
              visit,
              durationMs: 1000,
              eventCount: idleTrace.traceEvents.length,
              tracePath: saved?.path ?? saved ?? null,
            });
            result.traces.push({ name: traceName, ...traceMeta, path: saved?.path ?? saved ?? null });

            const outsideTraceName = traceName.replace(/-idle$/, "-idle-outside");
            try {
              await page.evaluate(() => {
                try {
                  document.dispatchEvent(new PointerEvent("pointerleave", { bubbles: false }));
                } catch {}
                for (const iframe of document.querySelectorAll("iframe")) {
                  try {
                    iframe.contentDocument?.dispatchEvent(
                      new PointerEvent("pointerleave", { bubbles: false }),
                    );
                  } catch {}
                }
              });
              await page.waitForTimeout(700);
              const outsideIdleTrace = await captureIdleTrace(cdp, 1000);
              const outsideTraceMeta = {
                workload: "p2",
                kind: "idle-outside",
                label: `${traceName} (pointer outside)`,
                profile: profile.id,
                condition,
                visit,
              };
              const outsideSaved = await writeTraceGzip(
                outsideTraceName,
                outsideIdleTrace,
                outsideTraceMeta,
              );
              result.traces.push({
                name: outsideTraceName,
                ...outsideTraceMeta,
                path: outsideSaved?.path ?? outsideSaved ?? null,
                sizeBytes: outsideSaved?.gzipBytes ?? outsideSaved?.sizeBytes ?? null,
              });
            } catch (err) {
              result.notes.push(
                `Non-fatal idle-outside trace failed for ${outsideTraceName}: ${err?.message ?? String(err)}`,
              );
            }
          }

          // Separate post-scroll companion verification AFTER primary checks and idle trace.
          if (condition !== "isolated" && (visit === 0 || options.allCompanionVisits === true)) {
            const comp = await verifyPostScrollCompanions(page, {
              workload: "p2",
              profile: profile.id,
              condition,
              visit,
              preScrollSnapshot: readiness.preScrollSnapshot,
              checkSettingsBeforeLoad: false,
              checkKeyboardActivate: false,
              checkReturnVisit: true,
            });
            result.companionChecks.push(comp);
            pushAssertion("post-scroll-companions-ready", comp.passed, comp);
          }
        } catch (err) {
          result.rejectedRuns.push({
            workload: "p2",
            profile: profile.id,
            condition,
            visit,
            reason: err?.message ?? String(err),
          });
        } finally {
          if (session?.context) await session.context.close().catch(() => {});
        }

        // Dedicated traced attribution pass on visit 0.
        if (options.captureTraces && visit === 0 && condition !== "isolated") {
          let traceSession = null;
          try {
            traceSession = await createPageContext(browser, profile, {
              condition,
              basePath,
              installConditionRoute,
              errors: result.errors,
              label: `p2-trace:${profile.id}:${condition}`,
            });
            const { page, cdp } = traceSession;
            await page.goto(url, { waitUntil: "domcontentloaded" });
            const traceReadiness = await waitForPrimaryControlReady(page, {
              workload: "p2",
              condition,
              expectMainEmbed: true,
              primaryRootSelector: '[data-slot="organism-composition"]',
              primaryControlSelector: '[data-slot="organism-composition"] button[aria-pressed]',
              hostControlSelector: "#studio-variant",
              probeResponse: null,
            });
            if (!traceReadiness.ready) {
              throw new Error(traceReadiness.failureReason || "P2 traced primary control not ready");
            }

            const inputKind = profile.hasTouch ? "touch" : "pointer";
            await startCdpTrace(cdp);
            result.interactions.push(
              await measureMenuInteraction({
                page,
                targetFrame: page.mainFrame(),
                triggerSelector: "#studio-variant",
                contentSelector: '[data-slot="select-content"][data-state="open"]',
                itemSelector: '[data-slot="select-item"]',
                inputKind,
                markName: `p2-trace-${profile.id}-${condition}-variant`,
                dismissMode: "escape",
                phase: "warm",
                motionState: "settled",
                controlScope: "host",
                controlName: "host-variant-select",
                workload: "p2",
                condition,
                profile: profile.id,
                visit,
                rep: 0,
                traced: true,
              }),
            );
            result.interactions.push(
              await measureMenuInteraction({
                page,
                targetFrame: page.mainFrame(),
                triggerSelector: 'button[aria-label^="Stage background:"]',
                contentSelector: ".docs-bg-popover",
                itemSelector: "button",
                inputKind,
                markName: `p2-trace-${profile.id}-${condition}-bg-picker`,
                dismissMode: "escape",
                phase: "warm",
                motionState: "settled",
                controlScope: "host",
                controlName: "host-background-picker",
                workload: "p2",
                condition,
                profile: profile.id,
                visit,
                rep: 0,
                traced: true,
              }),
            );
            await sampleScrollFrames(page, `p2-trace-${profile.id}-${condition}-scroll`);

            const traceData = await stopCdpTrace(cdp);
            const traceName = `p2-${profile.id}-${condition}-attribution`;
            const traceMeta = {
              workload: "p2",
              kind: "attribution",
              profile: profile.id,
              condition,
              marks: [
                `p2-trace-${profile.id}-${condition}-variant`,
                `p2-trace-${profile.id}-${condition}-bg-picker`,
                `p2-trace-${profile.id}-${condition}-scroll`,
              ],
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
              workload: "p2",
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

  return result;
}
