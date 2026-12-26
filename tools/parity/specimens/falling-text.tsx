import { useState } from "react";
import { Button } from "@/registry/cojeev/ui/button";
import { FallingText } from "@/registry/cojeev/ui/falling-text";
import type { ReferenceTextSize } from "@/registry/cojeev/lib/reference-text-motion";

export default function Specimen() {
  const [paused, setPaused] = useState(false);
  const [replay, setReplay] = useState(0);
  const [size, setSize] = useState<ReferenceTextSize>("default");
  const [gentle, setGentle] = useState(false);

  return (
    <div style={{ display: "grid", gap: 12, width: "100%", minWidth: 0 }}>
      <FallingText
        id="ft-main"
        text="Let the rigid ways of working fall away."
        gravity={gentle ? 500 : 1200}
        size={size}
        paused={paused}
        replayKey={replay}
      />
      <div style={{ display: "flex", gap: 8, flexWrap: "wrap", alignItems: "center" }}>
        <Button
          id="ft-pause"
          size="sm"
          variant="outline"
          aria-pressed={paused}
          onClick={() => setPaused((p) => !p)}
        >
          {paused ? "Resume motion" : "Pause motion"}
        </Button>
        <Button
          id="ft-replay"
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
          id="ft-size-sm"
          size="sm"
          variant={size === "sm" ? "secondary" : "outline"}
          onClick={() => setSize("sm")}
        >
          Small
        </Button>
        <Button
          id="ft-size-default"
          size="sm"
          variant={size === "default" ? "secondary" : "outline"}
          onClick={() => setSize("default")}
        >
          Default
        </Button>
        <Button
          id="ft-size-lg"
          size="sm"
          variant={size === "lg" ? "secondary" : "outline"}
          onClick={() => setSize("lg")}
        >
          Large
        </Button>
        <Button
          id="ft-gravity"
          size="sm"
          variant="secondary"
          aria-pressed={gentle}
          onClick={() => setGentle((g) => !g)}
        >
          {gentle ? "Gentle" : "Default"}
        </Button>
      </div>
      <FallingText
        id="ft-small"
        text="Small calm words settle cleanly."
        gravity={500}
        size="sm"
        paused={true}
      />
    </div>
  );
}
