import * as React from "react";
import { Button } from "@/registry/cojeev/ui/button";
import { Swapy, type SwapyItem } from "@/registry/cojeev/ui/swapy";

const INITIAL = ["collect", "connect", "continue"];

const ITEMS: SwapyItem[] = [
  { id: "collect", label: "Collect", content: "Gather notes and fragments." },
  { id: "connect", label: "Connect", content: "Group related ideas together." },
  { id: "continue", label: "Continue", content: "Build on what matters next." },
];

export default function Specimen() {
  const [order, setOrder] = React.useState<string[]>(INITIAL);
  const [variant, setVariant] = React.useState<"grid" | "list">("grid");
  const [disabled, setDisabled] = React.useState(false);
  const [empty, setEmpty] = React.useState(false);

  return (
    <div style={{ display: "grid", gap: 16, width: "100%" }}>
      <div style={{ display: "flex", flexWrap: "wrap", gap: 8 }}>
        <Button id="mode-grid" size="sm" variant="secondary" onClick={() => setVariant("grid")}>
          Grid
        </Button>
        <Button id="mode-list" size="sm" variant="secondary" onClick={() => setVariant("list")}>
          List
        </Button>
        <Button id="toggle-disabled" size="sm" variant="secondary" onClick={() => setDisabled((v) => !v)}>
          {disabled ? "Enable" : "Disable"}
        </Button>
        <Button id="toggle-empty" size="sm" variant="secondary" onClick={() => setEmpty((v) => !v)}>
          {empty ? "Show cards" : "Empty"}
        </Button>
        <Button id="restore-order" size="sm" variant="secondary" onClick={() => setOrder(INITIAL)}>
          Restore
        </Button>
      </div>
      <Swapy
        id="swapy-main"
        items={empty ? [] : ITEMS}
        order={order}
        onOrderChange={setOrder}
        variant={variant}
        disabled={disabled}
      />
    </div>
  );
}
