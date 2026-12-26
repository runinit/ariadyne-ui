import * as React from "react";
import { Button } from "@/registry/cojeev/ui/button";
import { ChartDatasetSelect, type ChartSlice } from "@/registry/cojeev/ui/chart";
import { PieChart } from "@/registry/cojeev/ui/pie-chart";

type Dataset = "current" | "updated" | "zero" | "missing" | "empty";
type Appearance = "analysis" | "brief" | "ledger";

const slices: ChartSlice[] = [
  { label: "Making", value: 38, color: "pink" },
  { label: "Reading", value: 27, color: "blue" },
  { label: "Reflecting", value: 20, color: "olive" },
  { label: "Exploring", value: 15, color: "yellow" },
];

const options = [
  { value: "current", label: "This week" },
  { value: "updated", label: "Next week" },
  { value: "zero", label: "All zero" },
  { value: "missing", label: "Missing observations" },
  { value: "empty", label: "Empty dataset" },
];

function sampleSlices(mode: Dataset): ChartSlice[] {
  if (mode === "empty") return [];
  return slices.map((point, index) => ({
    ...point,
    value:
      mode === "zero"
        ? 0
        : mode === "missing" && index % 2
          ? null
          : mode === "updated"
            ? Math.round((point.value ?? 0) * (index % 2 ? 1.3 : 0.7))
            : point.value,
  }));
}

function observedSummary(data: ChartSlice[]) {
  const observed = data
    .map((point) => point.value)
    .filter((value): value is number => value !== null && Number.isFinite(value));
  const total = observed.reduce((sum, value) => sum + value, 0);
  return {
    label: "Observed activity total",
    value: observed.length
      ? total.toLocaleString(undefined, { maximumFractionDigits: 1 })
      : "—",
    detail: `${observed.length} of ${data.length} source observations. Missing values are not counted.`,
  };
}

export default function Specimen() {
  const [mode, setMode] = React.useState<Dataset>("current");
  const [variant, setVariant] = React.useState<"pie" | "donut">("pie");
  const [appearance, setAppearance] = React.useState<Appearance>("analysis");

  const status =
    mode === "updated"
      ? "Next week loaded"
      : mode === "empty"
        ? "No data loaded"
        : mode === "missing"
          ? "Missing observations loaded"
          : mode === "zero"
            ? "Zero values loaded"
            : "Sample data loaded";
  const data = sampleSlices(mode);

  return (
    <div
      className="v-chart-example"
      data-chart-mode={variant}
      style={{ maxWidth: 760, minWidth: 0, maxHeight: 820, overflow: "auto", gridTemplateColumns: "minmax(0,1fr)" }}
    >
      <div className="v-chart-example__tools">
        <ChartDatasetSelect
          value={mode}
          onValueChange={(next) => setMode(next as Dataset)}
          options={options}
        />
        <div style={{ display: "flex", flexWrap: "wrap", gap: 6 }}>
          <Button
            id="pie-variant-pie"
            variant={variant === "pie" ? "default" : "outline"}
            size="sm"
            aria-pressed={variant === "pie"}
            onClick={() => setVariant("pie")}
          >
            Pie
          </Button>
          <Button
            id="pie-variant-donut"
            variant={variant === "donut" ? "default" : "outline"}
            size="sm"
            aria-pressed={variant === "donut"}
            onClick={() => setVariant("donut")}
          >
            Donut
          </Button>
          <Button
            id="pie-appearance-analysis"
            variant={appearance === "analysis" ? "default" : "outline"}
            size="sm"
            aria-pressed={appearance === "analysis"}
            onClick={() => setAppearance("analysis")}
          >
            Analysis
          </Button>
          <Button
            id="pie-appearance-brief"
            variant={appearance === "brief" ? "default" : "outline"}
            size="sm"
            aria-pressed={appearance === "brief"}
            onClick={() => setAppearance("brief")}
          >
            Brief
          </Button>
          <Button
            id="pie-appearance-ledger"
            variant={appearance === "ledger" ? "default" : "outline"}
            size="sm"
            aria-pressed={appearance === "ledger"}
            onClick={() => setAppearance("ledger")}
          >
            Ledger
          </Button>
        </div>
        <span role="status">{`Local demonstration · ${status}`}</span>
      </div>
      <PieChart
        data={data}
        variant={variant}
        appearance={appearance}
        summary={observedSummary(data)}
        caption="Room for different kinds of work"
        description="A whole and its contributions. Keep exact amounts beside the share chart in Ledger."
      />
    </div>
  );
}
