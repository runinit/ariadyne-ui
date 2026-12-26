import * as React from "react";
import { Button } from "@/registry/cojeev/ui/button";
import { SemanticBloom, type SemanticBloomControls, type SemanticBloomProps } from "@/registry/cojeev/ui/semantic-bloom";

export default function Specimen() {
  const [paused, setPaused] = React.useState(true);
  const [tone, setTone] = React.useState<SemanticBloomProps["tone"]>("signature");
  const [large, setLarge] = React.useState(false);
  const controls = React.useRef<SemanticBloomControls>(null);
  const row = { display: "flex", flexWrap: "wrap", gap: 8 } as const;
  return (
    <div style={{ width: "100%", minWidth: 0, display: "grid", gap: 16 }}>
      <SemanticBloom id="bloom-main" text="In  bloom" tone={tone} paused={paused}
        controlsRef={controls} size={large ? 1.6 : 1} />
      <div style={row}>
        {(["signature", "memory", "together", "ink"] as const).map((palette) => (
          <Button key={palette} id={`bloom-${palette}`} size="sm" variant="ghost"
            aria-pressed={tone === palette} onClick={() => setTone(palette)}>
            {palette[0].toUpperCase() + palette.slice(1)}
          </Button>
        ))}
        <Button id="bloom-large" size="sm" variant="ghost" aria-pressed={large}
          onClick={() => setLarge(!large)}>Large</Button>
      </div>
      <div style={row}>
        <Button id="bloom-play" size="sm" variant="outline" onClick={() => setPaused(!paused)}>
          {paused ? "Play" : "Pause"}
        </Button>
        <Button id="bloom-gather" size="sm" variant="outline" onClick={() => controls.current?.gather()}>Gather</Button>
        <Button id="bloom-scatter" size="sm" variant="outline" onClick={() => controls.current?.scatter()}>Scatter</Button>
        <Button id="bloom-reset" size="sm" variant="outline" onClick={() => controls.current?.reset()}>Reset</Button>
      </div>
    </div>
  );
}
