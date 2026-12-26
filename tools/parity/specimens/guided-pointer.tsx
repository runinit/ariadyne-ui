import * as React from "react";
import { Button } from "@/registry/cojeev/ui/button";
import { GuidedPointer, type GuidedPointerPoint } from "@/registry/cojeev/ui/guided-pointer";

const storyPoints: readonly GuidedPointerPoint[] = [{ id: "notice", x: .16, y: .19 }, { id: "choose", x: .79, y: .5, click: true }, { id: "hold", x: .45, y: .82, pressed: true }];
const storyLabels = ["Notice an idea", "Choose a direction", "Stay with it"];
export default function Specimen() {
  const [step, setStep] = React.useState(0);
  const [glyph, setGlyph] = React.useState<"arrow" | "hand">("arrow");
  const [replay, setReplay] = React.useState(0);
  const card: React.CSSProperties = { position: "absolute", padding: "12px 16px", borderRadius: 19, background: "var(--v-canvas)", maxWidth: "70%", fontSize: 14, overflowWrap: "anywhere" };
  return <div style={{ display: "grid", gap: 16, width: "100%", minWidth: 0 }}>
    <div style={{ position: "relative", height: 320, borderRadius: 28, background: "var(--v-beige)", overflow: "hidden" }}>
      <div style={{ ...card, top: 22, left: 20 }}>Notice an idea<small className="v-quiet" style={{ display: "block", color: "var(--v-text-2)" }}>Make a little room.</small></div>
      <div style={{ ...card, top: 123, right: 24, background: "var(--v-pink)", color: "var(--v-on-accent)" }}>Choose a direction<small style={{ display: "block" }}>One useful next step.</small></div>
      <div style={{ ...card, bottom: 24, left: "28%" }}>Stay with it<small className="v-quiet" style={{ display: "block", color: "var(--v-text-2)" }}>A moment to consider.</small></div>
      <GuidedPointer points={storyPoints} activeId={storyPoints[step].id} glyph={glyph} replayKey={replay} />
    </div>
    <div style={{ display: "flex", gap: 12, flexWrap: "wrap" }}>
      <Button id="previous" variant="secondary" disabled={step === 0} onClick={() => setStep(value => value - 1)}>Previous</Button>
      <Button id="next" disabled={step === storyPoints.length - 1} onClick={() => setStep(value => value + 1)}>Next moment</Button>
      <Button id="replay" variant="secondary" onClick={() => setReplay(value => value + 1)}>Replay cue</Button></div>
    <div style={{ display: "flex", gap: 12, flexWrap: "wrap" }} role="group" aria-label="Pointer appearance">
      <Button id="arrow" variant="secondary" aria-pressed={glyph === "arrow"} onClick={() => setGlyph("arrow")}>Arrow</Button>
      <Button id="hand" variant="secondary" aria-pressed={glyph === "hand"} onClick={() => setGlyph("hand")}>Hand</Button></div>
    <p role="status" className="v-quiet" style={{ margin: 0, fontSize: 14, lineHeight: "20px", color: "var(--v-text-2)" }}>{storyLabels[step]} · moment {step + 1} of {storyPoints.length}</p>
    <p className="v-quiet" style={{ margin: 0, fontSize: 14, lineHeight: "20px", color: "var(--v-text-2)" }}>An illustrated pointer; the story cards are a preview.</p>
  </div>;
}
