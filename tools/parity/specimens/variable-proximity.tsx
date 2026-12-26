import * as React from "react";
import { VariableProximity } from "@/registry/cojeev/ui/variable-proximity";

export default function Specimen() {
  const [paused, setPaused] = React.useState(false);
  const [large, setLarge] = React.useState(false);
  const controls = { display: "flex", flexWrap: "wrap", gap: 8, marginBottom: 12 } as const;
  const grid = {
    display: "grid",
    gridTemplateColumns: "repeat(auto-fit,minmax(min(100%,300px),1fr))",
    gap: 12,
  } as const;

  return (
    <>
      <div style={controls}>
        <button id="toggle-paused" type="button" onClick={() => setPaused((v) => !v)}>
          {paused ? "Resume" : "Pause"}
        </button>
        <button id="toggle-size" type="button" onClick={() => setLarge((v) => !v)}>
          {large ? "Default size" : "Large size"}
        </button>
      </div>
      <div style={grid}>
        <VariableProximity
          id="vp-weight"
          text="Closer feels different"
          variant="weight"
          size={large ? "lg" : "default"}
          paused={paused}
        />
        <VariableProximity
          id="vp-pressure"
          text="Give ideas room"
          variant="pressure"
          size="sm"
          paused={paused}
        />
        <VariableProximity
          id="vp-paused"
          text="A 👩‍🚀 thought"
          variant="weight"
          size="sm"
          paused={true}
          fromWeight={250}
          toWeight={750}
          radius={180}
        />
      </div>
    </>
  );
}
