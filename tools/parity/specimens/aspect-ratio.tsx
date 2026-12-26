import { useState } from "react";
import { AspectRatio } from "@/registry/cojeev/ui/aspect-ratio";
import { Button } from "@/registry/cojeev/ui/button";
import { Shape } from "@/registry/cojeev/ui/shape";

const SAMPLE_SVG =
  "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 160 120'%3E%3Crect width='160' height='120' fill='%232e6fa8'/%3E%3Ccircle cx='120' cy='38' r='22' fill='%23f4d35e'/%3E%3Cpath d='M0 88 L48 52 L92 84 L126 60 L160 92 L160 120 L0 120 Z' fill='%235b7c4f'/%3E%3C/svg%3E";

export default function Specimen() {
  const [square, setSquare] = useState(false);
  const ratio = square ? 1 : 16 / 9;
  const label = square ? "1:1" : "16:9";
  const nextLabel = square ? "Switch to 16:9" : "Switch to 1:1";

  return (
    <div style={{ display: "grid", gap: 12, width: "100%", minWidth: 0 }}>
      <div style={{ display: "flex", alignItems: "center", justifyContent: "space-between", gap: 8, flexWrap: "wrap" }}>
        <Button
          id="ratio-toggle"
          size="sm"
          variant="outline"
          onClick={() => setSquare((current) => !current)}
        >
          {nextLabel}
        </Button>
        <span
          id="ratio-readout"
          style={{ fontSize: "var(--fs-small)", color: "var(--v-text-2)", fontVariantNumeric: "tabular-nums" }}
        >
          {`Active ratio: ${label}`}
        </span>
      </div>
      <div style={{ width: "100%", maxWidth: 240 }}>
        <AspectRatio id="frame-ratio" variant="pink" ratio={ratio}>
          <Shape className="v-wm" name="star-4" />
          <span>{`${label} · frame`}</span>
        </AspectRatio>
      </div>
      <div style={{ display: "grid", gridTemplateColumns: "repeat(auto-fit,minmax(100px,1fr))", gap: 8, width: "100%", minWidth: 0 }}>
        <AspectRatio id="variant-default" ratio={16 / 9}><span>Default</span></AspectRatio>
        <AspectRatio variant="pink" ratio={16 / 9}><span>Pink</span></AspectRatio>
        <AspectRatio variant="yellow" ratio={16 / 9}><span>Yellow</span></AspectRatio>
        <AspectRatio variant="blue" ratio={16 / 9}><span>Blue</span></AspectRatio>
        <AspectRatio variant="olive" ratio={16 / 9}><span>Olive</span></AspectRatio>
      </div>
      <div style={{ display: "grid", gridTemplateColumns: "repeat(auto-fit,minmax(96px,1fr))", gap: 8, width: "100%", minWidth: 0, alignItems: "start" }}>
        <AspectRatio id="ratio-media" ratio={4 / 3}>
          <img src={SAMPLE_SVG} alt="Sample landscape artwork" />
        </AspectRatio>
        <AspectRatio variant="blue" ratio={1}>
          <Shape className="v-wm" name="blob-4" />
          <span>1:1</span>
        </AspectRatio>
        <AspectRatio variant="olive" ratio={21 / 9}>
          <span>21:9</span>
        </AspectRatio>
      </div>
    </div>
  );
}
