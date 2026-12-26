import * as React from "react";
import { Button } from "@/registry/cojeev/ui/button";
import { TextRibbon, type TextRibbonDirection } from "@/registry/cojeev/ui/text-ribbon";

export default function Specimen() {
  const [paused, setPaused] = React.useState(true);
  const [direction, setDirection] = React.useState<TextRibbonDirection>("forward");
  return (
    <div style={{ display: "grid", gap: 12, width: "100%", maxWidth: 760, minWidth: 0 }}>
      <Button id="ribbon-toggle" style={{ justifySelf: "start" }} size="sm" variant="outline"
        onClick={() => setPaused(!paused)}>{paused ? "Play ribbons" : "Pause ribbons"}</Button>
      <div style={{ display: "grid", gridTemplateColumns: "repeat(2,minmax(0,1fr))", gap: 12, alignItems: "center" }}>
        <TextRibbon id="ribbon-wave" text="A little room for wonder" tone="pink" auto paused={paused}
          draggable direction={direction} onDirectionChange={setDirection} />
        <TextRibbon text="Slow turn" shape="loop" tone="olive" auto paused={paused} hoverBehavior="slow" fontSize={56} />
        <TextRibbon text="Over the hill" shape="arch" curvature={0.65} tone="blue" auto paused={paused} hoverBehavior="quicken" />
        <TextRibbon id="ribbon-line" text="Left and right" shape="line" guide={false} draggable separator=" / " fontSize={24} />
        <TextRibbon text="Round" shape="circle" tone="yellow" auto paused={paused} hoverBehavior="none" direction="backward" />
        <TextRibbon text="Cross paths" shape="figure-eight" />
      </div>
    </div>
  );
}
