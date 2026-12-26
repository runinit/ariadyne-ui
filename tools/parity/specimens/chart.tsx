import * as React from "react";
import {
  Chart, ChartAxis, ChartContainer, ChartDatasetSelect, ChartFrame, ChartLine,
  ChartLinePath, ChartRankedLabel, ChartRankedRow, ChartRankedValue, ChartRing,
  type ChartDatum, type ChartRingSegment,
} from "@/registry/cojeev/ui/chart";

function Compact() {
  const data: ChartDatum[] = [
    { label: "Mon", value: 18 },
    { label: "Tue", value: 30, variant: "ink" },
    { label: "Wed", value: null },
    { label: "Thu", value: 12, variant: "pink" },
  ];
  const segments: ChartRingSegment[] = [
    { label: "Work", value: 30, color: "pink" },
    { label: "Rest", value: 10, color: "blue" },
  ];
  return (
    <ChartContainer style={{ display: "grid", gap: 8 }}>
      <Chart data={data} caption="Minutes" />
      <ChartAxis><b>Mon</b><span>Thu</span></ChartAxis>
      <ChartLine data={data} caption="Trend">
        <ChartLinePath d="M10 70 L100 20" />
        <ChartLinePath variant="next" d="M100 20 L290 60" />
        <ChartLinePath variant="cross" d="M100 0 V100" />
      </ChartLine>
      <ChartRing segments={segments} draw unit="min" style={{ "--sz": "140px" } as React.CSSProperties} />
      <ChartRankedRow>
        <ChartRankedLabel><b>Work</b></ChartRankedLabel>
        <ChartRankedValue>30<span className="u">min</span></ChartRankedValue>
      </ChartRankedRow>
    </ChartContainer>
  );
}

export default function Specimen() {
  const [mode, setMode] = React.useState("analysis");
  const options = ["Analysis", "Brief", "Ledger", "Empty", "Compact"].map(label => ({ value: label.toLowerCase(), label }));
  const data = mode === "empty" ? [] : [
    { label: "Mon", minutes: 18 }, { label: "Tue", minutes: null },
    { label: "Wed", minutes: 0 }, { label: "Thu", minutes: 36 },
  ];
  return (
    <div style={{ display: "grid", gap: 12, maxWidth: 760, minWidth: 0, maxHeight: 820, overflow: "auto", gridTemplateColumns: "minmax(0,1fr)" }}>
      <ChartDatasetSelect value={mode} options={options} onValueChange={setMode} />
      {mode === "compact" ? <Compact /> : (
        <ChartFrame data={data} series={[{ key: "minutes", label: "Focus", color: "blue" }]}
          caption="Focus minutes" appearance={mode === "brief" || mode === "ledger" ? mode : "analysis"} interaction="columns">
          {plot => {
            const step = (plot.right - plot.left) / plot.data.length;
            return plot.data.map((row, i) => (
              <g key={i}>
                {typeof row.minutes === "number" && (
                  <rect data-slot="chart-mark" x={plot.left + step * (i + 0.2)}
                    y={plot.bottom - row.minutes * 5} width={step * 0.6} height={row.minutes * 5}
                    rx={3} fill="var(--v-blue)" opacity={plot.active === null || plot.active === i ? 1 : 0.35} />
                )}
                <text className="v-chart-note" x={plot.left + step * (i + 0.5)} y={280} textAnchor="middle">{row.label}</text>
              </g>
            ));
          }}
        </ChartFrame>
      )}
    </div>
  );
}
