import * as React from "react";
import { AreaChartExample } from "@/components/examples/charts";
import { NativeSelect, NativeSelectOption } from "@/registry/cojeev/ui/native-select";

export default function Specimen() {
  const [geometry, setGeometry] = React.useState("linear");
  return (
    <div style={{ display: "grid", gap: 12, maxWidth: 760, minWidth: 0, maxHeight: 820, overflow: "auto", gridTemplateColumns: "minmax(0,1fr)" }}>
      <NativeSelect id="area-mode" aria-label="Chart mode" value={geometry} onChange={event => setGeometry(event.target.value)}>
        <NativeSelectOption value="linear">Linear</NativeSelectOption>
        <NativeSelectOption value="step">Step</NativeSelectOption>
        <NativeSelectOption value="stacked">Stacked</NativeSelectOption>
      </NativeSelect>
      <AreaChartExample chartMode={geometry} />
    </div>
  );
}
