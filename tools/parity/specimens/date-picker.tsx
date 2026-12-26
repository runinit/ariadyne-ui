import * as React from "react";
import { DatePicker } from "@/registry/cojeev/ui/date-picker";
import type { DateRange } from "@/registry/cojeev/ui/calendar";

const month = new Date(2026, 8, 1);
const today = new Date(2026, 8, 10);
const unavailable = new Date(2026, 8, 20);

export default function Specimen() {
  const [single, setSingle] = React.useState<Date | undefined>(new Date(2026, 8, 12));
  const [empty, setEmpty] = React.useState<Date | undefined>();
  const [range, setRange] = React.useState<DateRange | undefined>({
    from: new Date(2026, 8, 21),
    to: new Date(2026, 8, 24),
  });
  const [multiple, setMultiple] = React.useState<Date[] | undefined>([
    new Date(2026, 8, 8),
    new Date(2026, 8, 15),
  ]);
  const [editorial, setEditorial] = React.useState<Date | undefined>(new Date(2026, 8, 18));

  const baseCal = {
    defaultMonth: month,
    today,
    disabled: unavailable,
    showWeekNumber: false,
  };

  return (
    <div style={{ display: "grid", gap: 14, width: "100%", maxWidth: 360 }}>
      <DatePicker
        id="dp-single"
        style={{ width: "100%" }}
        date={single}
        onDateChange={setSingle}
        calendarProps={baseCal}
        triggerProps={{ id: "trigger-single", "aria-label": "Appointment day", style: { width: "100%" } }}
      />
      <DatePicker
        id="dp-empty"
        style={{ width: "100%" }}
        date={empty}
        onDateChange={setEmpty}
        placeholder="Choose a reflection date"
        calendarProps={baseCal}
        triggerProps={{ id: "trigger-empty", "aria-label": "Reflection date", style: { width: "100%" } }}
      />
      <DatePicker
        id="dp-range"
        mode="range"
        style={{ width: "100%" }}
        date={range}
        onDateChange={setRange}
        placeholder="Choose dates for a break"
        calendarProps={{ ...baseCal, min: 1, max: 14, excludeDisabled: true, resetOnSelect: true }}
        triggerProps={{ id: "trigger-range", "aria-label": "Time away", style: { width: "100%" } }}
      />
      <DatePicker
        id="dp-multiple"
        mode="multiple"
        style={{ width: "100%" }}
        date={multiple}
        onDateChange={setMultiple}
        placeholder="Choose your focus days"
        calendarProps={{ ...baseCal, max: 5 }}
        triggerProps={{ id: "trigger-multiple", "aria-label": "Focus days", style: { width: "100%" } }}
      />
      <DatePicker
        id="dp-editorial"
        appearance="editorial"
        style={{ width: "100%" }}
        date={editorial}
        onDateChange={setEditorial}
        calendarProps={baseCal}
        triggerProps={{ id: "trigger-editorial", "aria-label": "Editorial date", style: { width: "100%" } }}
      />
      <DatePicker
        id="dp-disabled"
        disabled
        style={{ width: "100%" }}
        defaultDate={new Date(2026, 8, 12)}
        calendarProps={baseCal}
        triggerProps={{ id: "trigger-disabled", "aria-label": "Locked date", style: { width: "100%" } }}
      />
    </div>
  );
}
