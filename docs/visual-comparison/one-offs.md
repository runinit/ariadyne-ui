# Shared component parity register

The [0064240b queue](runs/0064240b/one-offs.md) covers 167 findings on 102 shared pages in 114 tasks. Each row retains its original ID and links to the baseline comparison. The local audit checkout holds the capture directories. Five Neon overlaps, 12 evidence gaps and 51 regression checks are separate controls.

The integrated starting revision is `42094528`. All 167 findings are open pending replay and verification.

## Navigation and scrolling

| ID | Task | Page | Class | Expected result | Disposition |
| --- | --- | --- | --- | --- | --- |
| VC-258 | 1 | [scroll-area](runs/0064240b/scroll-area/README.md) | Fix | ScrollAreaCore captures plain appearance props in a memo. On one mount cycle Organic → Rounded → Minimal → Organic. Root and rail must agree, only Organic paints an SVG thumb. Keep scroll position, explicit overrides, inherited defaults and dragging on both axes. | Open |
| VC-259 | 2 | [scroll-area](runs/0064240b/scroll-area/README.md) | Demo | Show both scroll directions and all three thumb styles in the example. Retain the independent axis setting. Scope the core change separately. | Open |
| VC-209 | 3 | [pagination](runs/0064240b/pagination/README.md) | Demo | Start with notebook page 1. Next, Previous and direct page selection should update the content and indicator together. Preserve page-count configuration. | Open |
| VC-210 | 3 | [pagination](runs/0064240b/pagination/README.md) | Demo | Start with notebook page 1. Next, Previous and direct page selection should update the content and indicator together. Preserve page-count configuration. | Open |
| VC-211 | 3 | [pagination](runs/0064240b/pagination/README.md) | Demo | Start with notebook page 1. Next, Previous and direct page selection should update the content and indicator together. Preserve page-count configuration. | Open |
| VC-099 | 4 | [dock](runs/0064240b/dock/README.md) | Demo | Select Work and Focus. Each should update the workspace panel and magnification controls should act on that dock. | Open |
| VC-172 | 5 | [living-link](runs/0064240b/living-link/README.md) | Demo | Restore surrounding reading text. Check arrow, disabled treatment and keyboard focus in the running sentence. | Open |
| VC-173 | 5 | [living-link](runs/0064240b/living-link/README.md) | Demo | Restore surrounding reading text. Check arrow, disabled treatment and keyboard focus in the running sentence. | Open |
| VC-253 | 6 | [reading-trail](runs/0064240b/reading-trail/README.md) | Demo | Compare Spine, Bookmark and Overview against the same three chapter headings and article length. | Open |
| VC-254 | 7 | [reading-trail](runs/0064240b/reading-trail/README.md) | Check | Click Make a connection on matched articles. Compare the active chapter and progress against actual scroll ranges before changing the calculation. | Open |
| VC-049 | 8 | [breadcrumb](runs/0064240b/breadcrumb/README.md) | Check | Open Pocket after shell resizing. Verify Library and Projects fit, the anchor aligns to the intended edge, and Escape returns focus. | Open |
| VC-241 | 9 | [questionnaire](runs/0064240b/questionnaire/README.md) | Check | Advance and backtrack in Journey. Compare retained cadence and weekdays in Worksheet at desktop and narrow widths. Close if the new planning example covers both. | Open |
| VC-242 | 9 | [questionnaire](runs/0064240b/questionnaire/README.md) | Check | Advance and backtrack in Journey. Compare retained cadence and weekdays in Worksheet at desktop and narrow widths. Close if the new planning example covers both. | Open |
| VC-050 | 10 | [breadcrumb](runs/0064240b/breadcrumb/README.md) | Decide | The separator selector is an extra capability. Compare Trail at the same separator and preserve the option. | Open |
| VC-104 | 11 | [dropzone](runs/0064240b/dropzone/README.md) | Decide | Match the advertised type and size policy to the local validator. Use local fixtures only. Any change to accepted types or limits needs a product decision. | Open |

## Form fields

