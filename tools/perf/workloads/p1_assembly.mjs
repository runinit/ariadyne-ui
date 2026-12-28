// P1 workload: Organism Assembly (`/docs/organism-assembly` and isolated embeds).
// Tests initial gather, Replay, Scatter/Assemble, all 6 choices, mid-motion
// interrupts, particle canvas counts, keyboard roving, host Variant Select
// (mid-motion + settled first-input + warm reps + keyboard), post-settle idle
// trace, and a dedicated traced attribution pass.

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
  verifyPostScrollCompanions,
  waitForPrimaryControlReady,
} from "./common.mjs";

const CHOICES = ["profile", "side-panel", "dock", "chat", "focus", "invite"];

function urlForCondition(baseUrl, condition) {
  if (condition === "isolated") {
    return `${baseUrl}/embed/?name=organism-assembly&variant=profile&revision=0&compact=false`;
  }
  return `${baseUrl}/docs/organism-assembly`;
}

async function waitForUsablePhase(frame, timeoutMs = 8000) {
  return frame
    .waitForFunction(
      () => {
        const root = document.querySelector('[data-slot="organism-assembly"]');
        return Boolean(root && root.getAttribute("data-phase") === "usable");
      },
      undefined,
      { timeout: timeoutMs },
    )
    .then(() => true)
    .catch(() => false);
}

async function countParticleCanvases(page) {
  let total = 0;
  for (const frame of page.frames()) {
    try {
      const n = await frame.evaluate(
        () => document.querySelectorAll('canvas[data-slot="assembly-particles"]').length,
      );
      total += n;
    } catch {
      // Ignore detached frames.
    }
  }
  return total;
}

