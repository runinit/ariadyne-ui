import * as React from "react";
import { Button } from "@/registry/cojeev/ui/button";
import { Label } from "@/registry/cojeev/ui/label";
import { ScrollExpand } from "@/registry/cojeev/ui/scroll-expand";
import { Slider } from "@/registry/cojeev/ui/slider";

export default function Specimen() {
  const [progress, setProgress] = React.useState(.25);
  const [native, setNative] = React.useState(false);
  return (
    <div style={{ display: "grid", gap: 16, width: "100%", minWidth: 0, gridTemplateColumns: "minmax(0,1fr)" }}>
      <ScrollExpand progress={native ? undefined : progress}>
        <div style={{ minHeight: 300, display: "grid", placeItems: "center", padding: 24, textAlign: "center" }}>
          <div aria-hidden="true" style={{ width: "min(144px,100%)", aspectRatio: "1", borderRadius: "50% 50% 12% 50%", background: "var(--v-pink)" }} />
          <p style={{ fontFamily: "var(--font-display)", fontSize: 28 }}>A little more room.</p>
        </div>
      </ScrollExpand>
      <Label>Expansion · {Math.round(progress * 100)}%</Label>
      <Slider id="expansion" thumbLabel="Expansion progress" min={0} max={1} step={.01}
        value={[progress]} disabled={native} onValueChange={([value]) => setProgress(value)} />
      <Button id="follow-scroll" variant="secondary" aria-pressed={native} onClick={() => setNative(value => !value)}>
        {native ? "Use the progress control" : "Follow page scrolling"}
      </Button>
    </div>
  );
}