| ID | Task | Page | Class | Expected result | Disposition |
| --- | --- | --- | --- | --- | --- |
| VC-146 | 12 | [input](runs/0064240b/input/README.md) | Fix | InputExample clears and disables Clear without restoring focus. Return focus to that field on click and keyboard activation. Verify immediate typing and update the displayed example. | Open |
| VC-191 | 13 | [multi-select](runs/0064240b/multi-select/README.md) | Demo | Compare the initial Writing token and art with the reference. Exercise remove, add, disabled Archive and Save. Keep the placement check separate. | Open |
| VC-112 | 14 | [field](runs/0064240b/field/README.md) | Check | Use the same workspace value, invalid state and surface. Check the integrated group outline, helper and input ring with and without focus. | Open |
| VC-113 | 14 | [field](runs/0064240b/field/README.md) | Check | Use the same workspace value, invalid state and surface. Check the integrated group outline, helper and input ring with and without focus. | Open |
| VC-145 | 15 | [input](runs/0064240b/input/README.md) | Check | Match the Notes prefix and the Inset surface, then compare Plain and Addons with equivalent content. Retain available compositions. | Open |
| VC-147 | 15 | [input](runs/0064240b/input/README.md) | Check | Match the Notes prefix and the Inset surface, then compare Plain and Addons with equivalent content. Retain available compositions. | Open |
| VC-149 | 16 | [input-group](runs/0064240b/input-group/README.md) | Check | Use the same draft in Address, Search and Composer. Check attachments, instructions and status placement after the shared width pass. | Open |
| VC-150 | 16 | [input-group](runs/0064240b/input-group/README.md) | Check | Use the same draft in Address, Search and Composer. Check attachments, instructions and status placement after the shared width pass. | Open |
| VC-151 | 17 | [input-otp](runs/0064240b/input-otp/README.md) | Check | Recheck the six-digit OTP label and completion count after Neon B’s alignment work. Preserve Alphanumeric, Clear and the 320 px viewport. | Open |
| VC-163 | 18 | [label](runs/0064240b/label/README.md) | Check | Compare Optional and Required annotation positions against the same field. Check help and label activation without duplicate indicators. | Open |
| VC-164 | 18 | [label](runs/0064240b/label/README.md) | Check | Compare Optional and Required annotation positions against the same field. Check help and label activation without duplicate indicators. | Open |
| VC-166 | 18 | [label](runs/0064240b/label/README.md) | Check | Compare Optional and Required annotation positions against the same field. Check help and label activation without duplicate indicators. | Open |
| VC-194 | 19 | [native-select](runs/0064240b/native-select/README.md) | Check | Compare a direct Field against Field and Toolbar with Apply against Toolbar. Verify defaults and status before changing the selected example. | Open |
| VC-305 | 20 | [textarea](runs/0064240b/textarea/README.md) | Check | Recheck Writing, Composer and Response after the update. Record which scenario remains absent and retain Scrollable. | Open |
| VC-306 | 20 | [textarea](runs/0064240b/textarea/README.md) | Check | Recheck Writing, Composer and Response after the update. Record which scenario remains absent and retain Scrollable. | Open |
| VC-165 | 21 | [label](runs/0064240b/label/README.md) | Decide | Stats is an additional demonstration. Retain it unless the gallery scope changes. | Open |
| VC-199 | 22 | [number-input](runs/0064240b/number-input/README.md) | Decide | Number formatting is an independent option. Preserve it while comparing Stepper, Quantity and Scrub with identical values. | Open |

## Preview and sculpture studios

| ID | Task | Page | Class | Expected result | Disposition |
| --- | --- | --- | --- | --- | --- |
| VC-230 | 23 | [preview](runs/0064240b/preview/README.md) | Fix | Preview labels an RSX example as TSX. Supply an accurate language for the nested Code view and check displayed and copied text. Keep the gallery’s JSX-like example and the existing public API working. | Open |
| VC-229 | 24 | [preview](runs/0064240b/preview/README.md) | Check | Compare the nested toolbar with equal width after the shell pass. Check Background and Copy wrapping independently from the outer workbench. | Open |
| VC-144 | 25 | [ink-sculpture](runs/0064240b/ink-sculpture/README.md) | Check | Match Ink form, engraving, tone, zoom and viewpoint in PrintSculptureStudio. Check a settled image before attributing differences to the shader. | Open |
| VC-212 | 26 | [particle-sculpture](runs/0064240b/particle-sculpture/README.md) | Check | Compare equal point counts, tint and point mode in Bloom, Seed and Pebble. Distinguish the 1,200 versus 3,600 defaults from point rendering. | Open |
| VC-277 | 27 | [shape-scene](runs/0064240b/shape-scene/README.md) | Demo | Add a comparable change-of-shape demonstration alongside Pause. Verify shape changes, pause, modal dismissal and foreground yielding. | Open |
| VC-126 | 28 | [glyph-sculpture](runs/0064240b/glyph-sculpture/README.md) | Decide | Keep Form and Alphabet independent. Map the reference presets to equivalent settings before deciding on shortcuts. | Open |

## Assembly and conversations

