import * as React from "react";
import { Button } from "@/registry/cojeev/ui/button";
import { WaveWipe } from "@/registry/cojeev/ui/wave-wipe";

function Scene({ second }: { second: boolean }) {
  return (
    <div
      style={{
        minHeight: 330,
        display: "grid",
        alignContent: "center",
        justifyItems: "center",
        gap: 16,
        padding: 28,
        background: second ? "var(--v-olive)" : "var(--v-blue)",
        color: "var(--v-on-accent)",
        textAlign: "center",
      }}
    >
      <strong style={{ fontFamily: "var(--font-display)", fontSize: 30, lineHeight: 1.15 }}>
        {second ? "A rising crest." : "A calm surface."}
      </strong>
      <p style={{ margin: 0, fontSize: 14 }}>
        {second ? "The next study sweeps into view." : "Wait for the tide to turn."}
      </p>
    </div>
  );
}

export default function Specimen() {
  const [active, setActive] = React.useState(false);
  return (
    <div style={{ display: "grid", gap: 18, width: "100%", minWidth: 0, maxWidth: 480 }}>
      <WaveWipe active={active} first={<Scene second={false} />} second={<Scene second />} />
      <div style={{ display: "flex", flexWrap: "wrap" }}>
        <Button id="wave-wipe-toggle" aria-pressed={active} onClick={() => setActive(!active)}>
          Change scene
        </Button>
      </div>
    </div>
  );
}
