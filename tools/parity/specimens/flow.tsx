// The travelling surface on its own: one group per character, before any component uses it.
import * as React from "react";
import { useFlowGroup } from "@/registry/cojeev/motion/use-flow";

const characters = ["glide", "stretch", "jelly", "comet", "drop", "rubber", "pebble", "ripple", "halo"];

function Group({ flow }: { flow: string }) {
  const [active, setActive] = React.useState(0);
  const ref = useFlowGroup<HTMLDivElement>();
  return (
    <div data-flow={flow}>
      <div ref={ref} data-flow-group="" data-group={flow} style={{ display: "inline-flex", gap: 4 }}>
        {["One", "Second", "A third"].map((name, i) => (
          <button key={name} type="button" aria-pressed={active === i} onClick={() => setActive(i)}>{name}</button>
        ))}
      </div>
    </div>
  );
}

export default function Specimen() {
  return <div style={{ display: "grid", gap: 8 }}>{characters.map((flow) => <Group key={flow} flow={flow} />)}</div>;
}
