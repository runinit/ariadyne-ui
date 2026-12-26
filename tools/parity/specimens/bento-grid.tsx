import * as React from "react";
import { BentoGrid, type BentoLayout, type BentoVariant } from "@/registry/cojeev/ui/bento-grid";
import { Button } from "@/registry/cojeev/ui/button";

function baseLayout(seed: number): BentoLayout {
  return {
    columns: 4,
    rows: 2,
    seed,
    tiles: [
      { id: "a", x: 0, y: 0, width: 2, height: 1, label: "Make room" },
      { id: "b", x: 2, y: 0, width: 2, height: 1, label: "In progress" },
      { id: "c", x: 0, y: 1, width: 1, height: 1, label: "Perspective" },
      { id: "d", x: 1, y: 1, width: 3, height: 1, label: "Keep going" },
    ],
  };
}

function regroupedLayout(seed: number): BentoLayout {
  return {
    columns: 4,
    rows: 2,
    seed,
    tiles: [
      { id: "a", x: 0, y: 0, width: 1, height: 2, label: "Make room" },
      { id: "b", x: 1, y: 0, width: 2, height: 1, label: "In progress" },
      { id: "c", x: 3, y: 0, width: 1, height: 2, label: "Perspective" },
      { id: "d", x: 1, y: 1, width: 2, height: 1, label: "Keep going" },
    ],
  };
}

const INVALID_LAYOUT: BentoLayout = {
  columns: 4,
  rows: 2,
  seed: 17,
  tiles: [{ id: "only", x: 0, y: 0, width: 2, height: 1, label: "Incomplete" }],
};

export default function Specimen() {
  const [variant, setVariant] = React.useState<BentoVariant>("classic");
  const [seed, setSeed] = React.useState(17);
  const [regrouped, setRegrouped] = React.useState(false);
  const [custom, setCustom] = React.useState(false);
  const [invalid, setInvalid] = React.useState(false);

  const layout = invalid
    ? INVALID_LAYOUT
    : regrouped
      ? regroupedLayout(seed)
      : baseLayout(seed);

  return (
    <div style={{ display: "grid", gap: 12, width: "100%" }}>
      <div style={{ display: "flex", flexWrap: "wrap", gap: 8 }}>
        <Button id="mode-classic" size="sm" variant="secondary" onClick={() => setVariant("classic")}>
          Classic
        </Button>
        <Button id="mode-interlock" size="sm" variant="secondary" onClick={() => setVariant("interlock")}>
          Interlock
        </Button>
        <Button id="reshape-seed" size="sm" variant="secondary" onClick={() => setSeed((s) => (s === 17 ? 42 : 17))}>
          Reshape
        </Button>
        <Button id="mode-regroup" size="sm" variant="secondary" onClick={() => setRegrouped((v) => !v)}>
          Regroup
        </Button>
        <Button id="toggle-custom" size="sm" variant="secondary" onClick={() => setCustom((v) => !v)}>
          {custom ? "Default" : "Custom"}
        </Button>
        <Button id="toggle-invalid" size="sm" variant="secondary" onClick={() => setInvalid((v) => !v)}>
          {invalid ? "Valid" : "Invalid"}
        </Button>
      </div>
      <BentoGrid
        id="bento-main"
        layout={layout}
        variant={variant}
        renderTile={
          custom
            ? (tile) => (
                <>
                  <span className="v-bento__number">{`${tile.width}\u00d7${tile.height}`}</span>
                  <span className="v-bento__label">{tile.label}</span>
                </>
              )
            : undefined
        }
      />
    </div>
  );
}
