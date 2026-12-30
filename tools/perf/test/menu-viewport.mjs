import assert from "node:assert/strict";

export const SELECTORS = {
  dropdownTrigger: '[data-slot="dropdown-menu-trigger"]',
  dropdownContentOpen: '[data-slot="dropdown-menu-content"][data-state="open"]',
  dropdownSubContentOpen: '[data-slot="dropdown-menu-sub-content"][data-state="open"]',
  menuViewport: '[data-radix-scroll-area-viewport],.v-scroll__viewport',
  selectTrigger: "#embed-rhythm-select",
  selectContentOpen: '[data-slot="select-content"][data-state="open"]',
  selectItem: '[data-slot="select-item"]',
  menubarTrigger: '[data-slot="menubar-trigger"]',
  menubarContentOpen: '[data-slot="menubar-content"][data-state="open"]',
  menubarSubContentOpen: '[data-slot="menubar-sub-content"][data-state="open"]',
  deferredBtn: '.docs-embed-slot[data-embed-state="deferred"] .docs-embed-activate',
};

export async function inspectFocusedInMenuViewport(page, contentSel) {
  return page.evaluate(
    ({ cSel, vpSel }) => {
      const content = document.querySelector(cSel);
      const vp = content?.querySelector(vpSel);
      const active = document.activeElement;
      const vpRect = vp?.getBoundingClientRect();
      const activeRect = active?.getBoundingClientRect();
      return {
        docScrollY: window.scrollY,
        activeText: active?.textContent?.trim() ?? null,
        activeId: active?.id ?? null,
        activeInsideContent: Boolean(content && active && content.contains(active)),
        vp: vp && vpRect
          ? {
              scrollTop: vp.scrollTop,
              scrollHeight: vp.scrollHeight,
              clientHeight: vp.clientHeight,
              top: vpRect.top,
              bottom: vpRect.bottom,
            }
          : null,
        activeRect: activeRect
          ? {
              top: activeRect.top,
              bottom: activeRect.bottom,
              height: activeRect.height,
            }
          : null,
      };
    },
    { cSel: contentSel, vpSel: SELECTORS.menuViewport },
  );
}

export function assertItemVisibleInMenuViewport(state, label) {
  assert.equal(state.activeInsideContent, true, `${label}: focused element must be inside open menu`);
  assert.ok(state.vp, `${label}: expected menu scroll viewport`);
  assert.ok(state.activeRect, `${label}: expected focused item bounding rect`);
  assert.equal(state.docScrollY, 0, `${label}: document/host scrollY shifted to ${state.docScrollY}`);
  assert.ok(
    state.activeRect.top >= state.vp.top - 1.5 && state.activeRect.bottom <= state.vp.bottom + 1.5,
    `${label}: focused item ${JSON.stringify(state.activeText)} [${state.activeRect.top.toFixed(1)}, ${state.activeRect.bottom.toFixed(1)}] outside menu viewport [${state.vp.top.toFixed(1)}, ${state.vp.bottom.toFixed(1)}] (scrollTop=${state.vp.scrollTop}, scrollHeight=${state.vp.scrollHeight}, clientHeight=${state.vp.clientHeight})`,
  );
}
