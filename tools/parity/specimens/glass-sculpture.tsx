import * as React from "react";
import { GlassSculpture, type SculptureStudio } from "@/registry/cojeev/ui/glass-sculpture";
import type { GlyphForm, GlyphTone } from "@/registry/cojeev/ui/glyph-sculpture";
import { SculptureOrbit } from "@/registry/cojeev/ui/sculpture-orbit";

export default function Specimen() {
  const [form, setForm] = React.useState<GlyphForm>("bloom");
  const [tone, setTone] = React.useState<GlyphTone>("sky");
  const [studio, setStudio] = React.useState<SculptureStudio>("ribbons");
  const [paused, setPaused] = React.useState(false);
  const [invalid, setInvalid] = React.useState(false);
  const label = { display: "grid", minWidth: 0 };
  const select = { minWidth: 0, height: 44 };
  return (
    <div style={{ display: "grid", gap: 12, width: "100%", minWidth: 0, gridTemplateColumns: "minmax(0,1fr)" }}>
      <SculptureOrbit label="Material sculpture">
        {view => <GlassSculpture style={{ height: 240 }} form={form} tone={tone} studio={studio}
          geometry={invalid ? { positions: [1, 2, NaN] } : undefined}
          turn={view.turn} pitch={view.pitch} zoom={view.zoom} paused={paused || view.interacting} />}
      </SculptureOrbit>
      <div style={{ display: "grid", gridTemplateColumns: "repeat(3,minmax(0,1fr))", gap: 8 }}>
        <label style={label}>Form<select style={select} value={form} onChange={e => setForm(e.target.value as GlyphForm)}>
          <option value="bloom">Bloom</option><option value="seed">Seed</option><option value="pebble">Pebble</option>
        </select></label>
        <label style={label}>Tone<select style={select} value={tone} onChange={e => setTone(e.target.value as GlyphTone)}>
          <option value="sky">Sky</option><option value="rose">Rose</option><option value="moss">Moss</option><option value="ink">Ink</option>
        </select></label>
        <label style={label}>Studio<select id="glass-studio" style={select} value={studio} onChange={e => setStudio(e.target.value as SculptureStudio)}>
          <option value="ribbons">Ribbons</option><option value="petals">Petals</option><option value="tiles">Tiles</option>
        </select></label>
      </div>
      <div style={{ display: "flex", flexWrap: "wrap", gap: 12 }}>
        <button type="button" style={{ minHeight: 44 }} aria-pressed={paused} onClick={() => setPaused(p => !p)}>{paused ? "Resume" : "Pause"}</button>
        <button type="button" id="glass-invalid" style={{ minHeight: 44 }} aria-pressed={invalid} onClick={() => setInvalid(v => !v)}>Invalid geometry</button>
      </div>
    </div>
  );
}
