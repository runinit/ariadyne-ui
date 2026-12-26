import { useState } from "react";
import { WordStream } from "@/registry/cojeev/ui/word-stream";
import type { ReferenceTextSize } from "@/registry/cojeev/lib/reference-text-motion";

const trigger = {
  minHeight: 40,
  padding: "6px 12px",
  border: "1px solid var(--v-border)",
  borderRadius: "var(--r-md)",
  background: "var(--v-surface)",
  color: "var(--v-text)",
  fontSize: 13,
  lineHeight: "18px",
  cursor: "pointer",
} as const;

export default function Specimen() {
  const [paused, setPaused] = useState(false);
  const [replay, setReplay] = useState(0);
  const [size, setSize] = useState<ReferenceTextSize>("default");
  const [alt, setAlt] = useState(false);

  return (
    <div style={{ display: "grid", gap: 12, width: "100%", minWidth: 0 }}>
      <WordStream
        id="stream-sm"
        text="Start small | Ship clean"
        size="sm"
        paused={paused}
        replayKey={replay}
      />
      <WordStream
        id="stream-main"
        text={
          alt
            ? "Quiet focus | Clear steps | Better craft"
            : "A little room | To think clearly"
        }
        size={size}
        paused={paused}
        replayKey={replay}
      />
      <div style={{ display: "flex", gap: 8, flexWrap: "wrap", alignItems: "center" }}>
        <button
          id="stream-pause"
          type="button"
          style={trigger}
          aria-pressed={paused}
          onClick={() => setPaused((p) => !p)}
        >
          {paused ? "Resume motion" : "Pause motion"}
        </button>
        <button
          id="stream-replay"
          type="button"
          style={trigger}
          onClick={() => {
            setReplay((n) => n + 1);
            setPaused(false);
          }}
        >
          Replay
        </button>
        <button
          id="stream-variant"
          type="button"
          style={trigger}
          aria-pressed={alt}
          onClick={() => setAlt((m) => !m)}
        >
          {alt ? "Default phrases" : "Alt phrases"}
        </button>
        <button
          id="stream-size-sm"
          type="button"
          style={trigger}
          aria-pressed={size === "sm"}
          onClick={() => setSize("sm")}
        >
          Sm
        </button>
        <button
          id="stream-size-default"
          type="button"
          style={trigger}
          aria-pressed={size === "default"}
          onClick={() => setSize("default")}
        >
          Default
        </button>
        <button
          id="stream-size-lg"
          type="button"
          style={trigger}
          aria-pressed={size === "lg"}
          onClick={() => setSize("lg")}
        >
          Lg
        </button>
      </div>
    </div>
  );
}