| ID | Task | Page | Class | Expected result | Disposition |
| --- | --- | --- | --- | --- | --- |
| VC-034 | 29 | [assembly-part](runs/0064240b/assembly-part/README.md) | Demo | AssemblyPartDemo renders a noninteractive letter. Show a persistent press-count button through Reshape. Check both settled shapes and that the count survives a second transformation. Test the example before changing assembly geometry. | Open |
| VC-035 | 29 | [assembly-part](runs/0064240b/assembly-part/README.md) | Demo | AssemblyPartDemo renders a noninteractive letter. Show a persistent press-count button through Reshape. Check both settled shapes and that the count survives a second transformation. Test the example before changing assembly geometry. | Open |
| VC-036 | 30 | [attachment](runs/0064240b/attachment/README.md) | Demo | Match the local attachment row and compact Restore action after removal. Verify the same local example returns. Use an inert sample for download behavior. | Open |
| VC-037 | 30 | [attachment](runs/0064240b/attachment/README.md) | Demo | Match the local attachment row and compact Restore action after removal. Verify the same local example returns. Use an inert sample for download behavior. | Open |
| VC-051 | 31 | [bubble](runs/0064240b/bubble/README.md) | Demo | Compare typing and completed messages, then toggle the heart and verify the count on that message. | Open |
| VC-052 | 31 | [bubble](runs/0064240b/bubble/README.md) | Demo | Compare typing and completed messages, then toggle the heart and verify the count on that message. | Open |
| VC-096 | 32 | [direction](runs/0064240b/direction/README.md) | Demo | Show the direction bar and multiline Arabic example. Check reading order, alignment and return to LTR. | Open |
| VC-119 | 33 | [focus-session](runs/0064240b/focus-session/README.md) | Demo | Match the five-minute preset and available durations. Verify switching presets updates the timer and Reset uses the selected value. | Open |
| VC-120 | 33 | [focus-session](runs/0064240b/focus-session/README.md) | Demo | Match the five-minute preset and available durations. Verify switching presets updates the timer and Reset uses the selected value. | Open |
| VC-002 | 34 | [accordion](runs/0064240b/accordion/README.md) | Check | Recheck FAQ, Chapters and Editorial once Neon changes the frame and gallery. Compare the actual accordion width inside the stage before considering a route override. | Open |
| VC-005 | 34 | [accordion](runs/0064240b/accordion/README.md) | Check | Recheck FAQ, Chapters and Editorial once Neon changes the frame and gallery. Compare the actual accordion width inside the stage before considering a route override. | Open |
| VC-009 | 35 | [activity-feed](runs/0064240b/activity-feed/README.md) | Check | Recheck Thread, Ledger and Bursts on the new layout. Compare width, disclosure and counts after the toolbar changes. | Open |
| VC-010 | 35 | [activity-feed](runs/0064240b/activity-feed/README.md) | Check | Recheck Thread, Ledger and Bursts on the new layout. Compare width, disclosure and counts after the toolbar changes. | Open |
| VC-011 | 35 | [activity-feed](runs/0064240b/activity-feed/README.md) | Check | Recheck Thread, Ledger and Bursts on the new layout. Compare width, disclosure and counts after the toolbar changes. | Open |
| VC-039 | 36 | [avatar](runs/0064240b/avatar/README.md) | Check | Compare Portrait, Identity and Participants by the live controls. Toggle initials on the same profile separately from switching profiles. | Open |
| VC-040 | 36 | [avatar](runs/0064240b/avatar/README.md) | Check | Compare Portrait, Identity and Participants by the live controls. Toggle initials on the same profile separately from switching profiles. | Open |
| VC-046 | 37 | [bento-builder](runs/0064240b/bento-builder/README.md) | Check | Check dragging and nested scrolling at desktop and narrow widths. A small difference in total height alone is insufficient. | Open |
| VC-083 | 38 | [compact-dashboard](runs/0064240b/compact-dashboard/README.md) | Check | Compare task titles and completed styling after the canvas background and frame width changes. Verify that all tasks remain reachable. | Open |
| VC-155 | 39 | [invite-card](runs/0064240b/invite-card/README.md) | Decide | Invitation names, dates and place are fixture choices. Preserve the working accept and decline treatments. | Open |

## Buttons and appearance

