import * as React from "react";
import { MotionPresence, MotionSurface } from "@/registry/cojeev/ui/presence";

export default function Specimen() {
  const [shown, setShown] = React.useState(true);
  const presets = ["fade", "rise", "slide", "scale", "settle", "soften", "focus", "mask"] as const;
  return (
    <>
      <button id="toggle" style={{ display: "block", height: 24 }} onClick={() => setShown(!shown)}>toggle</button>
      <div style={{ display: "grid", alignItems: "start", gridTemplateColumns: "repeat(4,68px)", gap: 12, marginTop: 16, minHeight: 180 }}>
        {presets.map((preset) => (
          <MotionPresence key={preset}>
            {shown && <MotionSurface key="note" preset={preset} style={{ background: "var(--v-pink)", padding: 16, height: 64 }}>Note</MotionSurface>}
          </MotionPresence>
        ))}
        <MotionPresence>
          {shown && <MotionSurface key="p" asChild delay={0.1} exitDelay={0.1} exitDuration={0.3}><p>As a paragraph</p></MotionSurface>}
        </MotionPresence>
      </div>
    </>
  );
}
