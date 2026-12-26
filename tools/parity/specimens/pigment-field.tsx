import * as React from "react";
import { PigmentField } from "@/registry/cojeev/ui/pigment-field";
import { Button } from "@/registry/cojeev/ui/button";
import { Card } from "@/registry/cojeev/ui/card";
import { ToggleGroup, ToggleGroupItem } from "@/registry/cojeev/ui/toggle-group";
import { Slider, SliderOutput } from "@/registry/cojeev/ui/slider";
import { Label } from "@/registry/cojeev/ui/label";
import { Meta, SectionTitle, BodySecondary } from "@/registry/cojeev/ui/typography";

export default function Specimen() {
  const [paused, setPaused] = React.useState(false);
  const [speed, setSpeed] = React.useState(1);
  const [tone, setTone] = React.useState<"balanced" | "warm" | "cool">("balanced");
  const [saved, setSaved] = React.useState(false);
  return (
    <div style={{ display: "grid", gap: 18, width: "100%", minWidth: 0 }}>
      <div style={{ position: "relative", isolation: "isolate", overflow: "hidden", minHeight: 320, borderRadius: "var(--r-card, 28px)", display: "grid", alignItems: "center", padding: "clamp(24px, 6vw, 52px)" }}>
        <PigmentField tone={tone} speed={speed} paused={paused} />
        <Card style={{ position: "relative", width: "100%", maxWidth: 420, display: "grid", gap: 16, background: "var(--card)" }}>
          <Meta>Room for a fresh thought</Meta>
          <SectionTitle as="h3" style={{ fontSize: "clamp(28px, 5vw, 44px)", margin: 0 }}>Let the idea take shape.</SectionTitle>
          <BodySecondary style={{ margin: 0, maxWidth: 320 }}>Soft color, an open page, and one thing worth beginning.</BodySecondary>
          <div><Button size="sm" onClick={() => setSaved(value => !value)}>{saved ? "Saved to your space" : "Keep this thought"}</Button></div>
          <Meta role="status" style={{ minHeight: 18 }}>{saved ? "Your thought is saved in this demo." : ""}</Meta>
        </Card>
      </div>
      <div style={{ display: "flex", flexWrap: "wrap", gap: 14, alignItems: "center" }}>
        <Button id="pigment-pause" size="sm" variant="secondary" aria-pressed={paused} onClick={() => setPaused(value => !value)}>{paused ? "Resume field" : "Pause field"}</Button>
        <div style={{ display: "flex", alignItems: "center", flexWrap: "wrap", gap: 8 }}><Label as="span" id="pigment-field-tone" size="sm">Tone</Label><ToggleGroup type="single" value={tone} aria-labelledby="pigment-field-tone" onValueChange={value => { if (value === "balanced" || value === "warm" || value === "cool") setTone(value); }}><ToggleGroupItem value="balanced">Balanced</ToggleGroupItem><ToggleGroupItem value="warm">Warm</ToggleGroupItem><ToggleGroupItem value="cool">Cool</ToggleGroupItem></ToggleGroup></div>
        <div style={{ display: "flex", alignItems: "center", gap: 12, minWidth: 200 }}><Label as="span" id="pigment-field-speed" size="sm">Pace</Label><Slider min={0} max={3} step={0.25} value={[speed]} onValueChange={value => setSpeed(value[0] ?? 0)} aria-labelledby="pigment-field-speed" style={{ width: 110 }} /><SliderOutput style={{ minWidth: "3ch" }}>{speed}×</SliderOutput></div>
      </div>
    </div>
  );
}