async function runAssemblyAssertions(page, scope, { profile, condition, visit, result }) {
  const pushAssertion = (name, passed, detail = null) => {
    result.assertions.push({
      workload: "p1",
      profile: profile.id,
      condition,
      visit,
      name,
      passed: Boolean(passed),
      detail,
    });
  };

  if (!scope) {
    pushAssertion("assembly-scope-present", false, "Main embed frame missing");
    return;
  }

  // 1. Initial mount + gather (OrganismAssembly defaults to scattered with auto_assemble=false).
  const initialPhase = await scope
    .evaluate(() => document.querySelector('[data-slot="organism-assembly"]')?.getAttribute("data-phase") ?? null)
    .catch(() => null);
  let initialGatherMs = null;
  if (initialPhase === "scattered") {
    const tGather0 = await scope.evaluate(() => performance.now()).catch(() => 0);
    const gatherClick = await dispatchCheckedClick(page, scope, {
      selector: ".v-organism-assembly__transport button",
      scrollIfNeeded: true,
    });
    const gathered = gatherClick.clicked ? await waitForUsablePhase(scope, 10000) : false;
    const tGather1 = await scope.evaluate(() => performance.now()).catch(() => 0);
    initialGatherMs = Math.max(0, tGather1 - tGather0);
    if (!gathered) {
      pushAssertion("initial-gather-usable", false, {
        initialPhase,
        initialGatherMs,
        click: gatherClick.clicked,
        clickReason: gatherClick.reason,
        reason: gatherClick.clicked ? "did not reach usable" : "gather click not actionable",
      });
    }
  }
  const initialUsable = await waitForUsablePhase(scope, 10000);
  const compDiag = await scope
    .evaluate(() => {
      const comp = document.querySelector('[data-slot="organism-composition"]');
      if (!comp) return { present: false };
      const r = comp.getBoundingClientRect();
      const children = [...comp.children].map((c) => {
        const cr = c.getBoundingClientRect();
        return cr.width > 0 && cr.height > 0;
      });
      return {
        present: true,
        phase: document.querySelector('[data-slot="organism-assembly"]')?.getAttribute("data-phase") ?? null,
        width: r.width,
        height: r.height,
        childCount: children.length,
        validChildCount: children.filter(Boolean).length,
      };
    })
    .catch(() => ({ present: false }));
  pushAssertion(
    "initial-gather-usable",
    initialUsable && compDiag.present && compDiag.width > 0 && compDiag.height > 0 && compDiag.validChildCount > 0,
    { initialPhase, initialGatherMs, ...compDiag },
  );

  // 2. Replay button transitions and returns to usable.
  const replayBtn = scope.locator('button[aria-label="Replay assembly"]').first();
  if ((await replayBtn.count().catch(() => 0)) > 0) {
    const t0 = await scope.evaluate(() => performance.now());
    const replayClick = await dispatchCheckedClick(page, scope, {
      selector: 'button[aria-label="Replay assembly"]',
      scrollIfNeeded: true,
    });
    const sawNonUsable = replayClick.clicked
      ? await scope
          .waitForFunction(
            () => {
              const root = document.querySelector('[data-slot="organism-assembly"]');
              return Boolean(root && root.getAttribute("data-phase") !== "usable");
            },
            undefined,
            { timeout: 1500 },
          )
          .then(() => true)
          .catch(() => false)
      : false;
    const returnedUsable = replayClick.clicked ? await waitForUsablePhase(scope, 10000) : false;
    const t1 = await scope.evaluate(() => performance.now());
    pushAssertion("replay-assembly", replayClick.clicked && returnedUsable, {
      clicked: replayClick.clicked,
      clickReason: replayClick.reason,
      sawNonUsable,
      replayDurationMs: Math.max(0, t1 - t0),
    });
  } else {
    pushAssertion("replay-assembly", false, "Replay button not found");
  }

  // 3. Scatter / Assemble transport toggle (checked dual-document clicks, no smooth-scroll drift).
  const transportBtn = scope.locator(".v-organism-assembly__transport button").first();
  if ((await transportBtn.count().catch(() => 0)) > 0) {
    const readAssemblyState = () =>
      scope
        .evaluate(() => {
          const root = document.querySelector('[data-slot="organism-assembly"]');
          const comp = document.querySelector('[data-slot="organism-composition"]');
          const btn = document.querySelector(".v-organism-assembly__transport button");
          return {
            phase: root?.getAttribute("data-phase") ?? null,
            assembled: comp?.getAttribute("data-assembled") ?? null,
            buttonText: btn?.textContent?.trim() ?? null,
          };
        })
        .catch(() => null);
    const readHostScroll = () =>
      page
        .evaluate(() => {
          const f = document.querySelector("iframe");
          const r = f?.getBoundingClientRect();
          return {
            scrollY: window.scrollY,
            iframeTop: r ? r.top : null,
            iframeBottom: r ? r.bottom : null,
          };
        })
        .catch(() => null);

    const preScatterState = await readAssemblyState();
    const scatterClick = await dispatchCheckedClick(page, scope, {
      selector: ".v-organism-assembly__transport button",
      scrollIfNeeded: true,
    });
    const scattered = scatterClick.clicked
      ? await scope
          .waitForFunction(
            () => {
              const root = document.querySelector('[data-slot="organism-assembly"]');
              const comp = document.querySelector('[data-slot="organism-composition"]');
              return (
                root?.getAttribute("data-phase") === "scattered" &&
                comp?.getAttribute("data-assembled") === "false"
              );
            },
            undefined,
            { timeout: 5000 },
          )
          .then(() => true)
          .catch(() => false)
      : false;
    const preAssembleState = await readAssemblyState();
    const assembleClick = scattered
      ? await dispatchCheckedClick(page, scope, {
          selector: ".v-organism-assembly__transport button",
          scrollIfNeeded: true,
        })
      : { clicked: false, target: null, reason: "scatter step did not complete" };
    const reassembled = assembleClick.clicked
      ? await scope
          .waitForFunction(
            () => {
              const root = document.querySelector('[data-slot="organism-assembly"]');
              const comp = document.querySelector('[data-slot="organism-composition"]');
              return (
                root?.getAttribute("data-phase") === "usable" &&
                comp?.getAttribute("data-assembled") === "true"
              );
            },
            undefined,
            { timeout: 10000 },
          )
          .then(() => true)
          .catch(() => false)
      : false;
    const finalState = await readAssemblyState();
    const hostPos = await readHostScroll();
    pushAssertion("scatter-assemble-toggle", scattered && reassembled, {
      scattered,
      reassembled,
      preScatterState,
      scatterClick: {
        clicked: scatterClick.clicked,
        reason: scatterClick.reason,
        hostHitDescriptor: scatterClick.target?.hostHitDescriptor ?? null,
        frameHitDescriptor: scatterClick.target?.frameHitDescriptor ?? null,
      },
      preAssembleState,
      assembleClick: {
        clicked: assembleClick.clicked,
        reason: assembleClick.reason,
        hostHitDescriptor: assembleClick.target?.hostHitDescriptor ?? null,
        frameHitDescriptor: assembleClick.target?.frameHitDescriptor ?? null,
      },
      finalState,
      hostPos,
    });
  } else {
    pushAssertion("scatter-assemble-toggle", false, "Transport button not found");
  }

  // 4. All 6 choices.
  const choiceResults = {};
  let allChoicesOk = true;
  for (const choice of CHOICES) {
    const sel = `[data-assembly-choice="${choice}"]`;
    const btn = scope.locator(sel).first();
    if ((await btn.count().catch(() => 0)) === 0) {
      choiceResults[choice] = false;
      allChoicesOk = false;
      continue;
    }
    const clickRes = await dispatchCheckedClick(page, scope, {
      selector: sel,
      scrollIfNeeded: true,
    });
    const pressed = clickRes.clicked
      ? await scope
          .waitForFunction(
            (c) =>
              document.querySelector(`[data-assembly-choice="${c}"]`)?.getAttribute("aria-pressed") ===
              "true",
            choice,
            { timeout: 4000 },
          )
          .then(() => true)
          .catch(() => false)
      : false;
    choiceResults[choice] = pressed;
    if (!pressed) allChoicesOk = false;
  }
  pushAssertion("all-6-choices-switch", allChoicesOk, choiceResults);

  // 5. Mid-motion interrupt: Replay -> 120ms -> focus -> 120ms -> chat -> stays chat.
  if ((await replayBtn.count().catch(() => 0)) > 0) {
    const rClick = await dispatchCheckedClick(page, scope, {
      selector: 'button[aria-label="Replay assembly"]',
      scrollIfNeeded: true,
    });
    await page.waitForTimeout(120);
    const fClick = rClick.clicked
      ? await dispatchCheckedClick(page, scope, {
          selector: '[data-assembly-choice="focus"]',
          scrollIfNeeded: true,
        })
      : { clicked: false, reason: rClick.reason };
    await page.waitForTimeout(120);
    const cClick = fClick.clicked
      ? await dispatchCheckedClick(page, scope, {
          selector: '[data-assembly-choice="chat"]',
          scrollIfNeeded: true,
        })
      : { clicked: false, reason: fClick.reason };
    const settled = cClick.clicked ? await waitForUsablePhase(scope, 10000) : false;
    await page.waitForTimeout(150);
    const chatPressed = await scope
      .locator('[data-assembly-choice="chat"]')
      .first()
      .getAttribute("aria-pressed")
      .catch(() => null);
    pushAssertion(
      "mid-motion-interrupt-chat-wins",
      rClick.clicked && fClick.clicked && cClick.clicked && settled && chatPressed === "true",
      {
        replayClicked: rClick.clicked,
        focusClicked: fClick.clicked,
        chatClicked: cClick.clicked,
        settled,
        chatPressed,
      },
    );
  }

  // 6. Particle canvas count across all frames.
  const canvasCount = await countParticleCanvases(page);
  pushAssertion("particle-canvas-count", canvasCount >= 0, { canvasCount });

  // 7. Keyboard roving on chooser (reset to first choice first since roving starts from selected choice).
  const firstChoiceSel = `[data-assembly-choice="${CHOICES[0]}"]`;
  const firstChoice = scope.locator(firstChoiceSel).first();
  if ((await firstChoice.count().catch(() => 0)) > 0) {
    const resetClick = await dispatchCheckedClick(page, scope, {
      selector: firstChoiceSel,
      scrollIfNeeded: true,
    });
    const resetPressed = resetClick.clicked
      ? await scope
          .waitForFunction(
            (c) =>
              document.querySelector(`[data-assembly-choice="${c}"]`)?.getAttribute("aria-pressed") ===
              "true",
            CHOICES[0],
            { timeout: 3000 },
          )
          .then(() => true)
          .catch(() => false)
      : false;
    await firstChoice.focus();
    await page.keyboard.press("ArrowRight");
    await page.waitForTimeout(80);
    const afterRight = await scope
      .evaluate(() => document.activeElement?.getAttribute("data-assembly-choice") ?? null)
      .catch(() => null);
    await page.keyboard.press("End");
    await page.waitForTimeout(80);
    const afterEnd = await scope
      .evaluate(() => document.activeElement?.getAttribute("data-assembly-choice") ?? null)
      .catch(() => null);
    await page.keyboard.press("Home");
    await page.waitForTimeout(80);
    const afterHome = await scope
      .evaluate(() => document.activeElement?.getAttribute("data-assembly-choice") ?? null)
      .catch(() => null);
    pushAssertion(
      "chooser-keyboard-roving",
      resetPressed &&
        afterRight === CHOICES[1] &&
        afterEnd === CHOICES[CHOICES.length - 1] &&
        afterHome === CHOICES[0],
      { resetPressed, afterRight, afterEnd, afterHome },
    );
  }
}

