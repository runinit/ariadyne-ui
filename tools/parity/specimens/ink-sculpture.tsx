import * as React from "react";
import { InkSculpture, type InkTreatment } from "@/registry/cojeev/ui/ink-sculpture";
import type { GlyphForm, GlyphTone } from "@/registry/cojeev/ui/glyph-sculpture";
import { SculptureOrbit } from "@/registry/cojeev/ui/sculpture-orbit";

const label = { display: "grid", gap: 4, minWidth: 0 };
const control: React.CSSProperties = { width: "100%", minWidth: 0, minHeight: 44, overflowWrap: "anywhere" };
const toggleStyle = (active: boolean) => active ? { ...control, background: "var(--v-beige)", color: "var(--v-text)" } : control;

export default function Specimen() {
  const [form, setForm] = React.useState<GlyphForm>("bloom");
  const [tone, setTone] = React.useState<GlyphTone>("ink");
  const [treatment, setTreatment] = React.useState<InkTreatment>("hatch");
  const [paused, setPaused] = React.useState(true);
  const [invalid, setInvalid] = React.useState(false);
  return (
    <div style={{ display: "grid", gap: 12, width: "100%", minWidth: 0, gridTemplateColumns: "minmax(0,1fr)" }}>
      <SculptureOrbit label="Print sculpture">
        {({ turn, pitch, zoom, interacting }) => (
          <InkSculpture style={{ height: 220 }} form={form} tone={tone} treatment={treatment}
            geometry={invalid ? { positions: [] } : undefined} turn={turn} pitch={pitch} zoom={zoom}
            paused={paused || interacting} />
        )}
      </SculptureOrbit>
      <div style={{ display: "grid", gridTemplateColumns: "repeat(3,minmax(0,1fr))", gap: 8 }}>
        <label style={label}>Form<select style={control} id="ink-form" value={form} onChange={e => setForm(e.target.value as GlyphForm)}>
          <option value="bloom">Bloom</option>
          <option value="seed">Seed</option>
          <option value="pebble">Pebble</option>
        </select></label>
        <label style={label}>Tone<select style={control} id="ink-tone" value={tone} onChange={e => setTone(e.target.value as GlyphTone)}>
          <option value="ink">Ink</option>
          <option value="rose">Rose</option>
          <option value="moss">Moss</option>
          <option value="sky">Sky</option>
        </select></label>
        <label style={label}>Treatment<select style={control} id="ink-treatment" value={treatment} onChange={e => setTreatment(e.target.value as InkTreatment)}>
          <option value="hatch">Hatch</option>
          <option value="crosshatch">Crosshatch</option>
          <option value="contour">Contour</option>
        </select></label>
        <button style={control} id="ink-pause" aria-pressed={paused} onClick={() => setPaused(!paused)}>{paused ? "Resume" : "Pause"}</button>
        <button style={toggleStyle(invalid)} id="ink-invalid" aria-pressed={invalid} onClick={() => setInvalid(!invalid)}>Invalid geometry</button>
      </div>
    </div>
  );
}
