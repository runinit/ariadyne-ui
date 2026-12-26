import { useState } from "react";
import { ArticleHeadings } from "@/registry/cojeev/ui/article-headings";

export default function Specimen() {
  const [paused, setPaused] = useState(false);
  const [replay, setReplay] = useState(0);
  const [completed, setCompleted] = useState(0);
  return (
    <div style={{ display: "grid", gap: 12, width: "100%", minWidth: 0 }}>
      <ArticleHeadings
        id="headings-main"
        items={[
          { id: "context", title: "Ideas worth keeping", meta: "Product notes · 6 min read", href: "#context" },
          { id: "finish", title: "Small promises" },
        ]}
        paused={paused}
        replayKey={replay}
        onDecodeComplete={() => setCompleted(n => n + 1)}
      />
      <div style={{ display: "flex", gap: 16, flexWrap: "wrap" }}>
        <button id="headings-pause" type="button" aria-pressed={paused} onClick={() => setPaused(p => !p)}>
          {paused ? "Allow motion" : "Keep headings still"}
        </button>
        <button id="headings-replay" type="button" data-completions={completed}
          onClick={() => { setPaused(false); setReplay(n => n + 1); }}>Replay decode</button>
      </div>
      <ArticleHeadings label="Notebook" headingLevel={3} size="sm" paused
        items={[{ id: "space", title: "A 👩‍🚀 idea" }]} />
      <ArticleHeadings label="Features" headingLevel={4} size="lg"
        duration={1200} stagger={220} scrambleLength={7} tailChance={0.06}
        paused={paused} replayKey={replay} items={[{ id: "open", title: "Open skies" }]} />
    </div>
  );
}
