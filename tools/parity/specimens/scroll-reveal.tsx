import * as React from "react";
import { Button } from "@/registry/cojeev/ui/button";
import { ScrollArea } from "@/registry/cojeev/ui/scroll-area";
import { ScrollReveal } from "@/registry/cojeev/ui/scroll-reveal";
import type { ReferenceTextSize } from "@/registry/cojeev/lib/reference-text-motion";

export default function Specimen() {
  const [paused, setPaused] = React.useState(false);
  const [progress, setProgress] = React.useState(0.55);
  const [size, setSize] = React.useState<ReferenceTextSize>("default");
  const scroll = React.useRef<HTMLDivElement>(null);
  const pct = Math.round(progress * 100);

  return (
    <div style={{ display: "grid", gap: 12, width: "100%", minWidth: 0 }}>
      <ScrollArea
        id="sr-story"
        variant="plain"
        style={{ "--h": "180px", height: 180, borderRadius: 24 } as React.CSSProperties}
        viewportProps={{
          ref: scroll,
          "aria-label": "Scrollable story preview",
          style: { height: 180 },
        }}
      >
        <div style={{ height: 150, display: "grid", placeItems: "center", fontSize: 14 }}>
          A thought, coming into focus ↓
        </div>
        <ScrollReveal
          id="sr-native"
          text="Make room for meaningful work."
          scrollTarget={scroll}
          paused={paused}
          size="sm"
        />
        <div style={{ height: 170 }} />
      </ScrollArea>
      <ScrollReveal
        id="sr-controlled"
        text="Make room for meaningful work."
        progress={progress}
        paused={paused}
        size={size}
      />
      <div style={{ display: "flex", flexWrap: "wrap", gap: 8, alignItems: "center", minWidth: 0 }}>
        <Button
          id="sr-pause"
          size="sm"
          variant="outline"
          aria-pressed={paused}
          onClick={() => setPaused((p) => !p)}
        >
          {paused ? "Resume motion" : "Pause motion"}
        </Button>
        <Button
          id="sr-size-sm"
          size="sm"
          variant="ghost"
          aria-pressed={size === "sm"}
          onClick={() => setSize("sm")}
        >
          Sm
        </Button>
        <Button
          id="sr-size-default"
          size="sm"
          variant="ghost"
          aria-pressed={size === "default"}
          onClick={() => setSize("default")}
        >
          Default
        </Button>
        <Button
          id="sr-size-lg"
          size="sm"
          variant="ghost"
          aria-pressed={size === "lg"}
          onClick={() => setSize("lg")}
        >
          Lg
        </Button>
        <label htmlFor="sr-range" style={{ fontSize: 13, color: "var(--v-text-2)" }}>
          {`Reveal · ${pct}%`}
        </label>
        <input
          id="sr-range"
          type="range"
          min="0"
          max="100"
          value={pct}
          style={{ minWidth: 120, flex: "1 1 120px" }}
          onChange={(e) => setProgress(Number(e.target.value) / 100)}
        />
      </div>
      <ScrollReveal
        id="sr-still"
        text="Readable even when still."
        paused={true}
        size="sm"
      />
    </div>
  );
}
