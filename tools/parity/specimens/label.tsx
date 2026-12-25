import * as React from "react";
import { Label, Stat, Stats } from "@/registry/cojeev/ui/label";

export default function Specimen() {
  return (
    <>
      <div style={{ display: "grid", gap: 12, marginBottom: 16 }}>
        <div style={{ display: "flex", gap: 12, alignItems: "center" }}>
          <Label id="lbl" htmlFor="name">Display name</Label>
          <input id="name" type="text" />
        </div>
        <Label size="sm" htmlFor="name">Compact label</Label>
        <Label as="span">As span</Label>
      </div>
      <Stats>
        <Stat>
          <span>Latency</span>
          <b>12<span className="u">ms</span></b>
        </Stat>
        <Stat variant="ul">
          <span>Requests</span>
          <b>4,210</b>
        </Stat>
        <Stat variant="ul" className="-dashed" style={{ "--wm": "var(--v-pink)" } as React.CSSProperties}>
          <span>Target</span>
          <b>99.9%</b>
        </Stat>
      </Stats>
    </>
  );
}
