import * as React from "react";
import { Button } from "@/registry/cojeev/ui/button";
import { TextReveal, type TextRevealProps } from "@/registry/cojeev/ui/text-reveal";

const VARIANTS: Array<{ label: string; value: NonNullable<TextRevealProps["variant"]> }> = [
  { label: "Rise", value: "rise" },
  { label: "Fade", value: "fade" },
  { label: "Soften", value: "soften" },
  { label: "Fold", value: "fold" },
  { label: "Bloom", value: "bloom" },
  { label: "Scale", value: "scale" },
  { label: "Settle", value: "settle" },
];

const SPLITS: Array<{ label: string; value: NonNullable<TextRevealProps["split"]> }> = [
  { label: "Word", value: "word" },
  { label: "Grapheme", value: "grapheme" },
  { label: "Text", value: "text" },
  { label: "Line", value: "line" },
];

export default function Specimen() {
  const [replay, setReplay] = React.useState(0);
  const [variant, setVariant] = React.useState<NonNullable<TextRevealProps["variant"]>>("rise");
  const [split, setSplit] = React.useState<NonNullable<TextRevealProps["split"]>>("word");
  const [direction, setDirection] = React.useState<NonNullable<TextRevealProps["direction"]>>("up");

  return (
    <div style={{ display: "grid", gap: 14, width: "100%", minWidth: 0 }}>
      <TextReveal
        id="tr-hero"
        as="h2"
        text="Design that settles softly into view."
        replayKey={replay}
        variant={variant}
        split={split}
        direction={direction}
        style={{ fontSize: 28, lineHeight: 1.15, letterSpacing: "-0.02em", fontWeight: 600, margin: 0 }}
      />
      <TextReveal
        id="tr-grapheme"
        as="p"
        text={"Emoji stay intact: \u{1F469}\u{200D}\u{1F680} cafe\u{0301}"}
        replayKey={replay}
        variant="soften"
        split="grapheme"
        style={{ fontSize: 15, lineHeight: 1.4, margin: 0, color: "var(--v-text-2)" }}
      />
      <TextReveal
        id="tr-line"
        as="p"
        text="Measured browser rows wrap cleanly at narrow widths without shifting layout."
        replayKey={replay}
        variant="fold"
        split="line"
        style={{ fontSize: 15, lineHeight: 1.45, margin: 0, maxWidth: "32ch" }}
      />
      <div style={{ display: "flex", flexWrap: "wrap", gap: 6, alignItems: "center", minWidth: 0 }}>
        <Button
          id="tr-replay"
          size="sm"
          variant="outline"
          onClick={() => setReplay((n) => n + 1)}
        >
          Replay
        </Button>
        <Button
          id="tr-dir"
          size="sm"
          variant="ghost"
          aria-pressed={direction === "down"}
          onClick={() => setDirection((d) => (d === "up" ? "down" : "up"))}
        >
          {direction === "up" ? "Up" : "Down"}
        </Button>
      </div>
      <div style={{ display: "flex", flexWrap: "wrap", gap: 6, minWidth: 0 }}>
        {VARIANTS.map(({ label, value }) => (
          <Button
            key={label}
            id={`tr-variant-${value}`}
            size="sm"
            variant={variant === value ? "default" : "ghost"}
            aria-pressed={variant === value}
            onClick={() => setVariant(value)}
          >
            {label}
          </Button>
        ))}
      </div>
      <div style={{ display: "flex", flexWrap: "wrap", gap: 6, minWidth: 0 }}>
        {SPLITS.map(({ label, value }) => (
          <Button
            key={label}
            id={`tr-split-${value}`}
            size="sm"
            variant={split === value ? "default" : "outline"}
            aria-pressed={split === value}
            onClick={() => setSplit(value)}
          >
            {label}
          </Button>
        ))}
      </div>
    </div>
  );
}
