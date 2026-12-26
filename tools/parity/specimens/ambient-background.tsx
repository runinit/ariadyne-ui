import * as React from "react";
import { AmbientBackground } from "@/registry/cojeev/ui/ambient-background";

export default function Specimen() {
  const [paused, setPaused] = React.useState(false);
  const panel = { minBlockSize: 196 };
  return (
    <div style={{ display: "grid", gap: 12, gridTemplateColumns: "minmax(0,1fr)" }}>
      <button id="ambient-pause" type="button" onClick={() => setPaused(!paused)}>
        {paused ? "Resume background" : "Pause background"}
      </button>
      <AmbientBackground style={panel} paused={paused}>Drift</AmbientBackground>
      <AmbientBackground style={panel} paused={paused} variant="orbit">Orbit</AmbientBackground>
      <AmbientBackground style={panel} paused={paused} variant="contour" />
    </div>
  );
}
