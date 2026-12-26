import * as React from "react";
import { Button } from "@/registry/cojeev/ui/button";
import { WordRelay } from "@/registry/cojeev/ui/word-relay";

const PHRASES = ["calm", "clear", "thoughtful"] as const;
const MULTI_WORDS = ["quiet notes", "warm paper"] as const;

export default function Specimen() {
  const [index, setIndex] = React.useState(0);
  const [paused, setPaused] = React.useState(false);
  const [split, setSplit] = React.useState<"phrase" | "word" | "grapheme">("phrase");

  return (
    <div style={{ display: "grid", gap: 16, width: "100%", minWidth: 0 }}>
      <div
        style={{
          fontSize: 28,
          fontWeight: 700,
          lineHeight: 1.35,
          color: "var(--v-ink)",
          overflowWrap: "anywhere",
        }}
      >
        {"Build "}
        <WordRelay
          id="wr-main"
          words={PHRASES}
          index={index}
          paused={paused}
          split={split}
          staggerFrom="first"
          direction="up"
          tone="pink"
          onIndexChange={setIndex}
        />
        {" tools."}
      </div>
      <div style={{ display: "flex", flexWrap: "wrap", gap: 8, alignItems: "center", minWidth: 0 }}>
        <Button
          id="wr-prev"
          size="sm"
          variant="outline"
          onClick={() => setIndex((i) => (i + PHRASES.length - 1) % PHRASES.length)}
        >
          Previous
        </Button>
        <Button
          id="wr-next"
          size="sm"
          variant="outline"
          onClick={() => setIndex((i) => (i + 1) % PHRASES.length)}
        >
          Next
        </Button>
        <Button
          id="wr-pause"
          size="sm"
          variant="outline"
          aria-pressed={paused}
          onClick={() => setPaused((p) => !p)}
        >
          {paused ? "Resume" : "Pause"}
        </Button>
        <Button
          id="wr-split-phrase"
          size="sm"
          variant="ghost"
          aria-pressed={split === "phrase"}
          onClick={() => setSplit("phrase")}
        >
          Phrase
        </Button>
        <Button
          id="wr-split-word"
          size="sm"
          variant="ghost"
          aria-pressed={split === "word"}
          onClick={() => setSplit("word")}
        >
          Word
        </Button>
        <Button
          id="wr-split-grapheme"
          size="sm"
          variant="ghost"
          aria-pressed={split === "grapheme"}
          onClick={() => setSplit("grapheme")}
        >
          Grapheme
        </Button>
      </div>
      <div
        style={{
          display: "flex",
          flexWrap: "wrap",
          gap: 10,
          alignItems: "center",
          fontSize: 18,
          fontWeight: 600,
          minWidth: 0,
        }}
      >
        <WordRelay id="wr-tone-pink" words={PHRASES} index={index} tone="pink" paused={true} />
        <WordRelay id="wr-tone-olive" words={PHRASES} index={index} tone="olive" paused={true} />
        <WordRelay id="wr-tone-blue" words={PHRASES} index={index} tone="blue" paused={true} />
        <WordRelay id="wr-tone-yellow" words={PHRASES} index={index} tone="yellow" paused={true} />
        <WordRelay id="wr-tone-inherit" words={PHRASES} index={index} tone="inherit" paused={true} />
      </div>
      <div
        style={{
          display: "flex",
          flexWrap: "wrap",
          gap: 12,
          alignItems: "center",
          fontSize: 16,
          minWidth: 0,
        }}
      >
        <WordRelay
          id="wr-word-sample"
          words={MULTI_WORDS}
          index={0}
          split="word"
          staggerFrom="center"
          tone="blue"
          paused={true}
        />
        <WordRelay
          id="wr-grapheme-sample"
          words={MULTI_WORDS}
          index={1}
          split="grapheme"
          staggerFrom="edges"
          tone="olive"
          paused={true}
        />
      </div>
    </div>
  );
}
