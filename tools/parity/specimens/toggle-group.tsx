import * as React from "react";
import { ToggleGroup, ToggleGroupItem } from "@/registry/cojeev/ui/toggle-group";
import { Icon } from "@/registry/cojeev/ui/icon";

export default function Specimen() {
  const [tone, setTone] = React.useState("balanced");
  const [shape, setShape] = React.useState("daisy");
  const [formats, setFormats] = React.useState<string[]>(["bold"]);
  const [accent, setAccent] = React.useState("one");

  const stack = { display: "grid", gap: 16 } as const;
  const row = { display: "flex", flexWrap: "wrap", gap: 12, alignItems: "center" } as const;
  const meta = { fontSize: "var(--fs-meta)", color: "var(--v-text-2)" } as const;

  const bold = formats.includes("bold");
  const italic = formats.includes("italic");
  const underline = formats.includes("underline");

  return (
    <div style={stack}>
      <div style={row}>
        <ToggleGroup
          id="tone-group"
          type="single"
          value={tone}
          onValueChange={setTone}
          aria-label="Tone"
        >
          <ToggleGroupItem id="tone-balanced" value="balanced">Balanced</ToggleGroupItem>
          <ToggleGroupItem id="tone-warm" value="warm">Warm</ToggleGroupItem>
          <ToggleGroupItem id="tone-cool" value="cool" disabled>Cool</ToggleGroupItem>
        </ToggleGroup>
        <span id="tone-status" role="status" style={meta}>
          {`Tone: ${tone || "none"}`}
        </span>
      </div>
      <div style={row}>
        <ToggleGroup
          id="seg-group"
          className="v-seg"
          type="single"
          value={shape}
          onValueChange={(next) => {
            if (next) setShape(next);
          }}
          aria-label="Artwork shape"
        >
          <ToggleGroupItem id="shape-daisy" value="daisy">Daisy</ToggleGroupItem>
          <ToggleGroupItem id="shape-clover" value="clover">Clover</ToggleGroupItem>
          <ToggleGroupItem id="shape-seed" value="seed">Seed</ToggleGroupItem>
        </ToggleGroup>
        <span id="shape-status" role="status" style={meta}>
          {`Shape: ${shape}`}
        </span>
      </div>
      <div style={row}>
        <ToggleGroup
          id="fmt-group"
          type="multiple"
          value={formats}
          onValueChange={setFormats}
          aria-label="Text formatting"
        >
          <ToggleGroupItem id="fmt-bold" value="bold" aria-label="Bold">B</ToggleGroupItem>
          <ToggleGroupItem id="fmt-italic" value="italic" aria-label="Italic"><em>I</em></ToggleGroupItem>
          <ToggleGroupItem id="fmt-underline" value="underline" aria-label="Underline"><u>U</u></ToggleGroupItem>
        </ToggleGroup>
        <p
          id="fmt-preview"
          style={{
            margin: 0,
            fontSize: "var(--fs-small)",
            fontWeight: bold ? 700 : 400,
            fontStyle: italic ? "italic" : "normal",
            textDecoration: underline ? "underline" : "none",
          }}
        >
          Quiet notes stay readable.
        </p>
      </div>
      <div style={row}>
        <ToggleGroup
          id="variant-group"
          type="single"
          variant="pink"
          value={accent}
          onValueChange={setAccent}
          aria-label="Accent choices"
        >
          <ToggleGroupItem id="accent-one" value="one">Pink</ToggleGroupItem>
          <ToggleGroupItem id="accent-two" value="two" variant="circle" aria-label="Pin">
            <Icon name="pin" />
          </ToggleGroupItem>
          <ToggleGroupItem id="accent-three" value="three" disabled>Off</ToggleGroupItem>
        </ToggleGroup>
      </div>
    </div>
  );
}
