import * as React from "react";
import { Disk, Icon, IconButton, loadLucideIcons } from "@/registry/cojeev/ui/icon";

// Ours are always there.
await loadLucideIcons();

const faces = ["camera", "heart", "arrow-right", "check", "menu", "a-arrow-down", "file-text", "chart-pie"];
const tones = ["current", "pink", "blue", "olive", "yellow"] as const;
const moving = ["search", "bell", "download", "trash", "settings", "plus", "heart", "clock", "rocket", "gem", "mic", "leaf", "message-square", "wifi", "move-left", "axe"];

export default function Specimen() {
  const [drawing, setDrawing] = React.useState(false);
  const [playing, setPlaying] = React.useState(false);
  const row = { display: "flex", flexWrap: "wrap", gap: 12, alignItems: "center", marginBottom: 16 } as const;
  return (
    <>
      <div style={row}>
        <Icon name="search" size="sm" />
        <Icon name="search" />
        <Icon name="search" size="lg" />
        <Icon name="search" size="lg" strokeWidth={3} style={{ color: "var(--v-brand)" }} />
      </div>
      {(["outline", "duotone", "organic"] as const).map((treatment) => (
        <div key={treatment} style={row}>
          {faces.map((name, i) => <Icon key={name} name={name} treatment={treatment} tone={tones[i % 5]} size="lg" />)}
        </div>
      ))}
      <div style={row}>
        <Disk><Icon name="leaf" /></Disk>
        <Disk variant="pink" size="sm"><Icon name="leaf" /></Disk>
        <Disk variant="yellow" size="lg"><Icon name="leaf" /></Disk>
        <Disk variant="olive"><Icon name="leaf" /></Disk>
        <Disk variant="blue"><Icon name="leaf" /></Disk>
        <Disk variant="ink"><Icon name="leaf" /></Disk>
        <Disk variant="cream"><Icon name="leaf" /></Disk>
        <Disk variant="beige"><Icon name="leaf" /></Disk>
      </div>
      <div style={row}>
        <IconButton id="plain" aria-label="Add"><Icon name="plus" /></IconButton>
        <IconButton variant="dashed" aria-label="Add"><Icon name="plus" /></IconButton>
        <IconButton variant="ink" size="sm" aria-label="Add"><Icon name="plus" /></IconButton>
        <IconButton id="pink" variant="pink" size="lg" aria-label="Add"><Icon name="download" /></IconButton>
        <IconButton variant="beige" size="xl" aria-label="Add"><Icon name="plus" /></IconButton>
        <IconButton variant="cream" aria-label="Add"><Icon name="plus" /></IconButton>
        <IconButton disabled aria-label="Add"><Icon name="plus" /></IconButton>
      </div>
      <div style={row}>
        {moving.map((name) => <button key={name} data-moves=""><Icon name={name} size="lg" /></button>)}
        <button data-moves=""><Icon name="download" treatment="organic" size="lg" /></button>
        <button data-moves="" disabled><Icon name="bell" /></button>
        <button data-moves=""><Icon name="bell" feedback={false} /></button>
        <button data-moves=""><Icon name="bell" feedbackDuration={0.3} feedbackEase="linear" /></button>
      </div>
      <div style={row}>
        <button id="draw" onClick={() => setDrawing(!drawing)}><Icon name="camera" size="lg" draw={drawing} /></button>
        <IconButton id="swap" aria-label="Play" onClick={() => setPlaying(!playing)}><Icon name={playing ? "pause" : "play"} /></IconButton>
      </div>
    </>
  );
}
