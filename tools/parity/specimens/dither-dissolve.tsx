import * as React from "react";
import { Button } from "@/registry/cojeev/ui/button";
import { DitherDissolve } from "@/registry/cojeev/ui/dither-dissolve";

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
        background: second ? "var(--v-blue)" : "var(--v-pink)",
        color: "var(--v-on-accent)",
        textAlign: "center",
      }}
    >
      <strong style={{ fontFamily: "var(--font-display)", fontSize: 30, lineHeight: 1.15 }}>
        {second ? "A little more possibility." : "A seed of an idea."}
      </strong>
      <p style={{ margin: 0, fontSize: 14 }}>
        {second ? "One thought, taking shape." : "Begin with something small."}
      </p>
    </div>
  );
}

export default function Specimen() {
  const [active, setActive] = React.useState(false);
  return (
    <div style={{ display: "grid", gap: 18, width: "100%", minWidth: 0, maxWidth: 480 }}>
      <DitherDissolve active={active} first={<Scene second={false} />} second={<Scene second />} />
      <div style={{ display: "flex", flexWrap: "wrap" }}>
        <Button id="dither-toggle" aria-pressed={active} onClick={() => setActive(!active)}>
          Change scene
        </Button>
      </div>
    </div>
  );
}
