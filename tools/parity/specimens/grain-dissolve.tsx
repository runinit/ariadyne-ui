import * as React from "react";
import { Button } from "@/registry/cojeev/ui/button";
import { GrainDissolve } from "@/registry/cojeev/ui/grain-dissolve";

function study(color: string, title: string, caption: string) {
  return (
    <div style={{
      display: "grid", alignContent: "center", gap: 16, minHeight: 330, padding: 28,
      background: `var(--v-${color})`, color: "var(--v-on-accent)", textAlign: "center",
    }}>
      <strong style={{ fontFamily: "var(--font-display)", fontSize: 30, lineHeight: 1.15 }}>{title}</strong>
      <p style={{ margin: 0, fontSize: 14 }}>{caption}</p>
    </div>
  );
}

export default function Specimen() {
  const [active, setActive] = React.useState(false);
  const [paused, setPaused] = React.useState(false);
  return (
    <div style={{ display: "grid", gap: 18, width: "100%", minWidth: 0, gridTemplateColumns: "minmax(0,1fr)" }}>
      <GrainDissolve
        active={active}
        paused={paused}
        first={study("pink", "A seed of an idea.", "Begin with something small.")}
        second={study("blue", "A little more possibility.", "One thought, taking shape.")}
      />
      <div style={{ display: "flex", flexWrap: "wrap", gap: 12 }}>
        <Button id="grain-toggle" aria-pressed={active} onClick={() => setActive(value => !value)}>
          Change scene
        </Button>
        <Button variant="secondary" aria-pressed={paused} onClick={() => setPaused(value => !value)}>
          {paused ? "Enable transition" : "Use still transitions"}
        </Button>
      </div>
    </div>
  );
}
