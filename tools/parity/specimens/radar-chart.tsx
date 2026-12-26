import * as React from "react";
import { ChartDatasetSelect } from "@/registry/cojeev/ui/chart";
import { RadarChart } from "@/registry/cojeev/ui/radar-chart";

const modes = ["Polygon", "Rounded", "Grid"].map(label => ({ value: label.toLowerCase(), label }));
const datasets = [
  { value: "current", label: "This week" },
  { value: "updated", label: "Next week" },
  { value: "zero", label: "All zero" },
  { value: "missing", label: "Missing observations" },
  { value: "empty", label: "Empty dataset" },
];
const source = [
  { label: "Focus", notes: 72, ideas: 56 },
  { label: "Learning", notes: 82, ideas: 64 },
  { label: "Making", notes: 60, ideas: 84 },
  { label: "Rest", notes: 58, ideas: 72 },
  { label: "Connection", notes: 76, ideas: 66 },
];

export default function Specimen() {
  const [geometry, setGeometry] = React.useState("polygon");
  const [mode, setMode] = React.useState("current");
  const data = mode === "empty" ? [] : source.map(({ label, notes, ideas }, i) => {
    const sample = (value: number) => {
      if (mode === "zero") return 0;
      if (mode === "missing" && i % 3 === 1) return null;
      if (mode === "updated") return Math.min(100, Math.round(value * (i % 2 ? 1.25 : 0.78)));
      return value;
    };
    return { label, notes: sample(notes), ideas: sample(ideas) };
  });
  return (
    <div className="v-chart-example" data-chart-mode={geometry}
      style={{ gap: 12, maxWidth: 760, maxHeight: 820, overflow: "auto", gridTemplateColumns: "minmax(0,1fr)" }}>
      <div className="v-chart-example__tools">
        <ChartDatasetSelect label="Chart mode" options={modes} value={geometry} onValueChange={setGeometry} />
        <ChartDatasetSelect options={datasets} value={mode} onValueChange={setMode} />
      </div>
      <RadarChart data={data} series={[
        { key: "notes", label: "This month", color: "pink" },
        { key: "ideas", label: "Last month", color: "olive" },
      ]} max={100} variant={geometry === "rounded" || geometry === "grid" ? geometry : "polygon"}
        appearance="analysis" caption="A little more balance"
        description="Five measures on a shared scale of one hundred. Inspect the table when an observation is missing." />
    </div>
  );
}
