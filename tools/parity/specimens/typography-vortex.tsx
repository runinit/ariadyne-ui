import * as React from "react";
import { Button } from "@/registry/cojeev/ui/button";
import { TypographyVortex } from "@/registry/cojeev/ui/typography-vortex";
import type { ReferenceTextSize } from "@/registry/cojeev/lib/reference-text-motion";

export default function Specimen() {
  const [paused, setPaused] = React.useState(false);
  const [replay, setReplay] = React.useState(0);
  const [pulse, setPulse] = React.useState(0);
  const [focused, setFocused] = React.useState(false);
  const [size, setSize] = React.useState<ReferenceTextSize>("default");

  const ringCount = focused ? 4 : 8;
  const toggleVariant = (active: boolean) => (active ? "accent" : "outline");

  return (
    <div style={{ width: "100%", maxWidth: 960, display: "grid", gap: 16, minWidth: 0 }}>
      <div style={{ display: "flex", gap: 8, flexWrap: "wrap", alignItems: "center" }}>
        <Button
          id="vortex-pause"
          size="sm"
          variant="outline"
          aria-pressed={paused}
          onClick={() => setPaused((p) => !p)}
        >
          {paused ? "Resume motion" : "Pause motion"}
        </Button>
        <Button
          id="vortex-pulse"
          size="sm"
          variant="secondary"
          onClick={() => setPulse((n) => n + 1)}
        >
          Gather rings
        </Button>
        <Button
          id="vortex-replay"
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
          id="vortex-rings-orbit"
          size="sm"
          variant={toggleVariant(!focused)}
          onClick={() => setFocused(false)}
        >
          Orbit
        </Button>
        <Button
          id="vortex-rings-focused"
          size="sm"
          variant={toggleVariant(focused)}
          onClick={() => setFocused(true)}
        >
          Focused
        </Button>
        <Button
          id="vortex-size-sm"
          size="sm"
          variant={toggleVariant(size === "sm")}
          onClick={() => setSize("sm")}
        >
          Sm
        </Button>
        <Button
          id="vortex-size-default"
          size="sm"
          variant={toggleVariant(size === "default")}
          onClick={() => setSize("default")}
        >
          Default
        </Button>
        <Button
          id="vortex-size-lg"
          size="sm"
          variant={toggleVariant(size === "lg")}
          onClick={() => setSize("lg")}
        >
          Lg
        </Button>
      </div>
      <div
        style={{
          display: "grid",
          gridTemplateColumns: "repeat(auto-fit,minmax(280px,1fr))",
          gap: 16,
          minWidth: 0,
        }}
      >
        <TypographyVortex
          key={replay}
          id="vortex-main"
          text="Ideas find their orbit"
          rings={ringCount}
          size={size}
          paused={paused}
          pulse={pulse}
        />
        <TypographyVortex
          id="vortex-focused"
          text="Focused orbit"
          rings={4}
          size="sm"
          paused={true}
        />
      </div>
    </div>
  );
}