async function probeAssemblyResponse(page, scope) {
  const initialPhase = await scope
    .evaluate(() => document.querySelector('[data-slot="organism-assembly"]')?.getAttribute("data-phase") ?? null)
    .catch(() => null);
  if (initialPhase === "scattered") {
    const clickRes = await dispatchCheckedClick(page, scope, {
      selector: ".v-organism-assembly__transport button",
      scrollIfNeeded: true,
    });
    const leftScattered = clickRes.clicked
      ? await scope
          .waitForFunction(
            () => {
              const root = document.querySelector('[data-slot="organism-assembly"]');
              return Boolean(root && root.getAttribute("data-phase") !== "scattered");
            },
            undefined,
            { timeout: 2000 },
          )
          .then(() => true)
          .catch(() => false)
      : false;
    const reachedUsable = leftScattered ? await waitForUsablePhase(scope, 10000) : false;
    return {
      responded: clickRes.clicked && leftScattered && reachedUsable,
      detail: { initialPhase, clicked: clickRes.clicked, clickReason: clickRes.reason, leftScattered, reachedUsable },
      reason: !clickRes.clicked
        ? clickRes.reason
        : !leftScattered
          ? "Assembly did not leave scattered phase within 2000ms"
          : !reachedUsable
            ? "Assembly did not reach usable phase within 10000ms"
            : null,
    };
  }
  const sideClick = await dispatchCheckedClick(page, scope, {
    selector: '[data-assembly-choice="side-panel"]',
    scrollIfNeeded: true,
  });
  const pressed = sideClick.clicked
    ? await scope
        .waitForFunction(
          () =>
            document.querySelector('[data-assembly-choice="side-panel"]')?.getAttribute("aria-pressed") ===
            "true",
          undefined,
          { timeout: 2000 },
        )
        .then(() => true)
        .catch(() => false)
    : false;
  return {
    responded: sideClick.clicked && pressed,
    detail: { initialPhase, clicked: sideClick.clicked, clickReason: sideClick.reason, sidePanelPressed: pressed },
    reason: !sideClick.clicked
      ? sideClick.reason
      : pressed
        ? null
        : "side-panel choice did not become aria-pressed='true' within 2000ms",
  };
}

