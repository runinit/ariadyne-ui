import * as React from "react";
import { Progress, ProgressIndicator } from "@/registry/cojeev/ui/progress";

export default function Specimen() {
  const [value, setValue] = React.useState<number | undefined>(38);
  const stack = { display: "grid", gap: 14, width: 300, marginBottom: 16 } as const;
  return (
    <>
      <div style={{ marginBottom: 12 }}>
        <button id="advance" onClick={() => setValue(78)}>Advance</button>
      </div>
      <div style={stack}>
        <Progress value={value} aria-label="Organic" />
        <Progress value={value} size="sm" variant="cream" aria-label="Small cream" />
        <Progress value={value} size="lg" style={{ "--c": "var(--v-pink)" } as React.CSSProperties} aria-label="Large" />
        <Progress value={value} appearance="line" style={{ "--c": "var(--v-blue)" } as React.CSSProperties} aria-label="Line" />
        <Progress value={value} appearance="segmented" segments={8} style={{ "--c": "var(--v-olive)" } as React.CSSProperties} aria-label="Segmented" />
        <Progress aria-label="Unavailable" />
        <Progress value={65} aria-label="Custom">
          <ProgressIndicator style={{ "--p": "65%", "--c": "var(--v-pink)" } as React.CSSProperties} />
        </Progress>
      </div>
      <div style={{ display: "flex", gap: 16, alignItems: "center", flexWrap: "wrap" }}>
        <Progress value={value} appearance="orbit" size="sm" aria-label="Orbit sm" />
        <Progress value={value} appearance="orbit" style={{ "--c": "var(--v-blue)" } as React.CSSProperties} aria-label="Orbit" />
        <Progress appearance="orbit" aria-label="Orbit unavailable" />
      </div>
    </>
  );
}
