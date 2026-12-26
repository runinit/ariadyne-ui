import * as React from "react";
import { Button } from "@/registry/cojeev/ui/button";
import { ChartDatasetSelect, type ChartSlice } from "@/registry/cojeev/ui/chart";
import { RadialChart } from "@/registry/cojeev/ui/radial-chart";

type Dataset = "current" | "updated" | "zero" | "missing" | "empty";

const base: ChartSlice[] = [
  { label: "Weekly review", value: 82, color: "pink" },
  { label: "Reading goal", value: 64, color: "blue" },
  { label: "Project notes", value: 74, color: "olive" },
];

function sampleSlices(mode: Dataset): ChartSlice[] {
  if (mode === "empty") return [];
  return base.map((point, index) => ({
    ...point,
    value:
      mode === "zero"
        ? 0
        : mode === "missing" && index % 2 === 1
          ? null
          : mode === "updated"
            ? Math.round((point.value ?? 0) * (index % 2 === 1 ? 1.3 : 0.7))
            : point.value,
  }));
}

export default function Specimen() {
  const [mode, setMode] = React.useState<Dataset>("current");
  const [variant, setVariant] = React.useState<"full" | "semicircle">("full");
  const options = [
    { value: "current", label: "This week" },
    { value: "updated", label: "Next week" },
    { value: "zero", label: "All zero" },
    { value: "missing", label: "Missing observations" },
    { value: "empty", label: "Empty dataset" },
  ];
  const observed = sampleSlices(mode);
  const summaryValue =
    observed.length === 0 || observed[0].value === null
      ? "—"
      : `${observed[0].value}%`;
  const isFull = variant === "full";

  return (
    <div
      className="v-chart-example"
      data-chart-mode={variant}
      style={{ maxWidth: 760, minWidth: 0, maxHeight: 820, overflow: "auto", gridTemplateColumns: "minmax(0,1fr)", gap: 12 }}
    >
      <div
        className="v-chart-example__tools"
        style={{ alignItems: "end", gap: "8px 16px" }}
      >
        <ChartDatasetSelect
          value={mode}
          options={options}
          onValueChange={(next) => setMode(next as Dataset)}
        />
        <div
          role="group"
          aria-label="Arc geometry"
          style={{ display: "flex", gap: 6, paddingBottom: 2 }}
        >
          <Button
            id="rc-variant-full"
            variant={isFull ? "secondary" : "ghost"}
            size="sm"
            aria-pressed={isFull}
            onClick={() => setVariant("full")}
          >
            Full
          </Button>
          <Button
            id="rc-variant-semicircle"
            variant={isFull ? "ghost" : "secondary"}
            size="sm"
            aria-pressed={!isFull}
            onClick={() => setVariant("semicircle")}
          >
            Semicircle
          </Button>
        </div>
      </div>
      <RadialChart
        data={observed}
        max={100}
        variant={variant}
        summary={{
          label: "Weekly review",
          value: summaryValue,
          detail:
            "This goal has its own target of 100. Other rings are independent goals.",
        }}
        caption="Progress with room to grow"
        description="Three independent goals, each measured against one hundred; their percentages must not be added."
      />
    </div>
  );
}