| ID | Task | Page | Class | Expected result | Disposition |
| --- | --- | --- | --- | --- | --- |
| VC-028 | 40 | [animated-number](runs/0064240b/animated-number/README.md) | Demo | Compare Roll and Steps with the same settled amount and type scale. Exercise Add 125.25 and Subtract 375.50 and verify fractional values. | Open |
| VC-029 | 40 | [animated-number](runs/0064240b/animated-number/README.md) | Demo | Compare Roll and Steps with the same settled amount and type scale. Exercise Add 125.25 and Subtract 375.50 and verify fractional values. | Open |
| VC-055 | 41 | [button](runs/0064240b/button/README.md) | Demo | Add a comparable Block example and a local count with success, failure and loading outcomes. Verify re-enabling and repeated clicks without removing supported surfaces. | Open |
| VC-056 | 41 | [button](runs/0064240b/button/README.md) | Demo | Add a comparable Block example and a local count with success, failure and loading outcomes. Verify re-enabling and repeated clicks without removing supported surfaces. | Open |
| VC-057 | 42 | [button-group](runs/0064240b/button-group/README.md) | Demo | Compare Week and Month in a full-width note group. Show the current overview and note count. Check keyboard selection and retain icon and radius options. | Open |
| VC-058 | 42 | [button-group](runs/0064240b/button-group/README.md) | Demo | Compare Week and Month in a full-width note group. Show the current overview and note count. Check keyboard selection and retain icon and radius options. | Open |
| VC-059 | 42 | [button-group](runs/0064240b/button-group/README.md) | Demo | Compare Week and Month in a full-width note group. Show the current overview and note count. Check keyboard selection and retain icon and radius options. | Open |
| VC-228 | 43 | [presence](runs/0064240b/presence/README.md) | Demo | Hide Rise, wait for exit, check the explanatory replacement, then Show and repeat. | Open |
| VC-271 | 44 | [separator](runs/0064240b/separator/README.md) | Demo | Compare a vertical separator inside the same composition first. Keep the horizontal and other examples reachable. | Open |
| VC-272 | 44 | [separator](runs/0064240b/separator/README.md) | Demo | Compare a vertical separator inside the same composition first. Keep the horizontal and other examples reachable. | Open |
| VC-307 | 45 | [theme-toggle](runs/0064240b/theme-toggle/README.md) | Demo | Show a contained appearance example. Exercise both theme states, sample sizes and labels without changing the surrounding docs theme. | Open |
| VC-308 | 45 | [theme-toggle](runs/0064240b/theme-toggle/README.md) | Demo | Show a contained appearance example. Exercise both theme states, sample sizes and labels without changing the surrounding docs theme. | Open |
| VC-062 | 46 | [buy-me-coffee](runs/0064240b/buy-me-coffee/README.md) | Check | Compare the first support card and explanatory text at equal width after the gallery fix. Keep the test local. | Open |
| VC-130 | 47 | [hero-button](runs/0064240b/hero-button/README.md) | Check | Recount examples after gallery generation changes. Check loading and disabled Start building with the same shape and approach. | Open |
| VC-061 | 48 | [buy-me-coffee](runs/0064240b/buy-me-coffee/README.md) | Decide | Preserve URL validation. Decide whether the demo opens local information or an external example. Do not follow a support link in a replay. | Open |
| VC-135 | 49 | [icon](runs/0064240b/icon/README.md) | Decide | Camera search covers a curated selection versus the full catalog. Decide on catalog coverage separately from drawing quality. Preserve RSX-specific copy. | Open |
| VC-138 | 49 | [icon](runs/0064240b/icon/README.md) | Decide | Camera search covers a curated selection versus the full catalog. Decide on catalog coverage separately from drawing quality. Preserve RSX-specific copy. | Open |

## Cards and feedback

| ID | Task | Page | Class | Expected result | Disposition |
| --- | --- | --- | --- | --- | --- |
| VC-064 | 50 | [card](runs/0064240b/card/README.md) | Demo | Start with Editorial and compare Project and Collection artwork, hierarchy and copy. Keep the release checklist reachable. | Open |
| VC-065 | 50 | [card](runs/0064240b/card/README.md) | Demo | Start with Editorial and compare Project and Collection artwork, hierarchy and copy. Keep the release checklist reachable. | Open |
| VC-066 | 50 | [card](runs/0064240b/card/README.md) | Demo | Start with Editorial and compare Project and Collection artwork, hierarchy and copy. Keep the release checklist reachable. | Open |
| VC-077 | 51 | [collapsible](runs/0064240b/collapsible/README.md) | Demo | Restore the three-step Checklist and fuller Inspector rows with the guide affordance. Check both open and disabled states without hiding controls. | Open |
| VC-078 | 51 | [collapsible](runs/0064240b/collapsible/README.md) | Demo | Restore the three-step Checklist and fuller Inspector rows with the guide affordance. Check both open and disabled states without hiding controls. | Open |
| VC-161 | 52 | [item-adornment](runs/0064240b/item-adornment/README.md) | Demo | Compare None with both inner reference boxes off. Ensure the row still has its text and action without unintended placeholder boxes. | Open |
| VC-224 | 53 | [popover](runs/0064240b/popover/README.md) | Demo | Compare an editable Personal label with focused selection. Verify Done commits the local value and Escape leaves it unchanged. | Open |
| VC-234 | 54 | [progress](runs/0064240b/progress/README.md) | Demo | Match the track and the presentation independently at 45%. Check Line thickness, Segmented count and Orbit arc against the same layout. Preserve Increase and unknown-state behavior. | Open |
| VC-235 | 54 | [progress](runs/0064240b/progress/README.md) | Demo | Match the track and the presentation independently at 45%. Check Line thickness, Segmented count and Orbit arc against the same layout. Preserve Increase and unknown-state behavior. | Open |
| VC-239 | 54 | [progress](runs/0064240b/progress/README.md) | Demo | Match the track and the presentation independently at 45%. Check Line thickness, Segmented count and Orbit arc against the same layout. Preserve Increase and unknown-state behavior. | Open |
| VC-041 | 55 | [badge](runs/0064240b/badge/README.md) | Check | Compare Counter and Tag with the same treatment and note count. Retest Add a local note before deciding if a color issue remains. | Open |
| VC-159 | 56 | [item-adornment](runs/0064240b/item-adornment/README.md) | Decide | Keep Custom and independent shape selection. The reference toolbar can disagree with its inner checkboxes. | Open |
| VC-225 | 57 | [popover](runs/0064240b/popover/README.md) | Decide | Keep the extra placement tests and alignment options. A reference with no equivalent picker cannot establish a placement bug. | Open |

