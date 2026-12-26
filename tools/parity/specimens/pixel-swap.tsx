import * as React from "react";
import { Button } from "@/registry/cojeev/ui/button";
import { PixelSwap } from "@/registry/cojeev/ui/pixel-swap";

function study(color: string, caption: string) {
  return (
    <div style={{
      display: "grid", placeItems: "center", minHeight: 320, padding: 32,
      background: `var(--v-${color})`, color: "var(--v-on-accent)", textAlign: "center",
    }}>
      <strong>{caption}</strong>
    </div>
  );
}

export default function Specimen() {
  const [active, setActive] = React.useState(false);
  return (
    <div style={{ display: "grid", gap: 20, width: "100%", minWidth: 0 }}>
      <PixelSwap
        active={active}
        first={study("pink", "A seed of an idea.")}
        second={study("blue", "Something taking shape.")}
      />
      <Button id="pixel-toggle" aria-pressed={active} onClick={() => setActive(value => !value)}>
        Swap the study
      </Button>
    </div>
  );
}
