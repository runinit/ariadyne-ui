import * as React from "react";
import { Button } from "@/registry/cojeev/ui/button";
import { Calendar, type CalendarMark, type DateRange } from "@/registry/cojeev/ui/calendar";

const month = new Date(2026, 8, 1);
const today = new Date(2026, 8, 10);
const unavailable = new Date(2026, 8, 20);
const marks: Record<string, CalendarMark> = {
  "2026-09-08": "pink",
  "2026-09-14": "yellow",
  "2026-09-18": "olive",
  "2026-09-24": "blue",
  "2026-09-28": "ink",
};

type Mode = "single" | "range" | "multiple";

export default function Specimen() {
  const [activeMode, setActiveMode] = React.useState<Mode>("single");
  const [single, setSingle] = React.useState<Date | undefined>(new Date(2026, 8, 12));
  const [range, setRange] = React.useState<DateRange | undefined>({
    from: new Date(2026, 8, 22),
    to: new Date(2026, 8, 25),
  });
  const [multiple, setMultiple] = React.useState<Date[] | undefined>([
    new Date(2026, 8, 8),
    new Date(2026, 8, 15),
    new Date(2026, 8, 24),
  ]);

  return (
    <div style={{ display: "grid", gap: 14 }}>
      <div style={{ display: "flex", flexWrap: "wrap", gap: 8, alignItems: "center" }}>
        <Button id="mode-single" size="sm" variant={activeMode === "single" ? "default" : "outline"} onClick={() => setActiveMode("single")}>Single</Button>
        <Button id="mode-range" size="sm" variant={activeMode === "range" ? "default" : "outline"} onClick={() => setActiveMode("range")}>Range</Button>
        <Button id="mode-multiple" size="sm" variant={activeMode === "multiple" ? "default" : "outline"} onClick={() => setActiveMode("multiple")}>Multiple</Button>
      </div>
      <div style={{ display: "flex", flexWrap: "wrap", gap: 24, alignItems: "flex-start" }}>
        {activeMode === "single" ? (
          <Calendar
            key="single"
            id="cal-main"
            mode="single"
            defaultMonth={month}
            today={today}
            selected={single}
            onSelect={setSingle}
            disabled={unavailable}
            marks={marks}
            showWeekNumber={true}
          />
        ) : activeMode === "range" ? (
          <Calendar
            key="range"
            id="cal-main"
            mode="range"
            defaultMonth={month}
            today={today}
            selected={range}
            onSelect={setRange}
            disabled={unavailable}
            min={1}
            max={14}
            excludeDisabled
            resetOnSelect
            showWeekNumber={true}
          />
        ) : (
          <Calendar
            key="multiple"
            id="cal-main"
            mode="multiple"
            defaultMonth={month}
            today={today}
            selected={multiple}
            onSelect={setMultiple}
            disabled={unavailable}
            max={5}
            showWeekNumber={true}
          />
        )}
        <Calendar
          id="cal-range"
          mode="range"
          defaultMonth={month}
          today={today}
          defaultSelected={{ from: new Date(2026, 8, 22), to: new Date(2026, 8, 25) }}
          disabled={unavailable}
          min={1}
          max={14}
          excludeDisabled
          resetOnSelect
          showWeekNumber={false}
        />
      </div>
    </div>
  );
}
