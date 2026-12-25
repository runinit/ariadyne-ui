import * as React from "react";
import { Button } from "@/registry/cojeev/ui/button";
import {
  Textarea,
  TextareaComposer,
  TextareaComposerBar,
  TextareaCount,
  TextareaScrollArea,
} from "@/registry/cojeev/ui/textarea";

const SCROLL_TEXT =
  "Line 01 — Quiet margin notes\nLine 02 — Keep the draft moving\nLine 03 — Short paragraphs breathe\nLine 04 — Measure before trimming\nLine 05 — Let headings carry weight\nLine 06 — Save the rough sketches\nLine 07 — Review spacing at rest\nLine 08 — Check focus visibility\nLine 09 — Preserve native editing\nLine 10 — Scrollbars track edits\nLine 11 — Resize from lower edge\nLine 12 — Keyboard navigation works\nLine 13 — Respect reduced motion\nLine 14 — Keep light and dark clear\nLine 15 — Verify narrow viewports\nLine 16 — Final line in the buffer";

export default function Specimen() {
  const [draft, setDraft] = React.useState("A short draft ready to share.");
  const stack = { display: "grid", gap: 12, maxWidth: 480 } as const;
  return (
    <div style={stack}>
      <Textarea id="default-note" placeholder="Write a thought…" />
      <Textarea
        id="contour-note"
        appearance="contour"
        radius="soft"
        style={{ minHeight: 64, height: 64 }}
        defaultValue="Contour surface"
      />
      <Textarea
        id="editorial-note"
        appearance="editorial"
        style={{ minHeight: 64, height: 64 }}
        defaultValue="Editorial surface"
      />
      <Textarea
        id="inset-note"
        appearance="inset"
        style={{ minHeight: 64, height: 64 }}
        defaultValue="Inset surface"
      />
      <Textarea
        id="disabled-note"
        disabled
        style={{ minHeight: 56, height: 56 }}
        defaultValue="Read-only draft"
      />
      <TextareaScrollArea id="scroll-wrap">
        <Textarea
          id="scroll-note"
          style={{ minHeight: 112, height: 112 }}
          defaultValue={SCROLL_TEXT}
        />
      </TextareaScrollArea>
      <TextareaComposer id="composer-shell">
        <Textarea
          id="composer-note"
          name="draft"
          rows={3}
          maxLength={240}
          style={{ minHeight: 76, height: 76 }}
          value={draft}
          onChange={(e) => setDraft(e.target.value)}
        />
        <TextareaComposerBar style={{ justifyContent: "space-between" }}>
          <TextareaCount id="composer-count" value={draft} maxLength={240} />
          <Button size="sm">Send</Button>
        </TextareaComposerBar>
      </TextareaComposer>
    </div>
  );
}
