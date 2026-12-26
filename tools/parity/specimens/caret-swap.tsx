import { useState } from "react";
import { CaretSwap } from "@/registry/cojeev/ui/caret-swap";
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
  const [memory, setMemory] = useState(false);

  return (
    <div style={{ display: "grid", gap: 12, width: "100%", minWidth: 0 }}>
      <CaretSwap
        id="caret-sm"
        fromText="Before"
        toText="A place to remember."
        size="sm"
        paused={paused}
        replayKey={replay}
      />
      <CaretSwap
        id="caret-main"
        fromText="Another open tab?"
        toText={memory ? "A place to remember." : "A little room to think."}
        size={size}
        paused={paused}
        replayKey={replay}
      />
      <div style={{ display: "flex", gap: 8, flexWrap: "wrap", alignItems: "center" }}>
        <button
          id="caret-pause"
          type="button"
          style={trigger}
          aria-pressed={paused}
          onClick={() => setPaused((p) => !p)}
        >
          {paused ? "Resume motion" : "Pause motion"}
        </button>
        <button
          id="caret-replay"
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
          id="caret-variant"
          type="button"
          style={trigger}
          aria-pressed={memory}
          onClick={() => setMemory((m) => !m)}
        >
          {memory ? "Default phrase" : "Memory phrase"}
        </button>
        <button
          id="caret-size-sm"
          type="button"
          style={trigger}
          aria-pressed={size === "sm"}
          onClick={() => setSize("sm")}
        >
          Sm
        </button>
        <button
          id="caret-size-default"
          type="button"
          style={trigger}
          aria-pressed={size === "default"}
          onClick={() => setSize("default")}
        >
          Default
        </button>
        <button
          id="caret-size-lg"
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
