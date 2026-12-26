import * as React from "react";
import { Button } from "@/registry/cojeev/ui/button";
import {
  ChartDatasetSelect,
  type ChartPoint,
  type ChartSeries,
} from "@/registry/cojeev/ui/chart";
import { LineChart } from "@/registry/cojeev/ui/line-chart";

type Dataset = "current" | "updated" | "zero" | "missing" | "empty";
type Variant = "linear" | "smooth" | "step";

const WEEK: [string, number, number][] = [
  ["Mon", 18, 10],
  ["Tue", 26, 14],
  ["Wed", 22, 18],
  ["Thu", 38, 16],
  ["Fri", 32, 24],
  ["Sat", 46, 28],
  ["Sun", 42, 22],
];

const SERIES: ChartSeries[] = [
  { key: "notes", label: "Notes", color: "pink" },
  { key: "ideas", label: "Ideas", color: "blue" },
];

const OPTIONS = [
  { value: "current", label: "This week" },
  { value: "updated", label: "Next week" },
  { value: "zero", label: "All zero" },
  { value: "missing", label: "Missing observations" },
  { value: "empty", label: "Empty dataset" },
];

const VARIANTS: [Variant, string][] = [
  ["linear", "Linear"],
  ["smooth", "Smooth"],
  ["step", "Step"],
];

function samplePoints(mode: Dataset): ChartPoint[] {
  if (mode === "empty") return [];
  return WEEK.map(([label, notes, ideas], index) => {
    const mapValue = (value: number) => {
      if (mode === "zero") return 0;
      if (mode === "missing" && index % 3 === 1) return null;
      if (mode === "updated") return Math.round(value * (index % 2 === 1 ? 1.25 : 0.78));
      return value;
    };
    return { label, notes: mapValue(notes), ideas: mapValue(ideas) };
  });
}

function statusText(mode: Dataset): string {
  switch (mode) {
    case "updated":
      return "Next week loaded";
    case "empty":
      return "No data loaded";
    case "missing":
      return "Missing observations loaded";
    case "zero":
      return "Zero values loaded";
    default:
      return "Sample data loaded";
  }
}

export default function Specimen() {
  const [mode, setMode] = React.useState<Dataset>("current");
  const [variant, setVariant] = React.useState<Variant>("linear");

  const data = samplePoints(mode);
  const latest = data.at(-1);
  const summaryLabel = latest ? `Notes on ${latest.label}` : "Latest observation";
  const summaryValue = typeof latest?.notes === "number" ? String(latest.notes) : "—";
  const status = statusText(mode);

  return (
    <div
      className="v-chart-example"
      data-chart-mode={variant}
      style={{ maxWidth: 760, minWidth: 0, maxHeight: 820, overflow: "auto", gridTemplateColumns: "minmax(0,1fr)" }}
    >
      <div className="v-chart-example__tools">
        <ChartDatasetSelect
          options={OPTIONS}
          value={mode}
          onValueChange={(next) => setMode(next as Dataset)}
        />
        <div
          role="group"
          aria-label="Line style"
          style={{ display: "flex", gap: 6, flexWrap: "wrap" }}
        >
          {VARIANTS.map(([item, label]) => (
            <Button
              key={item}
              id={`lc-mode-${item}`}
              size="sm"
              variant={variant === item ? "secondary" : "ghost"}
              aria-pressed={variant === item ? "true" : "false"}
              onClick={() => setVariant(item)}
            >
              {label}
            </Button>
          ))}
        </div>
        <span role="status">{`Local demonstration · ${status}`}</span>
      </div>
      <LineChart
        data={data}
        series={SERIES}
        variant={variant}
        appearance="analysis"
        summary={{
          label: summaryLabel,
          value: summaryValue,
          detail: "The final source observation, not a smoothed estimate.",
        }}
        caption="A rhythm taking shape"
        description="Missing observations remain gaps. Use the ledger to compare exact values with the line."
      />
    </div>
  );
}