## Menus and overlays

| ID | Task | Page | Class | Expected result | Disposition |
| --- | --- | --- | --- | --- | --- |
| VC-080 | 58 | [combobox](runs/0064240b/combobox/README.md) | Demo | Show the Personal notes selection, status and empty results at comparable widths. Keep the usable cleared state. | Open |
| VC-081 | 59 | [command](runs/0064240b/command/README.md) | Demo | Demonstrate inline search with Archive and its status. Keep the modal example and verify selection, Escape and return focus separately. | Open |
| VC-082 | 59 | [command](runs/0064240b/command/README.md) | Demo | Demonstrate inline search with Archive and its status. Keep the modal example and verify selection, Escape and return focus separately. | Open |
| VC-084 | 60 | [context-menu](runs/0064240b/context-menu/README.md) | Demo | Show a labelled context menu with Duplicate, a separator and a Pin note checkbox. Verify that status and checked state update on pin and unpin. | Open |
| VC-085 | 60 | [context-menu](runs/0064240b/context-menu/README.md) | Demo | Show a labelled context menu with Duplicate, a separator and a Pin note checkbox. Verify that status and checked state update on pin and unpin. | Open |
| VC-090 | 61 | [date-picker](runs/0064240b/date-picker/README.md) | Demo | Align the September 2026 appointment example and week-number option. Test date selection and reopening without changing the library’s calendar default. | Open |
| VC-102 | 62 | [dropdown-menu](runs/0064240b/dropdown-menu/README.md) | Demo | Compare Note actions and its Pin status. Keep Sort notes available and verify dismissal and focus return. | Open |
| VC-180 | 63 | [menubar](runs/0064240b/menubar/README.md) | Demo | Compare a left-aligned Notebook and View menu at equal width. Check arrow navigation, selection, Escape and Compact view. | Open |
| VC-284 | 64 | [slider](runs/0064240b/slider/README.md) | Demo | Match the 45-minute sample and segmented ticks. Check Range and Vertical alongside the four thumb treatments, including keyboard increments. | Open |
| VC-285 | 64 | [slider](runs/0064240b/slider/README.md) | Demo | Match the 45-minute sample and segmented ticks. Check Range and Vertical alongside the four thumb treatments, including keyboard increments. | Open |
| VC-311 | 65 | [toast](runs/0064240b/toast/README.md) | Demo | Default and Cream were paired incorrectly. Cream matches both reference backgrounds. Compare the initial sample choice, retain Default and Danger and retest Actionable Undo. No shared token change indicated. | Open |
| VC-313 | 66 | [toggle-group](runs/0064240b/toggle-group/README.md) | Demo | Show Bold and Italic selected in Multiple and exercise Underline. Compare size and status and retain Single. Recheck selection after a treatment change with Neon’s state fix. | Open |
| VC-315 | 66 | [toggle-group](runs/0064240b/toggle-group/README.md) | Demo | Show Bold and Italic selected in Multiple and exercise Underline. Compare size and status and retain Single. Recheck selection after a treatment change with Neon’s state fix. | Open |
| VC-079 | 67 | [combobox](runs/0064240b/combobox/README.md) | Check | Filter Read, select Reading list by click and Enter, and confirm selection, input focus and a closed list. Typing should reopen it. The reference appears to reopen on focus restoration. Preserve accessible closing behavior. | Open |
| VC-268 | 68 | [select](runs/0064240b/select/README.md) | Check | Recheck Editorial, Contour and Inset widths, status and placement in the updated rhythm example after Neon B’s Select work. | Open |
| VC-299 | 69 | [tabs](runs/0064240b/tabs/README.md) | Check | Recheck notebook panel width after shell and preview width changes. Verify keyboard selection persists through treatment switches. | Open |
| VC-312 | 70 | [toggle](runs/0064240b/toggle/README.md) | Check | Recheck Tool, Bookmark and Preference labels and pressed states on the updated examples. Preserve additional treatments. | Open |
| VC-300 | 71 | [tabs](runs/0064240b/tabs/README.md) | Decide | Retain the extra Default treatment unless the product scope changes. | Open |

