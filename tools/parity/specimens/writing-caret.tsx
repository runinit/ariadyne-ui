import { useState } from "react";
import { WritingCaret } from "@/registry/cojeev/ui/writing-caret";

export default function Specimen() {
  const [active, setActive] = useState(false);
  const [replayKey, setReplay] = useState(0);
  const cue = { active, replayKey };
  return (
    <div style={{ display: "grid", gap: 16, minWidth: 0, overflowWrap: "anywhere" }}>
      <p style={{ margin: 0, fontSize: 28 }}>
        A thoughtful beginning<WritingCaret id="cue" {...cue} style={{ marginInlineStart: ".14em" }} />
      </p>
      <div style={{ display: "flex", gap: 12, flexWrap: "wrap" }}>
        <button id="replay" style={{ minHeight: 44 }} onClick={() => { setActive(true); setReplay(n => n + 1); }}>Replay caret</button>
        <button id="stop" style={{ minHeight: 44 }} aria-pressed={!active} onClick={() => setActive(false)}>Keep it still</button>
      </div>
      <div>Short cue<WritingCaret id="short" {...cue} blinkCount={2} duration={320} /></div>
      <div>Zero cycles<WritingCaret active blinkCount={0} /></div>
      <div>Fixed opacity<WritingCaret active opacity={0.35} /></div>
      <div>Styled mark<WritingCaret active style={{ opacity: 0.6, width: ".4em" }} /></div>
      <div data-flow="off">Local motion off<WritingCaret id="local" {...cue} /></div>
    </div>
  );
}
