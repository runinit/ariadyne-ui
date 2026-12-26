import * as React from "react";
import { Button } from "@/registry/cojeev/ui/button";
import { ParticleText } from "@/registry/cojeev/ui/particle-text";
import type { ReferenceTextSize } from "@/registry/cojeev/lib/reference-text-motion";

export default function Specimen() {
  const [paused, setPaused] = React.useState(false);
  const [replay, setReplay] = React.useState(0);
  const [fine, setFine] = React.useState(false);
  const [size, setSize] = React.useState<ReferenceTextSize>("default");

  const pauseLabel = paused ? "Resume motion" : "Pause motion";
  const density = fine ? 3 : 5;
  const particleSize = fine ? 1 : 1.7;

  return (
    <div style={{ width: "100%", display: "grid", gap: "16px", minWidth: 0 }}>
      <ParticleText
        id="pt-main"
        text="Made of ideas"
        density={density}
        particleSize={particleSize}
        size={size}
        paused={paused}
        replayKey={replay}
      />
      <div
        style={{
          display: "flex",
          gap: "8px",
          flexWrap: "wrap",
          alignItems: "center",
        }}
      >
        <Button
          id="pt-pause"
          size="sm"
          variant="outline"
          aria-pressed={paused}
          onClick={() => setPaused((p) => !p)}
        >
          {pauseLabel}
        </Button>
        <Button
          id="pt-replay"
          size="sm"
          variant="ghost"
          onClick={() => {
            setReplay((n) => n + 1);
            setPaused(false);
          }}
        >
          Replay
        </Button>
        <Button
          id="pt-density-default"
          size="sm"
          variant={!fine ? "secondary" : "ghost"}
          onClick={() => setFine(false)}
        >
          Default
        </Button>
        <Button
          id="pt-density-fine"
          size="sm"
          variant={fine ? "secondary" : "ghost"}
          onClick={() => setFine(true)}
        >
          Fine
        </Button>
        <Button
          id="pt-size-sm"
          size="sm"
          variant={size === "sm" ? "secondary" : "ghost"}
          onClick={() => setSize("sm")}
        >
          Sm
        </Button>
        <Button
          id="pt-size-default"
          size="sm"
          variant={size === "default" ? "secondary" : "ghost"}
          onClick={() => setSize("default")}
        >
          Md
        </Button>
        <Button
          id="pt-size-lg"
          size="sm"
          variant={size === "lg" ? "secondary" : "ghost"}
          onClick={() => setSize("lg")}
        >
          Lg
        </Button>
        <span style={{ fontSize: "13px", color: "var(--v-text-2)" }}>
          Move over the letters; particles return to their word.
        </span>
      </div>
      <ParticleText
        id="pt-still-sm"
        text="Still small fine"
        density={3}
        particleSize={1}
        size="sm"
        paused={true}
      />
    </div>
  );
}
