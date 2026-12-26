import * as React from "react";
import { Button } from "@/registry/cojeev/ui/button";
import { PortalField } from "@/registry/cojeev/ui/portal-field";

export default function Specimen() {
  const [paused, setPaused] = React.useState(false);
  const [tone, setTone] = React.useState<"balanced" | "warm" | "cool">("balanced");
  const [size, setSize] = React.useState<"sm" | "default" | "lg">("default");

  return (
    <div style={{ width: "100%", minWidth: 0, display: "grid", gap: 16 }}>
      <PortalField tone={tone} size={size} paused={paused}>
        <div style={{ textAlign: "center", maxWidth: 340 }}>
          <p style={{ fontSize: 12, color: "var(--v-text-2)", margin: "0 0 12px" }}>Room for what comes next</p>
          <p style={{ fontFamily: "var(--font-display)", fontSize: "clamp(2rem,5vw,3.5rem)", lineHeight: 1.08, margin: 0 }}>An open possibility.</p>
        </div>
      </PortalField>
      <div style={{ display: "flex", alignItems: "center", gap: 8, flexWrap: "wrap" }}>
        <Button id="pf-pause" size="sm" variant="outline" aria-pressed={paused} onClick={() => setPaused(!paused)}>
          {paused ? "Resume motion" : "Pause motion"}
        </Button>
        {([["balanced", "Balanced"], ["warm", "Warm"], ["cool", "Cool"]] as const).map(([value, label]) => (
          <Button key={value} id={`pf-tone-${value}`} size="sm" variant="ghost" aria-pressed={tone === value} onClick={() => setTone(value)}>{label}</Button>
        ))}
        {([["sm", "Small"], ["default", "Default"], ["lg", "Large"]] as const).map(([value, label]) => (
          <Button key={value} id={`pf-size-${value}`} size="sm" variant="ghost" aria-pressed={size === value} onClick={() => setSize(value)}>{label}</Button>
        ))}
      </div>
      <span style={{ fontSize: 13, color: "var(--v-text-2)" }}>Move across the halo. The page keeps its own rhythm.</span>
    </div>
  );
}
