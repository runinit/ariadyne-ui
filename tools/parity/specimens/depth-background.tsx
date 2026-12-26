import * as React from "react";
import { DepthBackground } from "@/registry/cojeev/ui/depth-background";

export default function Specimen() {
  const [still, setStill] = React.useState(false);
  return (
    <div style={{ display: "grid", gap: 12, width: "100%", minWidth: 0 }}>
      {(["pollen", "contour", "orbital"] as const).map((variant) => (
        <div key={variant} style={{ position: "relative", isolation: "isolate", height: 220, display: "grid", placeItems: "center", borderRadius: 24, overflow: "clip", background: "var(--v-paper)" }}>
          <DepthBackground variant={variant} density={1.2} seed="documentation" intensity={still ? 0 : 1} />
          <strong style={{ position: "relative" }}>{variant[0].toUpperCase() + variant.slice(1)}</strong>
        </div>
      ))}
      <button id="depth-toggle" aria-pressed={still} style={{ minHeight: 44 }} onClick={() => setStill(!still)}>Still artwork</button>
    </div>
  );
}
