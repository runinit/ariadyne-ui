import * as React from "react";
import { Button } from "@/registry/cojeev/ui/button";
import { OptionWheel, type OptionWheelItem } from "@/registry/cojeev/ui/option-wheel";

const ITEMS: OptionWheelItem[] = [
  { id: "begin", label: "Begin", description: "Every useful thing begins with a little room to explore." },
  { id: "gather", label: "Gather", description: "Bring the pieces together and find the next useful step." },
  { id: "remember", label: "Remember", description: "Keep the things that matter close enough to return to." },
  { id: "grow", label: "Grow", description: "Let a small idea become a dependable daily practice." },
  { id: "connect", label: "Connect", description: "Give related thoughts a place to meet." },
  { id: "return", label: "Return", description: "Pick up the thread exactly where you left it." },
];

export default function Specimen() {
  const [presentation, setPresentation] = React.useState<"arc" | "reel" | "compact">("arc");
  const [side, setSide] = React.useState<"left" | "right">("left");
  const [empty, setEmpty] = React.useState(false);
  const [selected, setSelected] = React.useState(0);

  return (
    <div style={{ display: "grid", gap: 12, width: "100%", minWidth: 0 }}>
      <div style={{ display: "flex", flexWrap: "wrap", gap: 8, justifyContent: "center" }}>
        <Button
          id="pres-arc"
          size="sm"
          variant={presentation === "arc" ? "default" : "outline"}
          onClick={() => setPresentation("arc")}
        >
          Arc
        </Button>
        <Button
          id="pres-reel"
          size="sm"
          variant={presentation === "reel" ? "default" : "outline"}
          onClick={() => setPresentation("reel")}
        >
          Reel
        </Button>
        <Button
          id="pres-compact"
          size="sm"
          variant={presentation === "compact" ? "default" : "outline"}
          onClick={() => setPresentation("compact")}
        >
          Compact
        </Button>
        <Button
          id="side-right"
          size="sm"
          variant={side === "right" ? "secondary" : "outline"}
          onClick={() => setSide((prev) => (prev === "right" ? "left" : "right"))}
        >
          Right side
        </Button>
        <Button
          id="toggle-empty"
          size="sm"
          variant={empty ? "secondary" : "outline"}
          onClick={() => setEmpty((prev) => !prev)}
        >
          Empty
        </Button>
      </div>
      <OptionWheel
        id="wheel"
        items={empty ? [] : ITEMS}
        presentation={presentation}
        side={side}
        selectedIndex={selected}
        onSelectionChange={setSelected}
      />
    </div>
  );
}
