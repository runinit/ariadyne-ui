import * as React from "react";
import { Button } from "@/registry/cojeev/ui/button";
import { SculptureOrbit } from "@/registry/cojeev/ui/sculpture-orbit";

export default function Specimen() {
  const [disabled, setDisabled] = React.useState(false);
  return (
    <div style={{ display: "grid", gap: 16, width: "100%", minWidth: 0, gridTemplateColumns: "minmax(0,1fr)" }}>
      <SculptureOrbit disabled={disabled}>
        {({ turn, pitch, zoom }) => (
          <div style={{ display: "grid", placeItems: "center", height: 260, background: "var(--v-beige)", userSelect: "none" }}>
            <div aria-hidden="true" style={{
              width: 112, height: 112, border: "3px solid var(--v-text)", borderRadius: "50% 12% 12%",
              background: "var(--v-pink)", boxShadow: "10px 10px 0 var(--v-text)",
              transform: `perspective(420px) rotateX(${pitch}deg) rotateY(${turn}deg) scale(${zoom})`,
            }} />
            <span style={{ fontVariantNumeric: "tabular-nums" }}>{`Turn ${Math.round(turn)}° · Tilt ${Math.round(pitch)}° · ${Math.round(zoom * 100)}%`}</span>
          </div>
        )}
      </SculptureOrbit>
      <Button id="toggle-orbit" variant="secondary" onClick={() => setDisabled(value => !value)}>
        {disabled ? "Enable orbit" : "Disable orbit"}
      </Button>
    </div>
  );
}