## Collections and panels

| ID | Task | Page | Class | Expected result | Disposition |
| --- | --- | --- | --- | --- | --- |
| VC-176 | 72 | [marker](runs/0064240b/marker/README.md) | Demo | Compare decorated status rows and times. Verify the marker stays aligned as the label wraps. Retain Default. | Open |
| VC-177 | 72 | [marker](runs/0064240b/marker/README.md) | Demo | Compare decorated status rows and times. Verify the marker stays aligned as the label wraps. Retain Default. | Open |
| VC-183 | 73 | [message](runs/0064240b/message/README.md) | Demo | Show sender and avatar in the conversation. Verify incoming and Me alignment with the same message text. | Open |
| VC-184 | 73 | [message](runs/0064240b/message/README.md) | Demo | Show sender and avatar in the conversation. Verify incoming and Me alignment with the same message text. | Open |
| VC-206 | 74 | [organism-composition](runs/0064240b/organism-composition/README.md) | Demo | Compare Chat first. Check that Dashboard and Side panel render their intended content, keeping all seven compositions and preserving the chosen kind. | Open |
| VC-207 | 74 | [organism-composition](runs/0064240b/organism-composition/README.md) | Demo | Compare Chat first. Check that Dashboard and Side panel render their intended content, keeping all seven compositions and preserving the chosen kind. | Open |
| VC-255 | 75 | [resizable](runs/0064240b/resizable/README.md) | Demo | Compare the vertical split with matched panes. Verify keyboard and pointer resizing and keep the horizontal example. | Open |
| VC-292 | 76 | [swapy](runs/0064240b/swapy/README.md) | Demo | Compare the illustrated grid with matched starting order. Swap two cards, check the resulting order and swap them back. | Open |
| VC-293 | 76 | [swapy](runs/0064240b/swapy/README.md) | Demo | Compare the illustrated grid with matched starting order. Swap two cards, check the resulting order and swap them back. | Open |
| VC-156 | 77 | [item](runs/0064240b/item/README.md) | Check | Recheck Ledger, Cover and Detail in the new illustrated example. Verify selection and detail actions before closing the older single-row finding. | Open |
| VC-157 | 77 | [item](runs/0064240b/item/README.md) | Check | Recheck Ledger, Cover and Detail in the new illustrated example. Verify selection and detail actions before closing the older single-row finding. | Open |
| VC-185 | 78 | [message-scroller](runs/0064240b/message-scroller/README.md) | Check | Use equal initial counts, append two messages, then compare the counter and scroll position at the end and while reading earlier messages. | Open |
| VC-187 | 79 | [milestone-path](runs/0064240b/milestone-path/README.md) | Check | In Sequence and Review, expand details, fail, retry, complete and reset the four-step project. Record unrecoverable states separately from row styling. | Open |
| VC-189 | 80 | [motion-drawer](runs/0064240b/motion-drawer/README.md) | Check | Open both drawers from Start. Compare Overview, closing and focus return. Rerun from End to isolate edge selection. | Open |
| VC-278 | 81 | [sheet](runs/0064240b/sheet/README.md) | Check | Open both sheets from End at the same width. Compare containment, dismissal, focus return and responsive layout separately from preferences versus reading-list content. | Open |
| VC-279 | 81 | [sheet](runs/0064240b/sheet/README.md) | Check | Open both sheets from End at the same width. Compare containment, dismissal, focus return and responsive layout separately from preferences versus reading-list content. | Open |
| VC-320 | 82 | [typography](runs/0064240b/typography/README.md) | Check | Compare the new Field journal heading, body and metadata at matching scale. Record any missing role or size independently of wording. | Open |
| VC-333 | 83 | [work-side-panel](runs/0064240b/work-side-panel/README.md) | Check | Normalize task count and initial completion. Verify the fraction after one action before treating 50% versus 67% as a calculation error. | Open |
| VC-162 | 84 | [kbd](runs/0064240b/kbd/README.md) | Decide | Keep the Mac and Windows shortcut selector. Compare the same platform before judging key styling. | Open |
| VC-232 | 85 | [profile-card](runs/0064240b/profile-card/README.md) | Decide | Keep fictional profile names and descriptions local. Recheck only if matching text length exposes a layout issue. | Open |

