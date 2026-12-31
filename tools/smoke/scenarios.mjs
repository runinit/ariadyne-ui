import {
  checkNonOverlappingWeekDays, chooseOption, ensureDatePickerOpen, navigateCalendarTo,
  primaryScope, recordGlideTrace, untilReady, waitEmbeds, waitForAttributeChange,
  waitForChange, waitForSettled, waitForTextChange, waitForTransformChange,
} from "./helpers.mjs";

function scenario(context, name, tags, run) {
  const groups = ["all", context, name, ...tags];
  if (context === "mobile-320") groups.push("mobile", "narrow");
  if (tags.includes("overlays")) groups.push("overlay");
  return { id: `${context}-${name}`, context, tags: groups, run };
}

export const scenarios = [
  scenario("desktop", "home", ["shape-studio", "embeds", "motion"], async ({ page, base, check }) => {
    // Home: hero OrganismAssembly + ShapeStudio live contour morphing
    await untilReady(page, `${base}/`, { home: true });

    const homeOverflow = await page.evaluate(
      () => document.documentElement.scrollWidth - window.innerWidth,
    );
    check("desktop home zero overflow", homeOverflow <= 0, `overflow=${homeOverflow}px`);

    const studioWrap = page.locator(".launch-shape-studio-wrap");
    await studioWrap.scrollIntoViewIfNeeded();
    await waitEmbeds(page, { onlyInView: true });
    await studioWrap.locator("iframe.docs-embed-frame").first().waitFor();
    const studioFrame = page.frameLocator(".launch-shape-studio-wrap iframe.docs-embed-frame").first();
    const artwork = studioFrame.locator('[data-slot="shape-artwork"] path').first();
    await studioFrame.locator('[data-slot="shape-artwork"] path[d]:not([d=""])').first().waitFor({ state: "attached" });
    const path1 = await artwork.getAttribute("d");
    await page.waitForFunction((before) => {
      const frame = document.querySelector(".launch-shape-studio-wrap iframe.docs-embed-frame");
      const d = frame?.contentDocument?.querySelector('[data-slot="shape-artwork"] path')?.getAttribute("d");
      return d && d !== before;
    }, path1, { timeout: 5000 });
    const path2 = await artwork.getAttribute("d");
    check("desktop ShapeStudio live morph", Boolean(path1 && path2 && path1 !== path2));
  }),

  scenario("desktop", "button", [], async ({ page, base, check }) => {
    await untilReady(page, `${base}/docs/button`);
    const { scope } = await primaryScope(page);
    await scope.getByRole("button", { name: "Save changes", exact: true }).first().click();
    const status = scope.locator('[role="status"]').filter({ hasText: "Activations: 1" }).first();
    await status.waitFor();
    check("desktop Button activates once", (await status.innerText()).includes("Activations: 1 · State: ready"));
  }),

  scenario("desktop", "ariadyne-extensions", ["catalog", "blocks"], async ({ page, base, check }) => {
    // Catalog lists native Ariadyne extensions + blocks and filters them cleanly
    await untilReady(page, `${base}/docs`, { catalog: true });
    await page.getByRole("button", { name: "Blocks (8)", exact: true }).click();
    await page.getByRole("link", { name: /Saved View Picker/ }).first().waitFor();
    const blockCards = await page.locator(".docs-catalog-card").count();
    check("desktop catalog Blocks filter shows 8 blocks", blockCards === 8, `count=${blockCards}`);

    // Inline Ariadyne component guide renders interactively with zero embed iframes
    await untilReady(page, `${base}/docs/applied-filters`);
    const { scope } = await primaryScope(page);
    const removeRegion = scope.getByRole("button", { name: /Remove Region: Europe/ }).first();
    await removeRegion.waitFor();
    await removeRegion.click();
    await removeRegion.waitFor({ state: "detached" });
    const iframeCount = await page.locator("iframe.docs-embed-frame").count();
    check(
      "desktop /docs/applied-filters removes criterion inline",
      iframeCount === 0,
      `iframes=${iframeCount}`,
    );

    // Inline reusable block guide shows ariadyne_ui::blocks API and interactive SavedViewPicker
    await untilReady(page, `${base}/docs/saved-view-picker`);
    const blockText = await page.locator("#docs-main").innerText();
    const select = page.locator("#docs-saved-view").first();
    await select.waitFor();
    await select.selectOption("at-capacity");
    check(
      "desktop /docs/saved-view-picker renders inline block guide",
      blockText.includes("ariadyne_ui::blocks") && (await select.inputValue()) === "at-capacity",
      `value=${await select.inputValue()}`,
    );
  }),

  scenario("desktop", "button-group", [], async ({ page, base, check }) => {
    // ButtonGroup: .v-seg class & pill radius preserved when optional class=None
    await untilReady(page, `${base}/docs/button-group`);
    const bg = await page.locator('[data-slot="button-group"]').first().evaluate((el) => ({
      hasSeg: el.classList.contains("v-seg"),
      radius: getComputedStyle(el).borderRadius,
      display: getComputedStyle(el).display,
    }));
    check(
      "desktop ButtonGroup .v-seg rail",
      bg.hasSeg && bg.radius !== "0px" && bg.display.includes("flex"),
      JSON.stringify(bg),
    );
  }),

  scenario("desktop", "textarea", ["forms"], async ({ page, base, check }) => {
    // Textarea: dark mode + Composer + Square corners -> zero duplicate inner corners
    await untilReady(page, `${base}/docs/textarea`);
    await page.evaluate(() => document.documentElement.setAttribute("data-mode", "dark"));
    await chooseOption(page, "Composer");
    await chooseOption(page, "Square", 2);

    const taEl = page.locator("textarea.v-textarea").first();
    await taEl.focus();
    await taEl.and(page.locator(":focus")).waitFor();
    await waitForSettled(taEl);
    const taDiag = await taEl.evaluate((el) => ({
      radius: getComputedStyle(el).borderRadius,
      shadow: getComputedStyle(el).boxShadow,
      bg: getComputedStyle(el).backgroundColor,
      compRadius: getComputedStyle(el.closest('[data-slot="textarea-composer"]')).borderRadius,
    }));
    check(
      "dark square TextareaComposer single corner",
      taDiag.radius === "0px" &&
        taDiag.compRadius === "0px" &&
        taDiag.shadow === "none" &&
        taDiag.bg === "rgba(0, 0, 0, 0)",
      JSON.stringify(taDiag),
    );
    await page.evaluate(() => document.documentElement.setAttribute("data-mode", "light"));
  }),

  scenario("desktop", "breadcrumb", ["overlays"], async ({ page, base, check }) => {
    // Breadcrumb: Pocket hides trailing separator & opens ancestor dropdown
    await untilReady(page, `${base}/docs/breadcrumb`);
    await chooseOption(page, "Pocket");
    await page.locator('[data-slot="breadcrumb"][data-presentation="pocket"]').first().waitFor();

    const hiddenSeps = await page
      .locator(
        '[data-slot="breadcrumb"][data-presentation="pocket"] [data-slot="breadcrumb-item"]:last-child > [data-slot="breadcrumb-separator"]',
      )
      .evaluateAll((els) => els.map((e) => getComputedStyle(e).display));
    await page.locator(".v-breadcrumb-overflow").first().click();
    await page.locator('[role="menuitem"]').nth(1).waitFor();
    const ancestorItems = await page.locator('[role="menuitem"]').allInnerTexts();
    check(
      "Breadcrumb Pocket separator hidden + dropdown",
      hiddenSeps.length > 0 && hiddenSeps.every((d) => d === "none") && ancestorItems.length >= 2,
      JSON.stringify({ hiddenSeps, ancestorItems }),
    );
  }),

  scenario("desktop", "navigation-menu", ["embeds", "overlays"], async ({ page, base, check }) => {
    // NavigationMenu: select Shelf (default is Directory) & click destination without iframe 404
    await untilReady(page, `${base}/docs/navigation-menu`);
    await chooseOption(page, "Shelf");
    const navFrame = page.frameLocator("iframe.docs-embed-frame").first();
    await navFrame.locator('#embed-stage[data-variant="shelf"]').waitFor();
    await page
      .locator("iframe.docs-embed-frame")
      .first()
      .evaluate((el) => el.scrollIntoView({ block: "center", behavior: "instant" }));
    await navFrame.getByRole("button", { name: "Collections" }).click();
    await navFrame.locator('[data-slot="navigation-menu-content"][data-state="open"]').first().waitFor();
    const ideas = navFrame.getByRole("link", { name: /Ideas/ });
    await ideas.waitFor({ state: "visible" });
    await waitForSettled(ideas);
    await ideas.click();
    await navFrame.locator(".v-navigation-example__result").filter({ hasText: "Collection: Ideas" }).waitFor();
    const navText = await navFrame.locator(".v-navigation-example__result").innerText();
    const navBody = await navFrame.locator("body").innerText();
    check(
      "NavigationMenu click updates locally without 404",
      navText.includes("Collection: Ideas") && !navBody.includes("404"),
      navText.replace(/\s+/g, " "),
    );
  }),

  scenario("desktop", "menubar", ["embeds", "overlays"], async ({ page, base, check }) => {
    await untilReady(page, `${base}/docs/menubar`);
    const frame = page.frameLocator("iframe.docs-embed-frame").first();
    await frame.getByRole("menuitem", { name: "Notebook", exact: true }).click();
    await frame.locator('[data-slot="menubar-item"]').filter({ hasText: "Save" }).click();
    const output = frame.getByRole("status").filter({ hasText: "Saved" }).first();
    await output.waitFor();
    check("desktop Menubar Notebook > Save", (await output.innerText()).trim() === "Saved");
  }),

  scenario("desktop", "hover-card", ["overlays"], async ({ page, base, check }) => {
    // HoverCard: inline full-viewport overlay (no iframe, no 404, unclipped card height)
    const notFound = [];
    const onResponse = (res) => {
      if (res.status() === 404) notFound.push(res.url());
    };
    page.on("response", onResponse);
    try {
      await untilReady(page, `${base}/docs/hover-card`);
      const iframeCount = await page.locator("iframe.docs-embed-frame").count();
      const trigger = page.locator('[data-slot="hover-card-trigger"]').first();
      await trigger.click();
      await page.locator('[data-slot="hover-card-trigger"][data-state="open"]').first().waitFor();
      const content = page.locator('[data-slot="hover-card-content"]').first();
      await content.waitFor({ state: "visible" });
      await waitForSettled(content);
      const box = await content.boundingBox();
      const height = box ? Math.round(box.height) : 0;
      const bodyText = await page.locator("body").innerText();
      check(
        "HoverCard inline open unclipped height without 404",
        iframeCount === 0 && height > 240 && notFound.length === 0 && !bodyText.includes("404"),
        JSON.stringify({ iframeCount, height, notFound }),
      );
    } finally {
      page.off("response", onResponse);
    }
  }),

  scenario("desktop", "tabs", ["embeds", "motion"], async ({ page, base, check }) => {
    // Tabs: Notebook glide moves --glide-x cleanly with intermediate frame between start and end
    await untilReady(page, `${base}/docs/tabs`);
    const tabsFrame = page.frameLocator("iframe.docs-embed-frame").first();
    const tabList = tabsFrame.locator('[data-slot="tabs-list"]').first();
    const xBefore = await tabList.evaluate((el) =>
      (el.querySelector(":scope > .v-glide__pill") || el).style.getPropertyValue("--glide-x"),
    );
    const trace = await recordGlideTrace(
      tabList,
      () => tabsFrame.locator('[data-slot="tabs-trigger"]').nth(2).click(),
      650,
    );
    const xAfter = trace.finalRaw;
    const startNum = Number.parseFloat(xBefore) || 0;
    const endNum = Number.parseFloat(xAfter) || 0;
    const lo = Math.min(startNum, endNum) + 0.5;
    const hi = Math.max(startNum, endNum) - 0.5;
    const intermediate = trace.samples
      .map((s) => Number.parseFloat(s.raw))
      .filter((v) => Number.isFinite(v) && v > lo && v < hi);
    check(
      "Tabs glide updates --glide-x",
      xBefore !== xAfter && Boolean(xAfter) && intermediate.length > 0,
      `${xBefore} -> [${intermediate.slice(0, 3).map((v) => `${v.toFixed(1)}px`).join(", ")}] (${intermediate.length} mid) -> ${xAfter}`,
    );
  }),

  scenario("desktop", "bento-grid", ["embeds", "motion"], async ({ page, base, check }) => {
    // BentoGrid: Interlock renders visible SVG in both primary BentoBuilder & Variants gallery, and Reshape morphs paths
    await untilReady(page, `${base}/docs/bento-grid`);
    await chooseOption(page, "Interlock");

    await waitEmbeds(page);
    const bentoPrimary = page.frameLocator("iframe.docs-embed-frame").first();
    await bentoPrimary.locator('[data-slot="bento-grid"][data-variant="interlock"] svg.v-bento__paint path').nth(5).waitFor({ state: "attached" });
    const b1 = await bentoPrimary.locator("svg.v-bento__paint").first().evaluate((svg) => ({
      display: getComputedStyle(svg).display,
      w: svg.getBoundingClientRect().width,
      paths: svg.querySelectorAll("path").length,
      d0: svg.querySelector("path")?.getAttribute("d") || "",
    }));
    await bentoPrimary.getByRole("button", { name: /Reshape edges/i }).click();
    await waitForAttributeChange(page, bentoPrimary.locator("svg.v-bento__paint path").first(), "d", b1.d0);
    const b1After = await bentoPrimary.locator("svg.v-bento__paint path").first().getAttribute("d");
    const bentoVariantsInterlockWrap = page
      .locator('.docs-specimen[data-compact="true"][data-variant="interlock"]')
      .first();
    await bentoVariantsInterlockWrap.scrollIntoViewIfNeeded();
    await bentoVariantsInterlockWrap.locator("iframe.docs-embed-frame").first().waitFor({ state: "attached", timeout: 10000 });
    await waitEmbeds(page, { onlyInView: true });
    const bentoVariantsInterlock = bentoVariantsInterlockWrap.frameLocator("iframe.docs-embed-frame").first();
    const bVar = await bentoVariantsInterlock.locator("svg.v-bento__paint").first().evaluate((svg) => ({
      display: getComputedStyle(svg).display,
      w: svg.getBoundingClientRect().width,
      paths: svg.querySelectorAll("path").length,
    }));
    check(
      "desktop BentoGrid Interlock primary + Reshape + Variants SVG",
      b1.display === "block" &&
        b1.w > 200 &&
        b1.paths === 6 &&
        Boolean(b1After && b1After !== b1.d0) &&
        bVar.display === "block" &&
        bVar.w > 200 &&
        bVar.paths === 6,
      JSON.stringify({ b1: { ...b1, d0: b1.d0.slice(0, 32) }, reshaped: b1After !== b1.d0, bVar }),
    );
  }),

  scenario("desktop", "swapy", ["embeds"], async ({ page, base, check }) => {
    await untilReady(page, `${base}/docs/swapy`);
    const { scope } = await primaryScope(page);
    const cards = scope.locator("[data-swap-id]");
    const handle = scope.getByRole("button", { name: "Move Collect", exact: true });
    await handle.waitFor();
    const order = () => cards.evaluateAll((items) => items.map((item) => item.dataset.swapId).join(","));
    const initial = await order();
    await handle.press("ArrowRight");
    const moved = await waitForChange(page, order, initial, "Swapy order");
    const focused = await handle.evaluate((el) => el.ownerDocument.activeElement === el);
    await handle.press("ArrowLeft");
    const restored = await waitForChange(page, order, moved, "Swapy restore");
    check("Swapy keeps focus and reverses a keyboard swap",
      initial === "Collect,Connect,Continue,Grow" && moved === "Connect,Collect,Continue,Grow" &&
      focused && restored === initial, `${initial} -> ${moved} -> ${restored}, focus=${focused}`);

    for (const layout of ["Grid", "List"]) {
      if (layout === "List") await chooseOption(page, layout);
      const root = scope.locator(`[data-slot="swapy"][data-variant="${layout.toLowerCase()}"]`);
      const art = root.locator('[data-swap-id] [data-slot="shape-artwork"]');
      await art.first().waitFor();
      const sizes = await art.evaluateAll((items) => items.map((item) => {
        const { width, height } = item.getBoundingClientRect();
        return { width, height, available: item.parentElement.clientWidth };
      }));
      check(`Swapy ${layout} artwork fills each card`, sizes.length === 4 && sizes.every(
        ({ width, height, available }) => width > 100 && Math.abs(width - height) < 1 && Math.abs(width - available) < 1,
      ), JSON.stringify(sizes));
    }
  }),

  ...[["caret-swap", "Memory"], ["particle-text", "Fine"]].map(([name, variant]) =>
    scenario("desktop", name, ["embeds", "motion"], async ({ page, base, check }) => {
      await untilReady(page, `${base}/docs/${name}`);
      await chooseOption(page, variant);
      const { scope } = await primaryScope(page);
      const pause = scope.getByRole("button", { name: "Pause", exact: true });
      const resume = scope.getByRole("button", { name: "Resume", exact: true });
      await pause.click();
      await resume.waitFor();
      if (name === "caret-swap") {
        const caret = scope.locator('[data-slot="caret-swap"][data-running="false"]');
        const label = await caret.locator(".v-caret-swap__accessible").textContent();
        const mark = await caret.locator(".v-caret-swap__caret").boundingBox();
        const box = await caret.boundingBox();
        check("Memory shows its final text with the caret inside the frame",
          label === "A place to remember." && mark && box && mark.x > box.x &&
          mark.x < box.x + box.width && mark.y >= box.y && mark.y < box.y + box.height);
      }
      await resume.click();
      await pause.click();
      await resume.waitFor();
      const replay = scope.getByRole("button", { name: "Replay", exact: true });
      await replay.click();
      await pause.waitFor();
      check(`${name} resumes and replays from pause`, await pause.getAttribute("aria-pressed") === "false");
      // Controls can scroll text offscreen, which intentionally suspends both effects.
      const effect = scope.locator(`[data-slot="${name}"]`);
      await effect.scrollIntoViewIfNeeded();
      if (name === "caret-swap") {
        // A suspended clock also shows "complete". Once typing starts, only Replay can return to holding.
        await scope.locator('[data-slot="caret-swap"][data-state="typing"][data-running="true"]').waitFor();
        await scope.locator('[data-slot="caret-swap"][data-state="complete"]').waitFor();
        await replay.press("Enter");
        const start = scope.locator('[data-slot="caret-swap"][data-state="holding"] .v-caret-swap__text');
        check("Replay restarts the completed phrase", await start.textContent() === "Another open tab?");
      } else {
        const canvas = scope.locator('[data-slot="particle-text"][data-running="true"][data-ready="true"] canvas');
        const size = await canvas.evaluate((el) => [el.width, el.height]);
        check("Fine particles have a ready canvas after replay", size.every((n) => n > 1), size.join("x"));
        // A second replay must refresh the active canvas, even without a pause transition.
        // The reset and rebuild can finish in the same frame.
        const reset = await effect.evaluateHandle((root) => {
          const state = { restarted: false };
          const observer = new MutationObserver((records) => {
            if (records.some((record) => record.oldValue === "false")) {
              state.restarted = true;
              observer.disconnect();
            }
          });
          observer.observe(root, { attributes: true, attributeFilter: ["data-ready"], attributeOldValue: true });
          return state;
        });
        await replay.press("Enter");
        await waitForChange(page, () => reset.evaluate((state) => state.restarted), false, "particle replay");
        await canvas.waitFor({ state: "attached" });
        await reset.dispose();
      }
    })),

  scenario("desktop", "motion-drawer", ["motion", "overlays"], async ({ page, base, check }) => {
    // MotionDrawer: inline full-viewport drawer + Stack 4-card tabs + Escape close
    await untilReady(page, `${base}/docs/motion-drawer`);
    await chooseOption(page, "Stack");

    await page.getByRole("button", { name: "Choose a chapter" }).first().click();
    await waitForSettled(page.locator('.v-motion-drawer__panel[data-state="open"]'));
    const mdDiag = await page.evaluate(() => {
      const panel = document.querySelector(".v-motion-drawer__panel");
      const tabs = [...document.querySelectorAll(".v-motion-drawer__stack-tab")];
      return {
        iframeCount: document.querySelectorAll("iframe.docs-embed-frame").length,
        panelH: panel ? panel.getBoundingClientRect().height : 0,
        tabCount: tabs.length,
      };
    });
    await page.locator(".v-motion-drawer__stack-tab").nth(1).click();
    await page.locator('.v-motion-drawer__stack-tab').nth(1).and(page.locator('[aria-selected="true"]')).waitFor();
    const tab1Selected = await page
      .locator(".v-motion-drawer__stack-tab")
      .nth(1)
      .getAttribute("aria-selected");
    await page.keyboard.press("Escape");
    const mdClosed = await page
      .waitForFunction(() => !document.querySelector(".v-motion-drawer__panel"), undefined, {
        timeout: 2500,
      })
      .then(() => true)
      .catch(() => false);
    check(
      "desktop MotionDrawer inline full-viewport Stack + Escape",
      mdDiag.iframeCount === 0 &&
        mdDiag.panelH > 400 &&
        mdDiag.tabCount === 4 &&
        tab1Selected === "true" &&
        mdClosed,
      JSON.stringify({ mdDiag, tab1Selected, mdClosed }),
    );
  }),

  scenario("desktop", "motion-settings", ["motion", "overlays"], async ({ page, base, check }) => {
    // Motion settings drawer (sidebar): stacked header, high-contrast active Glide button, Close button works
    if (page.url() !== `${base}/docs/motion-drawer`) await untilReady(page, `${base}/docs/motion-drawer`);
    await page.locator(".docs-sidebar .docs-motion-launch").first().click();
    await waitForSettled(page.locator(".docs-motion-panel"));
    const msDiag = await page.evaluate(() => {
      const sheet = document.querySelector(".docs-motion-panel");
      const title = sheet?.querySelector('[data-slot="sheet-title"]')?.getBoundingClientRect();
      const desc = sheet?.querySelector('[data-slot="sheet-description"]')?.getBoundingClientRect();
      const glide = [...(sheet?.querySelectorAll("button") || [])].find(
        (b) => b.textContent?.trim() === "Glide",
      );
      const closeBtn = sheet?.querySelector('[data-slot="sheet-close"]')?.getBoundingClientRect();
      return {
        stacked: Boolean(title && desc && desc.top >= title.bottom - 2),
        glideColor: glide ? getComputedStyle(glide).color : null,
        closeW: closeBtn ? closeBtn.width : 0,
      };
    });
    await page.locator('.docs-motion-panel [data-slot="sheet-close"]').first().click();
    await page.locator(".docs-motion-panel").waitFor({ state: "detached" });
    const msClosed = (await page.locator(".docs-motion-panel").count()) === 0;
    check(
      "desktop Motion settings drawer header, button contrast, Close",
      msDiag.stacked &&
        msDiag.glideColor !== "rgb(70, 73, 81)" &&
        msDiag.closeW >= 40 &&
        msClosed,
      JSON.stringify({ msDiag, msClosed }),
    );
  }),

  scenario("desktop", "scroll-organism", ["scroll", "motion"], async ({ page, base, check }) => {
    // Inline scroll-organism: 0 embed iframes + native host scroll moves transform
    await untilReady(page, `${base}/docs/scroll-organism`);
    const soIframes = await page.locator("iframe.docs-embed-frame").count();
    await page.evaluate(() => window.scrollTo({ top: 0, behavior: "instant" }));
    await page.waitForFunction(() => scrollY === 0);
    await waitForSettled(page.locator('[data-slot="scroll-organism"] > div').first());
    const soBefore = await page
      .locator('[data-slot="scroll-organism"] > div')
      .first()
      .evaluate((el) => getComputedStyle(el).transform);
    await page.evaluate(() => {
      window.scrollTo({ top: Math.min(480, document.documentElement.scrollHeight - window.innerHeight), behavior: "instant" });
      window.dispatchEvent(new Event("scroll"));
    });
    await waitForTransformChange(page, '[data-slot="scroll-organism"] > div', soBefore);
    const soAfter = await page
      .locator('[data-slot="scroll-organism"] > div')
      .first()
      .evaluate((el) => getComputedStyle(el).transform);
    check(
      "desktop scroll-organism inline native scroll",
      soIframes === 0 && Boolean(soAfter) && soBefore !== soAfter,
      JSON.stringify({ soIframes, soBefore, soAfter }),
    );
  }),

  scenario("desktop", "scroll-expand", ["scroll", "motion"], async ({ page, base, check }) => {
    // Inline scroll-expand: 0 embed iframes + native host scroll updates data-progress
    await untilReady(page, `${base}/docs/scroll-expand`);
    await page.getByRole("button", { name: "Follow page scrolling" }).first().click();
    const seIframes = await page.locator("iframe.docs-embed-frame").count();
    const seEl = page.locator('[data-slot="scroll-expand"]').first();
    const seDocTop = await seEl.evaluate((el) => el.getBoundingClientRect().top + window.scrollY);
    await page.evaluate((top) => {
      const y = Math.max(0, Math.min(top - window.innerHeight * 0.85, document.documentElement.scrollHeight - window.innerHeight));
      window.scrollTo({ top: y, behavior: "instant" });
      window.dispatchEvent(new Event("scroll"));
    }, seDocTop);
    await waitForSettled(seEl);
    await seEl.and(page.locator("[data-progress]")).waitFor({ state: "attached" });
    const seBefore = await seEl.evaluate((el) => ({
      progress: el.getAttribute("data-progress"),
      transform: el.firstElementChild ? getComputedStyle(el.firstElementChild).transform : "",
    }));
    await page.evaluate((top) => {
      const y = Math.max(0, Math.min(top - window.innerHeight * 0.15, document.documentElement.scrollHeight - window.innerHeight));
      window.scrollTo({ top: y, behavior: "instant" });
      window.dispatchEvent(new Event("scroll"));
    }, seDocTop);
    await page.waitForFunction(({ progress, transform }) => {
      const el = document.querySelector('[data-slot="scroll-expand"]');
      return el && (el.dataset.progress !== progress ||
        (el.firstElementChild && getComputedStyle(el.firstElementChild).transform !== transform));
    }, seBefore, { timeout: 5000 });
    const seAfter = await seEl.evaluate((el) => ({
      progress: el.getAttribute("data-progress"),
      transform: el.firstElementChild ? getComputedStyle(el.firstElementChild).transform : "",
    }));
    check(
      "desktop scroll-expand inline native scroll",
      seIframes === 0 &&
        Boolean(seBefore.progress && seAfter.progress) &&
        (seBefore.progress !== seAfter.progress || seBefore.transform !== seAfter.transform),
      JSON.stringify({ seIframes, seBefore, seAfter }),
    );
  }),

  scenario("desktop", "scroll-reveal", ["scroll", "motion", "embeds"], async ({ page, base, check }) => {
    // Embedded scroll-reveal: real scrollable container updates word opacity/blur
    await untilReady(page, `${base}/docs/scroll-reveal`);
    const srFrame = page.frameLocator("iframe.docs-embed-frame").first();
    const srScroller = srFrame.locator('[aria-label="Scrollable reveal demo"]').first();
    const readWords = () =>
      srScroller.evaluate((el) =>
        [...el.querySelectorAll('[data-slot="scroll-reveal"] span')].map((s) => ({
          opacity: getComputedStyle(s).opacity,
          filter: getComputedStyle(s).filter,
        })),
      );
    await srScroller.evaluate((el) => {
      el.scrollTop = 0;
      el.dispatchEvent(new Event("scroll"));
    });
    await waitForSettled(srScroller);
    const srWordsBefore = await readWords();
    await srScroller.evaluate((el) => {
      el.scrollTop = Math.max(120, el.scrollHeight - el.clientHeight);
      el.dispatchEvent(new Event("scroll"));
    });
    await waitForChange(page, async () => JSON.stringify(await readWords()), JSON.stringify(srWordsBefore), "word styles");
    const srWordsAfter = await readWords();
    const srChanged =
      srWordsBefore.length > 0 &&
      srWordsBefore.length === srWordsAfter.length &&
      srWordsBefore.some(
        (w, i) => w.opacity !== srWordsAfter[i].opacity || w.filter !== srWordsAfter[i].filter,
      );
    check(
      "desktop scroll-reveal native container scroll",
      srChanged,
      JSON.stringify({ wordCount: srWordsBefore.length, srChanged }),
    );
    const offset = await srScroller.evaluate((el) => el.scrollTop);
    const manual = srFrame.getByRole("button", { name: "Manual progress" });
    await manual.click();
    const progress = srFrame.locator("input[type=range]");
    const reveal = srFrame.locator('[data-slot="scroll-reveal"]:visible');
    await reveal.waitFor();
    const visible = await reveal.evaluate((el) => {
      const rect = el.getBoundingClientRect();
      return !el.closest('[aria-label="Scrollable reveal demo"]') &&
        rect.height > 0 && rect.bottom > 0 && rect.top < el.ownerDocument.documentElement.clientHeight;
    });
    const steps = [];
    for (const key of [null, "ArrowRight", "ArrowLeft", "Home", "End"]) {
      if (key) await progress.press(key);
      const value = await progress.inputValue();
      await srFrame.locator(`[data-slot="scroll-reveal"][data-progress="${Number(value).toFixed(3)}"]:visible`).waitFor();
      steps.push(value);
    }
    check("manual reveal shows its phrase and steps by one percent",
      visible && steps.join() === "0.5,0.51,0.5,0,1", JSON.stringify({ steps, visible }));
    await srFrame.getByRole("button", { name: "Follow scroll" }).click();
    // The mode change resizes the frame. Offscreen specimens intentionally pause.
    await srScroller.scrollIntoViewIfNeeded();
    await waitForSettled(srScroller);
    const restored = await srScroller.evaluate((el) => el.scrollTop);
    await srScroller.evaluate((el) => { el.scrollTop = 0; });
    await waitForChange(page, async () => JSON.stringify(await readWords()), JSON.stringify(srWordsAfter), "resumed native scroll");
    await manual.click();
    check("native and manual reveal retain progress independently",
      offset > 0 && restored === offset && await progress.inputValue() === "1", JSON.stringify({ offset, restored }));
  }),

  scenario("desktop", "questionnaire", ["forms"], async ({ page, base, check }) => {
    await untilReady(page, `${base}/docs/questionnaire`);
    const { scope } = await primaryScope(page);
    await chooseOption(page, "Journey");
    await scope.getByText("Try something small", { exact: true }).first().click();
    const next = scope.getByRole("button", { name: "Next question" });
    await next.press("Enter");
    await scope.getByText("Every week", { exact: true }).first().click();
    await scope.getByRole("button", { name: "Back", exact: true }).press("Enter");
    await next.press("Enter");
    await scope.getByRole("button", { name: "Save my plan" }).press("Enter");
    const summary = scope.getByRole("status").filter({ hasText: "A small experiment · Every week" });
    await summary.waitFor();
    check("Journey retains both answers across Back and Next", await summary.isVisible());
  }),

  scenario("desktop", "input", ["forms"], async ({ page, base, check }) => {
    await untilReady(page, `${base}/docs/input`);
    const { scope } = await primaryScope(page);
    const input = scope.locator("input").first();
    const clear = scope.getByRole("button", { name: /clear/i }).first();
    for (const activation of ["click", "Enter"]) {
      await input.fill("Field notes");
      if (activation === "click") await clear.click();
      else await clear.press(activation);
      await input.and(scope.locator(":focus")).waitFor();
      await page.keyboard.type("new");
      const value = await input.inputValue();
      check(`input Clear via ${activation} keeps typing in the same field`, value === "new", value);
    }
  }),

  ...["flow-sculpture", "particle-sculpture", "glyph-sculpture"].map((name) =>
    scenario("desktop", name, ["sculptures", "webgl", "embeds", "motion"], async ({ page, base, check }) => {
      await untilReady(page, `${base}/docs/${name}`);
      const { scope, embedded } = await primaryScope(page);
      const orbitCount = await scope.locator('[data-slot="sculpture-orbit"]').count();
      const sliderCount = await scope.locator('[role="slider"], input[type="range"]').count();
      const toggleBtn = scope.getByRole("button", { name: /^(Pause|Resume)\b/i }).first();
      const pressedBefore = await toggleBtn.getAttribute("aria-pressed");
      await toggleBtn.click();
      await waitForAttributeChange(page, toggleBtn, "aria-pressed", pressedBefore);
      const pressedAfter = await toggleBtn.getAttribute("aria-pressed");
      await toggleBtn.click();
      await waitForAttributeChange(page, toggleBtn, "aria-pressed", pressedAfter);

      const fileInput = scope.locator('input[type="file"]').first();
      await fileInput.setInputFiles({
        name: "broken.glb",
        mimeType: "model/gltf-binary",
        buffer: Buffer.from("invalid glb bytes"),
      });
      await (embedded ? scope.locator("body") : scope).filter({ hasText: /unchanged/i }).waitFor();
      const stageText = embedded
        ? await scope.locator("body").innerText()
        : await scope.innerText();
      const hasUnchanged = /unchanged/i.test(stageText);
      const sculptureAlive = (await scope.locator(`[data-slot="${name}"]`).count()) >= 1;

      let impulseOk = true;
      let impulseDetail = "n/a";
      if (name === "flow-sculpture" || name === "particle-sculpture") {
        const activeWebgl =
          (await scope.locator(`[data-slot="${name}"][data-renderer="webgl"][data-moving="true"]`).count()) > 0;
        if (activeWebgl) {
          const impulseBtn = scope.getByRole("button", { name: /\b(Stir|Scatter)\b/i }).first();
          const enabled = await impulseBtn.isEnabled();
          await impulseBtn.click();
          await waitForSettled(impulseBtn);
          impulseOk = enabled;
          impulseDetail = `webgl-active enabled=${enabled}`;
        } else {
          impulseDetail = "not-moving-webgl";
        }
      }

      check(
        `desktop ${name} studio controls + invalid .glb`,
        orbitCount >= 1 &&
          sliderCount >= 1 &&
          pressedBefore !== null &&
          pressedAfter !== null &&
          pressedBefore !== pressedAfter &&
          hasUnchanged &&
          sculptureAlive &&
          impulseOk,
        JSON.stringify({ orbitCount, sliderCount, pressedBefore, pressedAfter, hasUnchanged, sculptureAlive, impulseDetail }),
      );
    }),
  ),

  scenario("desktop", "presence", ["motion"], async ({ page, base, check }) => {
    // Presence: loads cleanly with MotionSurface
    await untilReady(page, `${base}/docs/presence`);
    await page.locator('[data-slot="motion-surface"]').first().waitFor({ state: "attached" });
    const presenceCount = await page.locator('[data-slot="motion-surface"]').count();
    check("desktop presence MotionSurface", presenceCount >= 1, `count=${presenceCount}`);
  }),

  scenario("mobile", "home", ["dock"], async ({ page, base, check }) => {
    await untilReady(page, `${base}/`, { home: true });

    const mobHomeOverflow = await page.evaluate(
      () => document.documentElement.scrollWidth - window.innerWidth,
    );
    check("mobile home zero overflow", mobHomeOverflow <= 0, `overflow=${mobHomeOverflow}px`);

    const dock = page.locator('[data-slot="dock"]').first();
    await dock.scrollIntoViewIfNeeded();
    await waitForSettled(dock);
    const dockBefore = await dock.evaluate((el) => ({
      lblTops: [...el.querySelectorAll('[data-part="label"]')].map((l) =>
        Math.round(l.getBoundingClientRect().top),
      ),
      lblTransforms: [...el.querySelectorAll('[data-part="label"]')].map(
        (l) => getComputedStyle(l).transform,
      ),
    }));
    await dock.locator('[data-part="item"]').nth(1).tap();
    await page.locator(".launch-dock-selection").filter({ hasText: "Files" }).first().waitFor();
    const dockAfter = await dock.evaluate((el) => ({
      status: el.closest(".launch-dock-demo")?.querySelector(".launch-dock-selection")?.textContent,
      engagedTransform: getComputedStyle(
        el.querySelectorAll('[data-part="label"]')[1],
      ).transform,
    }));
    const topsUniform =
      dockBefore.lblTops.length === 4 &&
      dockBefore.lblTops.every((t) => t === dockBefore.lblTops[0]);
    check(
      "mobile Dock labels aligned & tap updates cleanly",
      topsUniform && dockAfter.status === "Files" && dockAfter.engagedTransform === "none",
      JSON.stringify({ dockBefore, dockAfter }),
    );
  }),

  ...["button-group", "breadcrumb", "bento-grid", "motion-drawer"].map((name) =>
    scenario("mobile", `${name}-overflow`, [name], async ({ page, base, check }) => {
      const route = `/docs/${name}`;
      await untilReady(page, `${base}${route}`);
      const ov = await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
      check(`mobile ${route} zero overflow`, ov <= 0, `overflow=${ov}px`);
    }),
  ),

  scenario("mobile", "bento-grid", ["embeds"], async ({ page, base, check }) => {
    // Mobile BentoGrid Interlock renders full scrollable SVG puzzle + coarse-pointer swap/undo/redo
    await untilReady(page, `${base}/docs/bento-grid`);
    await chooseOption(page, "Interlock");

    await waitEmbeds(page);
    const mobBentoFrame = page.frameLocator("iframe.docs-embed-frame").first();
    await mobBentoFrame.locator('[data-slot="bento-grid"][data-variant="interlock"] svg.v-bento__paint path').nth(5).waitFor({ state: "attached" });
    const mobBento = await mobBentoFrame
      .locator("svg.v-bento__paint")
      .first()
      .evaluate((svg) => ({
        display: getComputedStyle(svg).display,
        w: svg.getBoundingClientRect().width,
        paths: svg.querySelectorAll("path").length,
      }));
    check(
      "mobile BentoGrid Interlock renders visible SVG",
      mobBento.display === "block" && mobBento.w > 200 && mobBento.paths === 6,
      JSON.stringify(mobBento),
    );

    const compactInterlock = page
      .locator('.docs-specimen[data-compact="true"][data-variant="interlock"]')
      .first();
    await compactInterlock.scrollIntoViewIfNeeded();
    await compactInterlock.locator("iframe.docs-embed-frame").first().waitFor({ state: "attached", timeout: 10000 });
    await waitEmbeds(page, { onlyInView: true });
    const compactFrame =
      (await compactInterlock.locator("iframe.docs-embed-frame").count()) > 0
        ? compactInterlock.frameLocator("iframe.docs-embed-frame").first()
        : compactInterlock;
    const compactDiag = await compactFrame.locator("svg.v-bento__paint").first().evaluate((svg) => {
      let scroller = false;
      for (let node = svg.parentElement; node; node = node.parentElement) {
        const ox = getComputedStyle(node).overflowX;
        if (ox === "auto" || ox === "scroll") {
          scroller = true;
          break;
        }
      }
      return {
        display: getComputedStyle(svg).display,
        paths: svg.querySelectorAll("path").length,
        scroller,
      };
    });
    const builderText = await mobBentoFrame.locator(".v-bento-builder").first().innerText();
    const firstTile = mobBentoFrame.locator("[data-bento-tile]").first();
    const tileOrder = () =>
      mobBentoFrame
        .locator("[data-bento-tile]")
        .evaluateAll((els) => els.map((e) => `${e.dataset.bentoTile}:${e.style.gridColumn}:${e.style.gridRow}`));
    const beforeSwap = await tileOrder();
    await firstTile.evaluate((el) => el.scrollIntoView({ block: "center", inline: "center", behavior: "instant" }));
    await waitForSettled(firstTile);
    await firstTile.tap();
    await firstTile.locator('[aria-pressed="true"]').first().waitFor();
    const afterTapStatus = await mobBentoFrame.locator('[role="status"]').allInnerTexts();
    const swapSelect = mobBentoFrame.getByLabel("Swap with", { exact: true });
    const swapOpts = await swapSelect.locator("option").evaluateAll((os) => os.map((o) => o.value).filter(Boolean));
    await swapSelect.selectOption(swapOpts[0]);
    await mobBentoFrame.getByRole("button", { name: "Swap tiles", exact: true }).tap();
    const order = async () => JSON.stringify(await tileOrder());
    await waitForChange(page, order, JSON.stringify(beforeSwap), "tile swap");
    const afterSwap = await tileOrder();
    await mobBentoFrame.getByRole("button", { name: "Undo", exact: true }).tap();
    await waitForChange(page, order, JSON.stringify(afterSwap), "undo");
    const afterUndo = await tileOrder();
    await mobBentoFrame.getByRole("button", { name: "Redo", exact: true }).tap();
    await waitForChange(page, order, JSON.stringify(afterUndo), "redo");
    const afterRedo = await tileOrder();
    check(
      "mobile BentoGrid compact scroller + coarse-pointer hint + swap/undo/redo",
      compactDiag.display === "block" &&
        compactDiag.paths === 6 &&
        compactDiag.scroller &&
        builderText.includes("Tap to select") &&
        !builderText.includes("Drag to swap") &&
        !afterTapStatus.some((t) => /Drag cancelled/i.test(t)) &&
        JSON.stringify(beforeSwap) !== JSON.stringify(afterSwap) &&
        JSON.stringify(beforeSwap) === JSON.stringify(afterUndo) &&
        JSON.stringify(afterSwap) === JSON.stringify(afterRedo),
      JSON.stringify({ compactDiag, hasTapHint: builderText.includes("Tap to select"), afterTapStatus, swapped: JSON.stringify(beforeSwap) !== JSON.stringify(afterSwap) }),
    );
  }),

  scenario("mobile", "motion-drawer", ["motion", "overlays"], async ({ page, base, check }) => {
    // Mobile MotionDrawer opens across full mobile viewport
    await untilReady(page, `${base}/docs/motion-drawer`);
    await page.getByRole("button", { name: "Explore chapters" }).first().tap();
    await waitForSettled(page.locator('.v-motion-drawer__panel[data-state="open"]'));
    const mobDrawerH = await page
      .locator(".v-motion-drawer__panel")
      .first()
      .evaluate((el) => el.getBoundingClientRect().height);
    await page.locator(".v-motion-drawer__close").first().tap();
    const mobDrawerClosed = await page
      .waitForFunction(() => !document.querySelector(".v-motion-drawer__panel"), undefined, {
        timeout: 2500,
      })
      .then(() => true)
      .catch(() => false);
    check(
      "mobile MotionDrawer full-viewport open + close",
      mobDrawerH > 400 && mobDrawerClosed,
      JSON.stringify({ mobDrawerH, mobDrawerClosed }),
    );
  }),

  scenario("mobile", "date-picker", ["forms", "overlays"], async ({ page, base, check }) => {
    // Mobile DatePicker: inline (0 iframes), Dec 2026 day-24 hit targets (+5, +14, -5), Escape focus return, Range mode, 6-row month
    await untilReady(page, `${base}/docs/date-picker`);
    const dpIframes = await page.locator("iframe.docs-embed-frame").count();
    const dpTrigger = page.locator('[data-slot="date-picker-trigger"]').first();
    const tapResults = [];
    for (const offset of [5, 14, -5]) {
      const popup = await ensureDatePickerOpen(page);
      await navigateCalendarTo(popup, 2026, 12);
      // Select day 10 first when day 24 is already selected so single-mode tap commits 24 rather than toggling off.
      const prevText = await dpTrigger.innerText();
      if (/\b24\b/.test(prevText)) {
        await popup.locator('[data-slot="calendar-day"][data-date="2026-12-10"]').first().tap();
        await popup.waitFor({ state: "hidden" });
        await ensureDatePickerOpen(page);
        await navigateCalendarTo(popup, 2026, 12);
      }
      const day24 = popup.locator('[data-slot="calendar-day"][data-date="2026-12-24"]').first();
      await day24.evaluate((el) => el.scrollIntoView({ block: "center", inline: "center", behavior: "instant" }));
      await waitForSettled(day24);
      const box = await day24.boundingBox();
      await page.touchscreen.tap(box.x + box.width / 2 + offset, box.y + box.height / 2);
      await popup.waitFor({ state: "hidden" });
      const selected = (await dpTrigger.innerText()).trim();
      tapResults.push({ offset, selected, ok: /\b24\b/.test(selected) && !/\b25\b/.test(selected) });
    }
    const escPopup = await ensureDatePickerOpen(page);
    await page.keyboard.press("Escape");
    await escPopup.waitFor({ state: "hidden" });
    await dpTrigger.and(page.locator(":focus")).waitFor();
    const escClosed = !(await escPopup.isVisible().catch(() => false));
    const focusReturned = await page.evaluate(() =>
      Boolean(document.activeElement?.matches?.('[data-slot="date-picker-trigger"]')),
    );

    const sixRowPopup = await ensureDatePickerOpen(page);
    await navigateCalendarTo(sixRowPopup, 2026, 11);
    const sixRowCheck = await checkNonOverlappingWeekDays(sixRowPopup);
    await page.keyboard.press("Escape");
    await sixRowPopup.waitFor({ state: "hidden" });

    await chooseOption(page, "Range");
    const rPopup = await ensureDatePickerOpen(page);
    const modeAttr = await rPopup.locator('[data-slot="calendar"]').first().getAttribute("data-mode");
    const rangeOk = modeAttr === "range";
    const rangeDetail = `mode=${modeAttr}`;
    await page.keyboard.press("Escape");
    await rPopup.waitFor({ state: "hidden" });

    check(
      "mobile DatePicker inline day-24 taps + Escape + 6-row + range",
      dpIframes === 0 &&
        tapResults.every((t) => t.ok) &&
        escClosed &&
        focusReturned &&
        sixRowCheck.rowCount === 6 &&
        sixRowCheck.overlaps.length === 0 &&
        rangeOk,
      JSON.stringify({ dpIframes, tapResults, escClosed, focusReturned, sixRowCheck, rangeDetail }),
    );
  }),

  scenario("mobile", "scroll-organism", ["scroll", "motion"], async ({ page, base, check }) => {
    // Mobile scroll-organism & scroll-expand
    await untilReady(page, `${base}/docs/scroll-organism`);
    const mobSoIframes = await page.locator("iframe.docs-embed-frame").count();
    await page.evaluate(() => window.scrollTo({ top: 0, behavior: "instant" }));
    await page.waitForFunction(() => scrollY === 0);
    await waitForSettled(page.locator('[data-slot="scroll-organism"] > div').first());
    const mobSoBefore = await page
      .locator('[data-slot="scroll-organism"] > div')
      .first()
      .evaluate((el) => getComputedStyle(el).transform);
    await page.evaluate(() => {
      window.scrollTo({ top: Math.min(480, document.documentElement.scrollHeight - window.innerHeight), behavior: "instant" });
      window.dispatchEvent(new Event("scroll"));
    });
    await waitForTransformChange(page, '[data-slot="scroll-organism"] > div', mobSoBefore);
    const mobSoAfter = await page
      .locator('[data-slot="scroll-organism"] > div')
      .first()
      .evaluate((el) => getComputedStyle(el).transform);
    check(
      "mobile scroll-organism host scroll",
      mobSoIframes === 0 && Boolean(mobSoAfter) && mobSoBefore !== mobSoAfter,
      JSON.stringify({ mobSoIframes, mobSoBefore, mobSoAfter }),
    );
  }),

  scenario("mobile", "scroll-expand", ["scroll", "motion"], async ({ page, base, check }) => {
    await untilReady(page, `${base}/docs/scroll-expand`);
    await page.getByRole("button", { name: "Follow page scrolling" }).first().click();
    const mobSeIframes = await page.locator("iframe.docs-embed-frame").count();
    const mobSe = page.locator('[data-slot="scroll-expand"]').first();
    const mobSeTop = await mobSe.evaluate((el) => el.getBoundingClientRect().top + window.scrollY);
    await page.evaluate((top) => {
      const y = Math.max(0, Math.min(top - window.innerHeight * 0.85, document.documentElement.scrollHeight - window.innerHeight));
      window.scrollTo({ top: y, behavior: "instant" });
      window.dispatchEvent(new Event("scroll"));
    }, mobSeTop);
    await waitForSettled(mobSe);
    await mobSe.and(page.locator("[data-progress]")).waitFor({ state: "attached" });
    const mobSeBefore = await mobSe.getAttribute("data-progress");
    await page.evaluate((top) => {
      const y = Math.max(0, Math.min(top - window.innerHeight * 0.15, document.documentElement.scrollHeight - window.innerHeight));
      window.scrollTo({ top: y, behavior: "instant" });
      window.dispatchEvent(new Event("scroll"));
    }, mobSeTop);
    await waitForAttributeChange(page, mobSe, "data-progress", mobSeBefore);
    const mobSeAfter = await mobSe.getAttribute("data-progress");
    check(
      "mobile scroll-expand host scroll",
      mobSeIframes === 0 && Boolean(mobSeBefore && mobSeAfter) && mobSeBefore !== mobSeAfter,
      JSON.stringify({ mobSeIframes, mobSeBefore, mobSeAfter }),
    );
  }),

  scenario("mobile", "toolbar", ["button-group"], async ({ page, base, check }) => {
    // Mobile toolbar a11y + non-obstruction by .docs-mobile
    await untilReady(page, `${base}/docs/button-group`);
    const toolBtns = page.locator(".docs-preview-tools button");
    const toolCount = await toolBtns.count();
    const toolIssues = [];
    for (let i = 0; i < toolCount; i++) {
      const btn = toolBtns.nth(i);
      await btn.scrollIntoViewIfNeeded();
      await waitForSettled(btn);
      const info = await btn.evaluate((el) => {
        const aria = el.getAttribute("aria-label") || "";
        const text = (el.innerText || "").replace(/\s+/g, " ").trim();
        const r = el.getBoundingClientRect();
        const cx = r.left + r.width / 2;
        const cy = r.top + r.height / 2;
        const hit = document.elementFromPoint(cx, cy);
        const insideSelf = Boolean(hit && (hit === el || el.contains(hit)));
        const hitMobileHeader = Boolean(hit?.closest?.(".docs-mobile"));
        return { aria, text, insideSelf, hitMobileHeader };
      });
      if (/[()]/.test(info.aria)) toolIssues.push({ i, reason: "parens", ...info });
      if (info.aria && info.text && !info.aria.toLowerCase().includes(info.text.toLowerCase())) {
        toolIssues.push({ i, reason: "label-mismatch", ...info });
      }
      if (!info.insideSelf || info.hitMobileHeader) {
        toolIssues.push({ i, reason: "obscured", ...info });
      }
    }
    check(
      "mobile preview toolbar aria-labels + unobstructed",
      toolCount > 0 && toolIssues.length === 0,
      JSON.stringify({ toolCount, toolIssues }),
    );
  }),

  scenario("mobile-320", "date-picker", ["forms", "overlays"], async ({ page, base, check }) => {
    // DatePicker 320px: non-overlapping week cells, +5px tap selects 24, zero overflow
    await untilReady(page, `${base}/docs/date-picker`);
    const popup320 = await ensureDatePickerOpen(page);
    await navigateCalendarTo(popup320, 2026, 12);
    const grid320 = await checkNonOverlappingWeekDays(popup320);
    const day24 = popup320.locator('[data-slot="calendar-day"][data-date="2026-12-24"]').first();
    await day24.evaluate((el) => el.scrollIntoView({ block: "center", inline: "center", behavior: "instant" }));
    await waitForSettled(day24);
    const box24 = await day24.boundingBox();
    await page.touchscreen.tap(box24.x + box24.width / 2 + 5, box24.y + box24.height / 2);
    await popup320.waitFor({ state: "hidden" });
    const selected320 = (await page.locator('[data-slot="date-picker-trigger"]').first().innerText()).trim();
    const ov320 = await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
    check(
      "narrow 320px DatePicker non-overlapping + +5px tap + zero overflow",
      grid320.overlaps.length === 0 &&
        /\b24\b/.test(selected320) &&
        !/\b25\b/.test(selected320) &&
        ov320 <= 0,
      JSON.stringify({ overlaps: grid320.overlaps.length, selected320, ov320 }),
    );
  }),

  scenario("mobile-320", "tabs", ["embeds"], async ({ page, base, check }) => {
    // Tabs Rail 320px: horizontal tablist, story + Save collection fit inside bounds, ArrowRight changes tab
    await untilReady(page, `${base}/docs/tabs`);
    const railHost = page.locator('.docs-specimen[data-variant="rail"]').first();
    await railHost.scrollIntoViewIfNeeded();
    if ((await railHost.locator('[data-embed-state]').count()) > 0) {
      await railHost.locator("iframe.docs-embed-frame").first().waitFor({ state: "attached", timeout: 10000 });
      await waitEmbeds(page, { onlyInView: true });
    }
    const railHasIframe = (await railHost.locator("iframe.docs-embed-frame").count()) > 0;
    const railFrameEl = railHasIframe ? railHost.locator("iframe.docs-embed-frame").first() : railHost;
    const railScope = railHasIframe ? railHost.frameLocator("iframe.docs-embed-frame").first() : railHost;
    const railTablist = railScope.locator('[role="tablist"]').first();
    const orientation = await railTablist.getAttribute("aria-orientation");
    const railBounds = await railFrameEl.evaluate((container) => {
      const doc = container.tagName === "IFRAME" ? container.contentDocument : container;
      const limit =
        container.tagName === "IFRAME"
          ? container.clientWidth
          : container.getBoundingClientRect().right;
      const saveBtn = [...doc.querySelectorAll("button")].find(
        (b) => b.textContent?.trim() === "Save collection",
      );
      const panel = doc.querySelector('[role="tabpanel"]:not([hidden])');
      return {
        limit,
        saveRight: saveBtn ? saveBtn.getBoundingClientRect().right : null,
        panelRight: panel ? panel.getBoundingClientRect().right : null,
      };
    });
    const firstRailTab = railScope.locator('[role="tab"]').first();
    await firstRailTab.focus();
    const tabBefore = await railScope.locator('[role="tab"][aria-selected="true"]').first().innerText();
    await page.keyboard.press("ArrowRight");
    await waitForTextChange(railScope.locator('[role="tab"][aria-selected="true"]').first(), tabBefore);
    const tabAfter = await railScope.locator('[role="tab"][aria-selected="true"]').first().innerText();
    check(
      "narrow 320px Tabs Rail horizontal + fits + ArrowRight",
      orientation === "horizontal" &&
        railBounds.saveRight !== null &&
        railBounds.saveRight <= railBounds.limit + 0.5 &&
        railBounds.panelRight !== null &&
        railBounds.panelRight <= railBounds.limit + 0.5 &&
        tabBefore !== tabAfter,
      JSON.stringify({ orientation, railBounds, tabBefore, tabAfter }),
    );
  }),

  scenario("mobile-320", "input-otp", ["forms"], async ({ page, base, check }) => {
    // Input OTP 320px: all 6 slots + focused outline fit within preview card bounds, typing 6 digits works
    await untilReady(page, `${base}/docs/input-otp`);
    const otpStage = page.locator(".docs-preview-stage .docs-specimen").first();
    const otpInput = otpStage.getByLabel("Enter the six digit example code", { exact: true });
    await otpInput.evaluate((el) => el.scrollIntoView({ block: "center", behavior: "instant" }));
    await otpInput.tap();
    await otpInput.and(page.locator(":focus")).waitFor();
    const otpFit = await otpStage.evaluate((el) => {
      const card = el.closest(".docs-preview-stage") || el;
      const cardRect = card.getBoundingClientRect();
      const slots = [...el.querySelectorAll('[data-slot="input-otp-slot"]')];
      const pad = 2; // focus outline width
      const clipped = slots.filter((s) => {
        const r = s.getBoundingClientRect();
        return r.left - pad < cardRect.left - 0.5 || r.right + pad > cardRect.right + 0.5;
      });
      return { count: slots.length, clipped: clipped.length, cardRight: cardRect.right };
    });
    await page.keyboard.type("483621", { delay: 40 });
    await page.waitForFunction((input) => input.value === "483621", await otpInput.elementHandle());
    const otpValue = await otpInput.inputValue();
    check(
      "narrow 320px Input OTP fits + accepts 6 digits",
      otpFit.count === 6 && otpFit.clipped === 0 && otpValue === "483621",
      JSON.stringify({ otpFit, otpValue }),
    );
  }),

  scenario("mobile-320", "shape", [], async ({ page, base, check }) => {
    // Shape 320px: all shape controls fit within preview card right edge
    await untilReady(page, `${base}/docs/shape`);
    const shapeFit = await page.locator(".docs-preview-stage").first().evaluate((stage) => {
      const limit = stage.getBoundingClientRect().right;
      const overflowControls = [...stage.querySelectorAll("button, [role='radio'], [role='combobox'], input, select")]
        .filter((el) => el.getBoundingClientRect().width > 0)
        .filter((el) => el.getBoundingClientRect().right > limit + 0.5)
        .map((el) => ({ text: el.textContent?.trim(), right: el.getBoundingClientRect().right, limit }));
      return { overflowControls, limit };
    });
    check(
      "narrow 320px Shape controls fit preview right edge",
      shapeFit.overflowControls.length === 0,
      JSON.stringify(shapeFit),
    );
  }),

  scenario("reduced-motion", "tabs", ["motion", "embeds"], async ({ page, base, check }) => {
    // Tabs glide jumps directly to final position (no intermediate --glide-x values)
    await untilReady(page, `${base}/docs/tabs`);
    const redTabsFrame = page.frameLocator("iframe.docs-embed-frame").first();
    const redTabList = redTabsFrame.locator('[data-slot="tabs-list"]').first();
    const rxBefore = await redTabList.evaluate((el) =>
      (el.querySelector(":scope > .v-glide__pill") || el).style.getPropertyValue("--glide-x"),
    );
    const redTrace = await recordGlideTrace(
      redTabList,
      () => redTabsFrame.locator('[data-slot="tabs-trigger"]').nth(2).click(),
      400,
    );
    const rxAfter = redTrace.finalRaw;
    const rStart = Number.parseFloat(rxBefore) || 0;
    const rEnd = Number.parseFloat(rxAfter) || 0;
    const rMid = redTrace.samples
      .map((s) => Number.parseFloat(s.raw))
      .filter((v) => Number.isFinite(v) && v > Math.min(rStart, rEnd) + 0.5 && v < Math.max(rStart, rEnd) - 0.5);
    check(
      "reduced-motion Tabs glide jumps directly",
      rxBefore !== rxAfter && rMid.length === 0,
      JSON.stringify({ rxBefore, rxAfter, intermediateCount: rMid.length }),
    );
  }),

  scenario("reduced-motion", "scroll-organism", ["motion", "scroll"], async ({ page, base, check }) => {
    // scroll-organism quiet + empty/none transform after scroll
    await untilReady(page, `${base}/docs/scroll-organism`);
    await page.evaluate(() => {
      window.scrollTo({ top: Math.min(480, document.documentElement.scrollHeight - window.innerHeight), behavior: "instant" });
      window.dispatchEvent(new Event("scroll"));
    });
    await page.waitForFunction(() => scrollY > 0 && document.querySelector('[data-slot="scroll-organism"]')?.dataset.quiet === "true");
    await waitForSettled(page.locator('[data-slot="scroll-organism"]').first());
    const redSo = await page.locator('[data-slot="scroll-organism"]').first().evaluate((el) => ({
      quiet: el.getAttribute("data-quiet"),
      transform: el.firstElementChild ? getComputedStyle(el.firstElementChild).transform : "",
      inlineTransform: el.firstElementChild ? el.firstElementChild.style.transform : "",
    }));
    check(
      "reduced-motion scroll-organism quiet + still transform",
      redSo.quiet === "true" && (redSo.inlineTransform === "" || redSo.transform === "none"),
      JSON.stringify(redSo),
    );
  }),

  scenario("reduced-motion", "scroll-expand", ["motion", "scroll"], async ({ page, base, check }) => {
    // scroll-expand data-progress="1.000"
    await untilReady(page, `${base}/docs/scroll-expand`);
    await page.locator('[data-slot="scroll-expand"][data-progress="1.000"]').first().waitFor({ state: "attached" });
    const redSe = await page.locator('[data-slot="scroll-expand"]').first().getAttribute("data-progress");
    check("reduced-motion scroll-expand progress=1.000", redSe === "1.000", `data-progress=${redSe}`);
  }),

  scenario("reduced-motion", "scroll-reveal", ["motion", "scroll", "embeds"], async ({ page, base, check }) => {
    // scroll-reveal data-running="false" (runs in embed with real scroll container)
    await untilReady(page, `${base}/docs/scroll-reveal`);
    const redSr = await page
      .frameLocator("iframe.docs-embed-frame")
      .first()
      .locator('[data-slot="scroll-reveal"]')
      .first()
      .getAttribute("data-running");
    check("reduced-motion scroll-reveal running=false", redSr === "false", `data-running=${redSr}`);
  }),

];
