import * as React from "react";
import { Button } from "@/registry/cojeev/ui/button";
import { ShapeScene } from "@/registry/cojeev/ui/shape-scene";

export default function Specimen() {
  const [alternate, setAlternate] = React.useState(false);
  const [cool, setCool] = React.useState(false);
  const [clay, setClay] = React.useState(false);
  return (
    <div style={{ display: "grid", gap: 20, width: "100%", maxWidth: 600, minWidth: 0, gridTemplateColumns: "minmax(0,1fr)" }}>
      <ShapeScene density="full"
        shapes={alternate ? ["daisy-12", "pebble-tall", "scalloped-square", "seed-wing", "crescent", "cloud-3"] : undefined}
        palette={cool ? "cool" : "cojeev"} material={clay ? "clay" : "mixed"} />
      <Button id="scene-alternate" variant="secondary" aria-pressed={alternate} onClick={() => setAlternate(v => !v)}>Change the shapes</Button>
      <div style={{ display: "flex", gap: 12, flexWrap: "wrap" }}>
        <Button id="scene-cool" variant="secondary" aria-pressed={cool} onClick={() => setCool(v => !v)}>Cool</Button>
        <Button id="scene-clay" variant="secondary" aria-pressed={clay} onClick={() => setClay(v => !v)}>Clay</Button>
      </div>
    </div>
  );
}