## Text and chart examples

| ID | Task | Page | Class | Expected result | Disposition |
| --- | --- | --- | --- | --- | --- |
| VC-264 | 86 | [scroll-reveal](runs/0064240b/scroll-reveal/README.md) | Demo | At manual 50% make the phrase visible without scrolling another viewport. Compare a 1% key step with the current 5% step. Test 50 → 51 → 50, Home, End and Follow scroll without changing normalized progress. | Open |
| VC-265 | 86 | [scroll-reveal](runs/0064240b/scroll-reveal/README.md) | Demo | At manual 50% make the phrase visible without scrolling another viewport. Compare a 1% key step with the current 5% step. Test 50 → 51 → 50, Home, End and Follow scroll without changing normalized progress. | Open |
| VC-033 | 87 | [article-headings](runs/0064240b/article-headings/README.md) | Demo | Match the two-heading composition, type scale and Deliberate option. Check active heading as the article scrolls. | Open |
| VC-067 | 88 | [caret-swap](runs/0064240b/caret-swap/README.md) | Demo | Compare Thought and Memory samples. Check caret placement in both, retaining size controls. | Open |
| VC-110 | 89 | [falling-text](runs/0064240b/falling-text/README.md) | Demo | Match the longer sentence in Scatter and Gentle. Check that the text remains legible before triggering and after replay. | Open |
| VC-111 | 89 | [falling-text](runs/0064240b/falling-text/README.md) | Demo | Match the longer sentence in Scatter and Gentle. Check that the text remains legible before triggering and after replay. | Open |
| VC-115 | 90 | [float-layer](runs/0064240b/float-layer/README.md) | Demo | Compare the illustrated layer with the Scroll sample. Check its resting position and scroll bounds. Retain motion options. | Open |
| VC-116 | 90 | [float-layer](runs/0064240b/float-layer/README.md) | Demo | Compare the illustrated layer with the Scroll sample. Check its resting position and scroll bounds. Retain motion options. | Open |
| VC-213 | 91 | [particle-text](runs/0064240b/particle-text/README.md) | Demo | Compare Gather and Fine on the same phrase, with the same type dimensions. Verify point density after settling and preserve local branding. | Open |
| VC-214 | 91 | [particle-text](runs/0064240b/particle-text/README.md) | Demo | Compare Gather and Fine on the same phrase, with the same type dimensions. Verify point density after settling and preserve local branding. | Open |
| VC-302 | 92 | [text-reveal](runs/0064240b/text-reveal/README.md) | Demo | Match text length, scale and framing across all seven treatments. Check start and settled content. Timing remains a separate evidence gap. | Open |
| VC-321 | 93 | [typography-vortex](runs/0064240b/typography-vortex/README.md) | Demo | Compare Orbit and Focused at matched radius and type scale. Retain size controls and check the same wording at rest. | Open |
| VC-322 | 93 | [typography-vortex](runs/0064240b/typography-vortex/README.md) | Demo | Compare Orbit and Focused at matched radius and type scale. Retain size controls and check the same wording at rest. | Open |
| VC-324 | 94 | [warp-text](runs/0064240b/warp-text/README.md) | Demo | Compare Liquid and Gentle using the same phrase and font size. Check clipping at the maximum visible distortion. | Open |
| VC-325 | 94 | [warp-text](runs/0064240b/warp-text/README.md) | Demo | Compare Liquid and Gentle using the same phrase and font size. Check clipping at the maximum visible distortion. | Open |
| VC-329 | 95 | [word-relay](runs/0064240b/word-relay/README.md) | Demo | Compare the highlighted phrase and word navigation. Exercise previous, next, reset and cycle with the same sequence. | Open |
| VC-330 | 96 | [word-stream](runs/0064240b/word-stream/README.md) | Demo | Compare the Calm sample, phrase length and framing. Check Replay independently of animation timing. | Open |
| VC-332 | 96 | [word-stream](runs/0064240b/word-stream/README.md) | Demo | Compare the Calm sample, phrase length and framing. Check Replay independently of animation timing. | Open |
| VC-334 | 97 | [writing-caret](runs/0064240b/writing-caret/README.md) | Demo | Compare the entry panel and still state. Replay twice, verify the count and preserve the text length control. | Open |
| VC-335 | 97 | [writing-caret](runs/0064240b/writing-caret/README.md) | Demo | Compare the entry panel and still state. Replay twice, verify the count and preserve the text length control. | Open |
| VC-336 | 98 | [zoom-words](runs/0064240b/zoom-words/README.md) | Demo | Compare the Wide treatment at equivalent width. Check fit and wrapping separately from time-dependent blur. | Open |
| VC-030 | 99 | [appearance](runs/0064240b/appearance/README.md) | Check | Compare the same section of Appearance. Separate the additional samples responsible for the 2,160 versus 578 px height from the chart itself. | Open |
| VC-071 | 100 | [chart-tooltip](runs/0064240b/chart-tooltip/README.md) | Check | Check standalone Chart Tooltip before hover, on the same point and after leaving. Compare all three modes and Summary values 18 and 14 plus total after chart work. | Open |
| VC-072 | 100 | [chart-tooltip](runs/0064240b/chart-tooltip/README.md) | Check | Check standalone Chart Tooltip before hover, on the same point and after leaving. Compare all three modes and Summary values 18 and 14 plus total after chart work. | Open |
| VC-304 | 101 | [text-ribbon](runs/0064240b/text-ribbon/README.md) | Check | Both Wave guides exist. Compare the same tone and stroke first. The measured Ink 1 px and Pink 18 px explain the apparent omission. | Open |
| VC-323 | 102 | [variable-proximity](runs/0064240b/variable-proximity/README.md) | Check | Match the Weight sample’s wording, scale and pointer position before comparing letter response. | Open |
| VC-076 | 103 | [code-block](runs/0064240b/code-block/README.md) | Decide | Preserve Rust and terminal samples. Compare wrap and copy on the same long line. Keep the language choice separate from toolbar behavior. | Open |
| VC-270 | 104 | [semantic-bloom](runs/0064240b/semantic-bloom/README.md) | Decide | Preserve Ariadyne branding. Compare equal-length words and framing before assessing the bloom. | Open |

