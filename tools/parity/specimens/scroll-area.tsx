import * as React from "react";
import {
  ElementScrollBar,
  ScrollArea,
  ScrollAreaList,
  ScrollBar,
  ScrollbarProvider,
} from "@/registry/cojeev/ui/scroll-area";

export default function Specimen() {
  const [nativeEl, setNativeEl] = React.useState<HTMLDivElement | null>(null);
  return (
    <div style={{ display: "grid", gridTemplateColumns: "repeat(auto-fit, minmax(260px, 1fr))", gap: 16, width: "100%" }}>
      <ScrollArea id="default-area" style={{ height: 120 }} aria-label="Scrollable notes">
        {Array.from({ length: 12 }, (_, idx) => (
          <p key={idx}>{`Small discovery ${idx + 1} — a useful thought worth keeping for later.`}</p>
        ))}
      </ScrollArea>
      <ScrollArea id="ink-area" variant="ink" style={{ height: 100 }} aria-label="Ink scroll area">
        {Array.from({ length: 8 }, (_, idx) => (
          <p key={idx}>{`Ink entry ${idx + 1} — quiet contrast for long reading.`}</p>
        ))}
      </ScrollArea>
      <ScrollAreaList id="list-area" maxHeight="96px">
        {Array.from({ length: 8 }, (_, idx) => (
          <div key={idx} style={{ padding: "8px 4px" }}>{`List option ${idx + 1}`}</div>
        ))}
      </ScrollAreaList>
      <ScrollbarProvider scrollbarSize={8} scrollbarColor="#276b96" scrollbarVariant="rounded">
        <div style={{ display: "grid", gap: 12 }}>
          <ScrollArea id="rounded-area" style={{ height: 92 }} aria-label="Rounded scrollbar area">
            {Array.from({ length: 8 }, (_, idx) => (
              <p key={idx}>{`Rounded rail item ${idx + 1}`}</p>
            ))}
          </ScrollArea>
          <ScrollArea
            id="minimal-area"
            scrollbarSize={10}
            scrollbarColor="#bd4c75"
            scrollbarVariant="minimal"
            style={{ height: 92 }}
            aria-label="Minimal scrollbar area"
          >
            {Array.from({ length: 8 }, (_, idx) => (
              <p key={idx}>{`Minimal rail item ${idx + 1}`}</p>
            ))}
          </ScrollArea>
        </div>
      </ScrollbarProvider>
      <ScrollArea
        id="horizontal-area"
        style={{ height: 76 }}
        aria-label="Horizontal scrollbar preview"
        viewportWrapper={(viewport) => (
          <>
            {viewport}
            <ScrollBar orientation="horizontal" />
          </>
        )}
      >
        <div style={{ display: "flex", gap: 32, width: "max-content", padding: "16px 24px" }}>
          {Array.from({ length: 8 }, (_, idx) => (
            <span key={idx} style={{ whiteSpace: "nowrap" }}>{`Make room ${idx + 1}`}</span>
          ))}
        </div>
      </ScrollArea>
      <div style={{ position: "relative" }}>
        <div
          ref={setNativeEl}
          id="native-scroll-box"
          tabIndex={0}
          role="region"
          aria-label="Native scrollable box"
          style={{
            height: 100,
            overflowY: "auto",
            padding: "12px 32px 12px 12px",
            border: "1px solid var(--v-border)",
            borderRadius: 16,
            background: "var(--v-canvas)",
            color: "var(--v-text)",
            fontSize: 14,
            lineHeight: 1.6,
          }}
        >
          {Array.from({ length: 10 }, (_, idx) => (
            <div key={idx} style={{ padding: "4px 0" }}>
              {`Native line ${idx + 1} — adapted by ElementScrollBar.`}
            </div>
          ))}
        </div>
        <ElementScrollBar
          id="element-rail"
          scrollElement={nativeEl}
          aria-label="Native box scroll position"
        />
      </div>
    </div>
  );
}
