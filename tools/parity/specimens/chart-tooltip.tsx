import * as React from "react";
import { Button } from "@/registry/cojeev/ui/button";
import {
  ChartTooltip,
  type ChartTooltipProps,
} from "@/registry/cojeev/ui/chart-tooltip";

function pointData(key: string): ChartTooltipProps["active"] {
  switch (key) {
    case "morning":
      return {
        label: "Morning",
        items: [
          { label: "Notes", value: 18, color: "pink" },
          { label: "Ideas", value: 10, color: "blue" },
          { label: "Archive", value: null, color: "olive" },
        ],
      };
    case "afternoon":
      return {
        label: "Afternoon",
        items: [
          { label: "Notes", value: 1240, color: "pink" },
          { label: "Ideas", value: 680, color: "blue" },
          { label: "Archive", value: 195, color: "olive" },
        ],
      };
    case "evening":
      return {
        label: "Evening",
        items: [
          { label: "Notes", value: 42, color: "pink" },
          { label: "Ideas", value: 28, color: "blue" },
          { label: "Archive", value: 12, color: "olive" },
          { label: "Tasks", value: 31, color: "yellow" },
          { label: "Links", value: 7, color: "ink" },
        ],
      };
    case "empty":
      return { label: "Empty", items: [] };
    default:
      return null;
  }
}

export default function Specimen() {
  const [point, setPoint] = React.useState("morning");
  const [presentation, setPresentation] =
    React.useState<NonNullable<ChartTooltipProps["presentation"]>>("compare");
  const bounds = { width: 320, height: 210 };

  return (
    <div
      style={{ display: "grid", gap: "12px", maxWidth: "660px" }}
      onKeyDown={(event) => {
        if (event.key === "Escape") {
          setPoint("none");
        }
      }}
    >
      <div style={{ display: "flex", flexWrap: "wrap", gap: "6px" }}>
        <Button
          id="ct-pres-compare"
          size="sm"
          variant={presentation === "compare" ? "default" : "outline"}
          onClick={() => setPresentation("compare")}
        >
          Compare
        </Button>
        <Button
          id="ct-pres-summary"
          size="sm"
          variant={presentation === "summary" ? "default" : "outline"}
          onClick={() => setPresentation("summary")}
        >
          Summary
        </Button>
        <Button
          id="ct-pres-ranked"
          size="sm"
          variant={presentation === "ranked" ? "default" : "outline"}
          onClick={() => setPresentation("ranked")}
        >
          Ranked
        </Button>
      </div>
      <div style={{ display: "flex", flexWrap: "wrap", gap: "6px" }}>
        <Button
          id="ct-pt-morning"
          size="sm"
          variant={point === "morning" ? "default" : "ghost"}
          onClick={() => setPoint("morning")}
        >
          Morning
        </Button>
        <Button
          id="ct-pt-afternoon"
          size="sm"
          variant={point === "afternoon" ? "default" : "ghost"}
          onClick={() => setPoint("afternoon")}
        >
          Afternoon
        </Button>
        <Button
          id="ct-pt-evening"
          size="sm"
          variant={point === "evening" ? "default" : "ghost"}
          onClick={() => setPoint("evening")}
        >
          Evening
        </Button>
        <Button
          id="ct-pt-empty"
          size="sm"
          variant={point === "empty" ? "default" : "ghost"}
          onClick={() => setPoint("empty")}
        >
          Empty
        </Button>
        <Button
          id="ct-pt-none"
          size="sm"
          variant={point === "none" ? "default" : "ghost"}
          onClick={() => setPoint("none")}
        >
          Hide
        </Button>
      </div>
      <div
        className="v-chart-tooltip-example__plot"
        style={{ width: "320px", height: "210px" }}
      >
        <ChartTooltip
          id="ct-live"
          active={pointData(point)}
          position={{ x: 24, y: 12 }}
          bounds={bounds}
          presentation={presentation}
        />
      </div>
      <div style={{ display: "flex", flexWrap: "wrap", gap: "12px" }}>
        <div
          className="v-chart-tooltip-example__plot"
          style={{ width: "320px", height: "200px" }}
        >
          <ChartTooltip
            active={pointData("morning")}
            position={{ x: 24, y: 10 }}
            bounds={{ width: 320, height: 200 }}
            presentation="summary"
          />
        </div>
        <div
          className="v-chart-tooltip-example__plot"
          style={{ width: "320px", height: "200px" }}
        >
          <ChartTooltip
            active={pointData("afternoon")}
            position={{ x: 24, y: 10 }}
            bounds={{ width: 320, height: 200 }}
            presentation="ranked"
          />
        </div>
      </div>
    </div>
  );
}