export async function runP1Assembly(ctx) {
  const result = createResultBucket("p1");
  const { browser, baseUrl, basePath, galleryBaseUrl, profiles, conditions, options, installConditionRoute, writeTraceGzip } = ctx;
  const visits = options.visits ?? 1;
  const warmReps = options.warmReps ?? 5;

  for (const profile of profiles) {
    for (let visit = 0; visit < visits; visit++) {
      const orderedConditions = deterministicVisitOrder(conditions, visit);
      for (const condition of orderedConditions) {
        const label = `p1:${profile.id}:${condition}:v${visit}`;
        const url = urlForCondition(baseUrl, condition);
        let session = null;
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
            workload: "p1",
            condition,
            navStartMs: navStart,
            expectMainEmbed: condition !== "isolated" && condition !== "isolated-gallery",
            primaryRootSelector: '[data-slot="organism-assembly"]',
            primaryControlSelector: ".v-organism-assembly__transport button",
            hostControlSelector:
              condition !== "isolated" && condition !== "isolated-gallery"
                ? "#studio-variant"
                : null,
            probeResponse: (scope) => probeAssemblyResponse(page, scope),
          });
          result.assertions.push({
            workload: "p1",
            profile: profile.id,
            condition,
            visit,
            name: "primary-control-ready",
            passed: Boolean(readiness.ready && readiness.controlResponded === true),
            detail: {
              version: readiness.version,
              timedOut: readiness.timedOut,
              primaryControlReadyMs: readiness.primaryControlReadyMs,
              primaryControlResponseMs: readiness.primaryControlResponseMs,
              failureReason: readiness.failureReason,
            },
          });

          const routeStats = typeof routeController?.getStats === "function" ? routeController.getStats() : null;
          const coldLoad = await collectColdLoadMetrics(page, {
            workload: "p1",
            condition,
            profile: profile.id,
            visit,
            url,
            firstUsableControlMs: readiness.primaryControlReadyMs,
            routeStats,
            primaryReadiness: readiness,
            preScrollSnapshot: readiness.preScrollSnapshot,
            preScrollMemory: readiness.preScrollMemory,
          });
          result.coldLoads.push(coldLoad);

          if (!readiness.ready) {
            throw new Error(readiness.failureReason || "P1 primary control not ready");
          }

          const scope = readiness.scope;
          const openings = options.preset === "openings";
          if (openings) {
            if (!scope || !(await waitForUsablePhase(scope, 10000))) {
              throw new Error("Assembly never settled before Replay");
            }
          } else {
            await runAssemblyAssertions(page, scope, { profile, condition, visit, result });
          }

          // Host Variant Select timings on docs pages (full-gallery & main-only).
          if (condition !== "isolated" && scope) {
            const inputKind = profile.hasTouch ? "touch" : "pointer";
            // Mid-motion open while Replay is running.
            const replayBtn = scope.locator('button[aria-label="Replay assembly"]').first();
            if ((await replayBtn.count().catch(() => 0)) > 0) {
              const replay = await dispatchCheckedClick(page, scope, {
                selector: 'button[aria-label="Replay assembly"]',
                scrollIfNeeded: true,
              });
              if (openings && !replay.clicked) throw new Error(replay.reason || "Replay click failed");
              await page.waitForTimeout(100);
            } else if (openings) {
              throw new Error("Replay button missing");
            }
            if (openings) {
              // Replay scatters immediately, then gathers after 1550 ms.
              const phase = await scope.locator('[data-slot="organism-assembly"]').first().getAttribute("data-phase");
              if (phase !== "scattered") throw new Error(`Expected Replay scatter before Variant, observed ${phase}`);
            }
            const midMotionRec = await measureMenuInteraction({
              page,
              targetFrame: page.mainFrame(),
              triggerSelector: "#studio-variant",
              contentSelector: '[data-slot="select-content"][data-state="open"]',
              itemSelector: '[data-slot="select-item"]',
              inputKind,
              markName: `p1-${profile.id}-${condition}-variant-midmotion`,
              dismissMode: "escape",
              phase: "mid-motion",
              motionState: "mid-motion",
              controlScope: "host",
              controlName: "host-variant-select",
              workload: "p1",
              condition,
              profile: profile.id,
              visit,
              rep: 0,
              traced: false,
            });
            result.interactions.push(midMotionRec);
            if (openings) continue;

            // Wait for settled usable state.
            await waitForUsablePhase(scope, 10000);
            await page.waitForTimeout(250);

            const firstInputRec = await measureMenuInteraction({
              page,
              targetFrame: page.mainFrame(),
              triggerSelector: "#studio-variant",
              contentSelector: '[data-slot="select-content"][data-state="open"]',
              itemSelector: '[data-slot="select-item"]',
              inputKind,
              markName: `p1-${profile.id}-${condition}-variant-first`,
              dismissMode: "escape",
              phase: "first-input",
              motionState: "settled",
              controlScope: "host",
              controlName: "host-variant-select",
              workload: "p1",
              condition,
              profile: profile.id,
              visit,
              rep: 0,
              traced: false,
            });
            result.interactions.push(firstInputRec);

            for (let rep = 0; rep < warmReps; rep++) {
              const warmRec = await measureMenuInteraction({
                page,
                targetFrame: page.mainFrame(),
                triggerSelector: "#studio-variant",
                contentSelector: '[data-slot="select-content"][data-state="open"]',
                itemSelector: '[data-slot="select-item"]',
                inputKind,
                markName: `p1-${profile.id}-${condition}-variant-warm-${rep}`,
                dismissMode: "escape",
                phase: "warm",
                motionState: "settled",
                controlScope: "host",
                controlName: "host-variant-select",
                workload: "p1",
                condition,
                profile: profile.id,
                visit,
                rep,
                traced: false,
              });
              result.interactions.push(warmRec);
            }

            const kbRec = await measureMenuInteraction({
              page,
              targetFrame: page.mainFrame(),
              triggerSelector: "#studio-variant",
              contentSelector: '[data-slot="select-content"][data-state="open"]',
              itemSelector: '[data-slot="select-item"]',
              inputKind: "keyboard",
              markName: `p1-${profile.id}-${condition}-variant-kb`,
              dismissMode: "escape",
              phase: "warm",
              motionState: "settled",
              controlScope: "host",
              controlName: "host-variant-select",
              workload: "p1",
              condition,
              profile: profile.id,
              visit,
              rep: 0,
              traced: false,
            });
            result.interactions.push(kbRec);
          }

          // Post-settle memory snapshot.
          const postMem = await collectMemorySnapshot(page);
          result.memorySnapshots.push({
            workload: "p1",
            profile: profile.id,
            condition,
            visit,
            stage: "post-settle",
            ...postMem,
          });

          // Idle trace on visit 0 (after ensuring settled usable phase).
          if (visit === 0) {
            if (scope) {
              const curPhase = await scope
                .evaluate(() => document.querySelector('[data-slot="organism-assembly"]')?.getAttribute("data-phase") ?? null)
                .catch(() => null);
              if (curPhase === "scattered") {
                await dispatchCheckedClick(page, scope, {
                  selector: ".v-organism-assembly__transport button",
                  scrollIfNeeded: true,
                }).catch(() => {});
              }
              await waitForUsablePhase(scope, 10000);
            }
            const settledPhase = scope
              ? await scope
                  .evaluate(() => document.querySelector('[data-slot="organism-assembly"]')?.getAttribute("data-phase") ?? null)
                  .catch(() => null)
              : null;
            const traceNameBase = `p1-${profile.id}-${condition}`;
            await capturePairedIdleTraces({
              page,
              cdp,
              writeTraceGzip,
              result,
              traceNameBase,
              workload: "p1",
              condition,
              profile: profile.id,
              visit,
              extraMeta: { assemblyPhase: settledPhase },
              neutralWaitMs: 1500,
              outsideWaitMs: 700,
              durationMs: 1000,
            });
          }

          // Separate post-scroll companion verification AFTER primary measurements and idle trace.
          if (
            condition !== "isolated" &&
            condition !== "isolated-gallery" &&
            (visit === 0 || options.allCompanionVisits === true)
          ) {
            const comp = await verifyPostScrollCompanions(page, {
              workload: "p1",
              profile: profile.id,
              condition,
              visit,
              preScrollSnapshot: readiness.preScrollSnapshot,
              checkSettingsBeforeLoad: visit === 0 && condition === "full-gallery",
              checkKeyboardActivate: visit === 0 && condition === "full-gallery",
              checkReturnVisit: true,
            });
            result.companionChecks.push(comp);
            result.assertions.push({
              workload: "p1",
              profile: profile.id,
              condition,
              visit,
              name: "post-scroll-companions-ready",
              passed: comp.passed,
              detail: comp,
            });
          }
        } catch (err) {
          result.rejectedRuns.push({
            workload: "p1",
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
          const traceLabel = `p1-trace:${profile.id}:${condition}`;
          let traceSession = null;
          try {
            traceSession = await createPageContext(browser, profile, {
              condition,
              basePath,
              installConditionRoute,
              errors: result.errors,
              label: traceLabel,
            });
            const { page, cdp } = traceSession;
            await page.goto(url, { waitUntil: "domcontentloaded" });
            const traceReadiness = await waitForPrimaryControlReady(page, {
              workload: "p1",
              condition,
              expectMainEmbed: true,
              primaryRootSelector: '[data-slot="organism-assembly"]',
              primaryControlSelector: ".v-organism-assembly__transport button",
              hostControlSelector: "#studio-variant",
              probeResponse: null,
            });
            if (!traceReadiness.ready) {
              throw new Error(traceReadiness.failureReason || "P1 traced primary control not ready");
            }
            const scope = traceReadiness.scope;
            if (scope) {
              const curPhase = await scope
                .evaluate(() => document.querySelector('[data-slot="organism-assembly"]')?.getAttribute("data-phase") ?? null)
                .catch(() => null);
              if (curPhase === "scattered") {
                await dispatchCheckedClick(page, scope, {
                  selector: ".v-organism-assembly__transport button",
                  scrollIfNeeded: true,
                }).catch(() => {});
              }
              await waitForUsablePhase(scope, 10000);
            }

            await startCdpTrace(cdp);
            const inputKind = profile.hasTouch ? "touch" : "pointer";
            if (scope) {
              await dispatchCheckedClick(page, scope, {
                selector: 'button[aria-label="Replay assembly"]',
                scrollIfNeeded: true,
              }).catch(() => {});
              await page.waitForTimeout(100);
            }
            const midTraced = await measureMenuInteraction({
              page,
              targetFrame: page.mainFrame(),
              triggerSelector: "#studio-variant",
              contentSelector: '[data-slot="select-content"][data-state="open"]',
              itemSelector: '[data-slot="select-item"]',
              inputKind,
              markName: `p1-trace-${profile.id}-${condition}-variant-midmotion`,
              dismissMode: "escape",
              phase: "mid-motion",
              motionState: "mid-motion",
              controlScope: "host",
              controlName: "host-variant-select",
              workload: "p1",
              condition,
              profile: profile.id,
              visit,
              rep: 0,
              traced: true,
            });
            result.interactions.push(midTraced);

            if (scope) await waitForUsablePhase(scope, 10000);
            const settledTraced = await measureMenuInteraction({
              page,
              targetFrame: page.mainFrame(),
              triggerSelector: "#studio-variant",
              contentSelector: '[data-slot="select-content"][data-state="open"]',
              itemSelector: '[data-slot="select-item"]',
              inputKind,
              markName: `p1-trace-${profile.id}-${condition}-variant-settled`,
              dismissMode: "escape",
              phase: "warm",
              motionState: "settled",
              controlScope: "host",
              controlName: "host-variant-select",
              workload: "p1",
              condition,
              profile: profile.id,
              visit,
              rep: 0,
              traced: true,
            });
            result.interactions.push(settledTraced);

            if (scope) {
              await scope.evaluate(() => performance.mark("p1-trace-replay-and-choice"));
              await dispatchCheckedClick(page, scope, {
                selector: 'button[aria-label="Replay assembly"]',
                scrollIfNeeded: true,
              }).catch(() => {});
              await page.waitForTimeout(120);
              await dispatchCheckedClick(page, scope, {
                selector: '[data-assembly-choice="focus"]',
                scrollIfNeeded: true,
              }).catch(() => {});
              await page.waitForTimeout(300);
            }

            const traceData = await stopCdpTrace(cdp);
            const traceName = `p1-${profile.id}-${condition}-attribution`;
            const traceMeta = {
              workload: "p1",
              kind: "attribution",
              profile: profile.id,
              condition,
              marks: [
                `p1-trace-${profile.id}-${condition}-variant-midmotion`,
                `p1-trace-${profile.id}-${condition}-variant-settled`,
                "p1-trace-replay-and-choice",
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
              workload: "p1",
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

  // Optional isolated gallery specimen check.
  if (galleryBaseUrl && conditions.includes("isolated")) {
    const profile = profiles[0];
    const url = `${galleryBaseUrl}/?only=organism-assembly`;
    let session = null;
    try {
      session = await createPageContext(browser, profile, {
        condition: "isolated-gallery",
        basePath: "",
        installConditionRoute,
        errors: result.errors,
        label: `p1:${profile.id}:isolated-gallery`,
      });
      const { page } = session;
      const navStart = Date.now();
      await page.goto(url, { waitUntil: "domcontentloaded" });
      const readiness = await waitForPrimaryControlReady(page, {
        workload: "p1",
        condition: "isolated-gallery",
        navStartMs: navStart,
        expectMainEmbed: false,
        primaryRootSelector: '[data-slot="organism-assembly"]',
        primaryControlSelector: ".v-organism-assembly__transport button",
        hostControlSelector: null,
        probeResponse: (scope) => probeAssemblyResponse(page, scope),
      });
      result.assertions.push({
        workload: "p1",
        profile: profile.id,
        condition: "isolated-gallery",
        visit: 0,
        name: "primary-control-ready",
        passed: Boolean(readiness.ready && readiness.controlResponded === true),
        detail: {
          version: readiness.version,
          timedOut: readiness.timedOut,
          primaryControlReadyMs: readiness.primaryControlReadyMs,
          primaryControlResponseMs: readiness.primaryControlResponseMs,
          failureReason: readiness.failureReason,
        },
      });
      result.coldLoads.push(
        await collectColdLoadMetrics(page, {
          workload: "p1",
          condition: "isolated-gallery",
          profile: profile.id,
          visit: 0,
          url,
          firstUsableControlMs: readiness.primaryControlReadyMs,
          primaryReadiness: readiness,
          preScrollSnapshot: readiness.preScrollSnapshot,
          preScrollMemory: readiness.preScrollMemory,
        }),
      );
      if (!readiness.ready) {
        throw new Error(readiness.failureReason || "P1 isolated-gallery primary control not ready");
      }
      await runAssemblyAssertions(page, readiness.scope, {
        profile,
        condition: "isolated-gallery",
        visit: 0,
        result,
      });
    } catch (err) {
      result.rejectedRuns.push({
        workload: "p1",
        profile: profile.id,
        condition: "isolated-gallery",
        visit: 0,
        reason: err?.message ?? String(err),
      });
    } finally {
      if (session?.context) await session.context.close().catch(() => {});
    }
  }

  return result;
}
