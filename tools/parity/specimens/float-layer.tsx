import { useState } from "react";
import { Card, CardTitle } from "@/registry/cojeev/ui/card";
import { FloatLayer } from "@/registry/cojeev/ui/float-layer";

export default function Specimen() {
  const [explored, setExplored] = useState(false);
  return (
    <div style={{ display: "grid", justifyItems: "center", gap: 48, padding: "48px 16px", width: "100%", minWidth: 0 }}>
      <FloatLayer id="float-drift" depth={80} drift={9}>
        <Card variant="pink"><CardTitle>Idle drift</CardTitle></Card>
      </FloatLayer>
      <FloatLayer id="float-scroll" depth={-80} drift={0} replay delay={0.1} revealDuration={0.6} revealDistance={40}>
        <Card variant="blue"><CardTitle>Reverse scroll</CardTitle></Card>
      </FloatLayer>
      <FloatLayer id="float-control" depth={0} drift={0} asChild
        style={{ transform: "rotate(3deg)", minHeight: 44, padding: "8px 20px" }}
        aria-pressed={explored} onClick={() => setExplored(!explored)}>
        <button type="button">{explored ? "Explored" : "Explore"}</button>
      </FloatLayer>
    </div>
  );
}
