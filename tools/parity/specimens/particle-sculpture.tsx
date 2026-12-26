import * as React from "react";
import { ParticleSculpture } from "@/registry/cojeev/ui/particle-sculpture";
import type { GlyphForm, GlyphTone } from "@/registry/cojeev/ui/glyph-sculpture";
import { SculptureOrbit } from "@/registry/cojeev/ui/sculpture-orbit";

export default function Specimen() {
  const [form, setForm] = React.useState<GlyphForm>("bloom");
  const [tone, setTone] = React.useState<GlyphTone>("moss");
  const [paused, setPaused] = React.useState(false);
  const [pulse, setPulse] = React.useState(0);
  const [invalid, setInvalid] = React.useState(false);
  const label = { display: "grid", minWidth: 0 };
  const select = { minWidth: 0, height: 44 };
  return (
    <div style={{ display: "grid", gap: 12, width: "100%", minWidth: 0, gridTemplateColumns: "minmax(0,1fr)" }}>
      <SculptureOrbit label="Material sculpture">
        {view => <ParticleSculpture style={{ height: 240 }} form={form} tone={tone} pulse={pulse}
          geometry={invalid ? { positions: [1, 2, NaN] } : undefined}
          turn={view.turn} pitch={view.pitch} zoom={view.zoom} paused={paused || view.interacting} />}
      </SculptureOrbit>
      <div style={{ display: "grid", gridTemplateColumns: "repeat(2,minmax(0,1fr))", gap: 8 }}>
        <label style={label}>Form<select id="particle-form" style={select} value={form} onChange={e => setForm(e.target.value as GlyphForm)}>
          <option value="bloom">Bloom</option><option value="seed">Seed</option><option value="pebble">Pebble</option>
        </select></label>
        <label style={label}>Tone<select id="particle-tone" style={select} value={tone} onChange={e => setTone(e.target.value as GlyphTone)}>
          <option value="sky">Sky</option><option value="rose">Rose</option><option value="moss">Moss</option><option value="ink">Ink</option>
        </select></label>
      </div>
      <div style={{ display: "flex", flexWrap: "wrap", gap: 12 }}>
        <button type="button" id="particle-pause" style={{ minHeight: 44 }} aria-pressed={paused} onClick={() => setPaused(p => !p)}>{paused ? "Resume" : "Pause"}</button>
        <button type="button" id="particle-scatter" style={{ minHeight: 44 }} onClick={() => setPulse(p => p + 1)}>Scatter</button>
        <button type="button" id="particle-invalid" style={{ minHeight: 44 }} aria-pressed={invalid} onClick={() => setInvalid(v => !v)}>Invalid geometry</button>
      </div>
    </div>
  );
}
