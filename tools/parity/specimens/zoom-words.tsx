import { useState } from "react";
import { ZoomWords } from "@/registry/cojeev/ui/zoom-words";
import type { ReferenceTextSize } from "@/registry/cojeev/lib/reference-text-motion";

const trigger = {
  minHeight: 40,
  padding: "6px 12px",
  border: "1px solid var(--v-border)",
  borderRadius: "var(--r-md)",
  background: "var(--v-surface)",
  color: "var(--v-text)",
  fontSize: 13,
  lineHeight: "18px",
  cursor: "pointer",
} as const;

export default function Specimen() {
  const [paused, setPaused] = useState(false);
  const [replay, setReplay] = useState(0);
  const [size, setSize] = useState<ReferenceTextSize>("default");

  return (
    <div style={{ display: "grid", gap: 12, width: "100%", minWidth: 0 }}>
      <ZoomWords
        id="zoom-sm"
        text="A quiet room to think."
        size="sm"
        paused={paused}
        replayKey={replay}
      />
      <ZoomWords
        id="zoom-main"
        text="Follow every word closely."
        size={size}
        paused={paused}
        replayKey={replay}
      />
      <div style={{ display: "flex", gap: 8, flexWrap: "wrap", alignItems: "center" }}>
        <button
          id="zoom-pause"
          type="button"
          style={trigger}
          aria-pressed={paused}
          onClick={() => setPaused((p) => !p)}
        >
          {paused ? "Resume motion" : "Pause motion"}
        </button>
        <button
          id="zoom-replay"
          type="button"
          style={trigger}
          onClick={() => {
            setReplay((n) => n + 1);
            setPaused(false);
          }}
        >
          Replay
        </button>
        <button
          id="zoom-size-sm"
          type="button"
          style={trigger}
          aria-pressed={size === "sm"}
          onClick={() => setSize("sm")}
        >
          Sm
        </button>
        <button
          id="zoom-size-default"
          type="button"
          style={trigger}
          aria-pressed={size === "default"}
          onClick={() => setSize("default")}
        >
          Default
        </button>
        <button
          id="zoom-size-lg"
          type="button"
          style={trigger}
          aria-pressed={size === "lg"}
          onClick={() => setSize("lg")}
        >
          Lg
        </button>
      </div>
    </div>
  );
}