## Effects and scroll scenes

| ID | Task | Page | Class | Expected result | Disposition |
| --- | --- | --- | --- | --- | --- |
| VC-075 | 105 | [click-spark](runs/0064240b/click-spark/README.md) | Demo | Match the trigger, directions and status. Click twice at the same location and check the increments and radial origin. | Open |
| VC-129 | 106 | [guided-pointer](runs/0064240b/guided-pointer/README.md) | Demo | Compare three labelled waypoints and the next-step action. Verify target order and completion. | Open |
| VC-178 | 107 | [marquee](runs/0064240b/marquee/README.md) | Demo | Compare the illustrated title and subtitle sequence, sample approach and dimensions. Check for an empty gap on wrap and retain direction selection. | Open |
| VC-179 | 107 | [marquee](runs/0064240b/marquee/README.md) | Demo | Compare the illustrated title and subtitle sequence, sample approach and dimensions. Check for an empty gap on wrap and retain direction selection. | Open |
| VC-260 | 108 | [scroll-expand](runs/0064240b/scroll-expand/README.md) | Demo | Compare the inline illustrated scene at equal initial scale. Check page scroll, manual progress and return to scrolling without jumping. | Open |
| VC-261 | 108 | [scroll-expand](runs/0064240b/scroll-expand/README.md) | Demo | Compare the inline illustrated scene at equal initial scale. Check page scroll, manual progress and return to scrolling without jumping. | Open |
| VC-139 | 109 | [image-masking](runs/0064240b/image-masking/README.md) | Check | Recheck Daisy with Clip using the same art and dimensions after landscape work. Compare rounded and angular points only after matching the mask and method. | Open |
| VC-140 | 109 | [image-masking](runs/0064240b/image-masking/README.md) | Check | Recheck Daisy with Clip using the same art and dimensions after landscape work. Compare rounded and angular points only after matching the mask and method. | Open |
| VC-263 | 110 | [scroll-organism](runs/0064240b/scroll-organism/README.md) | Check | Compare page-scroll rotation at 25%, 50% and the end. At 25% the baseline angles agree within 0.02°. Different scroll lengths explain the mismatch at 300 px. | Open |
| VC-266 | 111 | [sculpture-orbit](runs/0064240b/sculpture-orbit/README.md) | Check | Match Pebble and stage scale. Separate filled masks from printed 3D scenes before judging orbit geometry. | Open |
| VC-274 | 112 | [shape-artwork](runs/0064240b/shape-artwork/README.md) | Check | Compare the three Shape Artwork forms at the same scale and orientation. Keep the larger Shape studio separate. | Open |
| VC-275 | 112 | [shape-artwork](runs/0064240b/shape-artwork/README.md) | Check | Compare the three Shape Artwork forms at the same scale and orientation. Keep the larger Shape studio separate. | Open |
| VC-301 | 113 | [target-cursor](runs/0064240b/target-cursor/README.md) | Check | Match target sizes and hover sequence, then compare brackets and counts independently of labels and pointer timing. | Open |
| VC-262 | 114 | [scroll-organism](runs/0064240b/scroll-organism/README.md) | Decide | Preserve the additional shape menu and select the same shape before comparing rotation. | Open |
