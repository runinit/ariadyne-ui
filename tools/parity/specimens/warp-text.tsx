import { useState } from "react";
import { WarpText } from "@/registry/cojeev/ui/warp-text";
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
  const [size, setSize] = useState<ReferenceTextSize>("default");
  const [strong, setStrong] = useState(false);

  return (
    <div style={{ display: "grid", gap: 12, width: "100%", minWidth: 0 }}>
      <WarpText
        id="warp-sm"
        text="Soft heat"
        size="sm"
        strength={8}
        speed={0.9}
        paused={paused}
      />
      <WarpText
        id="warp-main"
        text="A soft surface shifts without losing the line."
        size={size}
        strength={strong ? 20 : 12}
        speed={strong ? 1.8 : 1}
        paused={paused}
      />
      <div style={{ display: "flex", gap: 8, flexWrap: "wrap", alignItems: "center" }}>
        <button
          id="warp-pause"
          type="button"
          style={trigger}
          aria-pressed={paused}
          onClick={() => setPaused((p) => !p)}
        >
          {paused ? "Resume motion" : "Pause motion"}
        </button>
        <button
          id="warp-strength"
          type="button"
          style={trigger}
          aria-pressed={strong}
          onClick={() => setStrong((s) => !s)}
        >
          {strong ? "Default warp" : "Strong warp"}
        </button>
        <button
          id="warp-size-sm"
          type="button"
          style={trigger}
          aria-pressed={size === "sm"}
          onClick={() => setSize("sm")}
        >
          Sm
        </button>
        <button
          id="warp-size-default"
          type="button"
          style={trigger}
          aria-pressed={size === "default"}
          onClick={() => setSize("default")}
        >
          Default
        </button>
        <button
          id="warp-size-lg"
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
