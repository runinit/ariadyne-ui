import * as React from "react";
import { Shape, ShapeMorph, shapeNames, signatureShapeNames } from "@/registry/cojeev/ui/shape";

export default function Specimen() {
  const [at, setAt] = React.useState(0);
  const name = signatureShapeNames[at % signatureShapeNames.length];
  return (
    <>
      <div style={{ display: "flex", flexWrap: "wrap", gap: 12, fontSize: 40, color: "var(--v-olive)", marginBottom: 16 }}>
        {shapeNames.map((name) => <Shape key={name} name={name} />)}
        <Shape style={{ "--c": "var(--v-pink)", fontSize: 64 } as React.CSSProperties} />
        <Shape name="leaf" as="b" />
      </div>
      <button id="next" onClick={() => setAt(at + 5)}>next</button>
      <div style={{ display: "flex", gap: 16, color: "var(--v-blue)" }}>
        <div style={{ width: 120, height: 120 }}><ShapeMorph name={name} /></div>
        <div style={{ width: 120, height: 120 }}><ShapeMorph name={name} variant="outline" label="Ideas taking shape" /></div>
      </div>
    </>
  );
}
