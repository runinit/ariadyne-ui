import * as React from "react";
import { BarChartExample } from "@/components/examples/charts";
import { ChartDatasetSelect } from "@/registry/cojeev/ui/chart";

const options = (labels: string[]) => labels.map(label => ({ value: label.toLowerCase(), label }));

export default function Specimen() {
  const [geometry, setGeometry] = React.useState("grouped");
  const [appearance, setAppearance] = React.useState("analysis");
  return (
    <div style={{ display: "grid", gap: 12, maxWidth: 760, minWidth: 0, maxHeight: 820, overflow: "auto", gridTemplateColumns: "minmax(0,1fr)" }}>
      <div style={{ display: "grid", gap: 12, gridTemplateColumns: "repeat(2,minmax(0,1fr))" }}>
        <ChartDatasetSelect label="Chart mode" value={geometry} onValueChange={setGeometry}
          options={options(["Grouped", "Stacked", "Horizontal"])} />
        <ChartDatasetSelect label="Appearance" value={appearance} onValueChange={setAppearance}
          options={options(["Analysis", "Brief", "Ledger"])} />
      </div>
      <BarChartExample chartMode={geometry} variant={appearance} />
    </div>
  );
}
