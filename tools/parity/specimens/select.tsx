import * as React from "react";
import { Label } from "@/registry/cojeev/ui/label";
import {
  Select,
  SelectContent,
  SelectGroup,
  SelectItem,
  SelectLabel,
  SelectSeparator,
  SelectTrigger,
  SelectValue,
} from "@/registry/cojeev/ui/select";

export default function Specimen() {
  const [rhythm, setRhythm] = React.useState("daily");
  const [placeholderVal, setPlaceholderVal] = React.useState("");
  const [richVal, setRichVal] = React.useState("weekly");

  return (
    <div style={{ display: "flex", flexDirection: "column", gap: 20, maxWidth: 520 }}>
      <div style={{ display: "flex", flexWrap: "wrap", gap: 12, alignItems: "flex-end" }}>
        <div style={{ display: "grid", gap: 6, minWidth: 190 }}>
          <Label htmlFor="sel-main">Review rhythm</Label>
          <Select value={rhythm} onValueChange={setRhythm}>
            <SelectTrigger id="sel-main">
              <SelectValue placeholder="Choose a rhythm" />
            </SelectTrigger>
            <SelectContent>
              <SelectGroup>
                <SelectLabel>Schedule</SelectLabel>
                <SelectItem value="daily" adornment="none">Daily</SelectItem>
                <SelectItem value="weekly" adornment="none">Weekly</SelectItem>
                <SelectItem value="monthly" disabled adornment="none">Monthly</SelectItem>
                <SelectItem value="quarterly" adornment="none">Quarterly</SelectItem>
              </SelectGroup>
              <SelectSeparator />
              <SelectItem value="off" adornment="none">Off</SelectItem>
            </SelectContent>
          </Select>
        </div>
        <button
          id="sel-reset"
          type="button"
          style={{
            height: 40,
            padding: "0 14px",
            borderRadius: "var(--r-pill)",
            border: "1px solid var(--v-border)",
            background: "var(--v-surface)",
            color: "var(--v-text)",
            cursor: "pointer",
            fontSize: "var(--fs-control)",
          }}
          onClick={() => setRhythm("daily")}
        >
          Reset
        </button>
      </div>
      <div style={{ display: "flex", flexWrap: "wrap", gap: 16, alignItems: "flex-end" }}>
        <div style={{ display: "grid", gap: 6, minWidth: 190 }}>
          <Label htmlFor="sel-placeholder">Placeholder</Label>
          <Select value={placeholderVal} onValueChange={setPlaceholderVal}>
            <SelectTrigger id="sel-placeholder">
              <SelectValue placeholder="Select cadence" />
            </SelectTrigger>
            <SelectContent>
              <SelectItem value="daily" adornment="none">Daily</SelectItem>
              <SelectItem value="weekly" adornment="none">Weekly</SelectItem>
            </SelectContent>
          </Select>
        </div>
        <div style={{ display: "grid", gap: 6, minWidth: 190 }}>
          <Label htmlFor="sel-disabled">Disabled</Label>
          <Select defaultValue="weekly" disabled>
            <SelectTrigger id="sel-disabled">
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              <SelectItem value="weekly">Weekly</SelectItem>
            </SelectContent>
          </Select>
        </div>
      </div>
      <div style={{ display: "flex", flexWrap: "wrap", gap: 16, alignItems: "flex-end" }}>
        <div style={{ display: "grid", gap: 6, minWidth: 220 }}>
          <Label htmlFor="sel-rich">Rich choices</Label>
          <Select value={richVal} onValueChange={setRichVal}>
            <SelectTrigger id="sel-rich" appearance="contour">
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              <SelectGroup>
                <SelectLabel>Cadence</SelectLabel>
                <SelectItem
                  value="daily"
                  description="A short note at the end of each day."
                  adornment={{ icon: "sun", showBackground: false }}
                  showIndicator
                >
                  Daily
                </SelectItem>
                <SelectItem
                  value="weekly"
                  description="Review the week together on Friday."
                  adornment={{ icon: "calendar", showBackground: false }}
                  showIndicator
                >
                  Weekly
                </SelectItem>
                <SelectItem
                  value="off"
                  description="Reflect only when you choose to."
                  adornment={{ icon: "pause", showBackground: false }}
                  showIndicator
                >
                  Off
                </SelectItem>
              </SelectGroup>
            </SelectContent>
          </Select>
        </div>
        <div style={{ display: "grid", gap: 6, minWidth: 170 }}>
          <Label htmlFor="sel-editorial">Editorial</Label>
          <Select defaultValue="daily">
            <SelectTrigger id="sel-editorial" appearance="editorial">
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              <SelectItem value="daily" adornment="none">Daily</SelectItem>
              <SelectItem value="weekly" adornment="none">Weekly</SelectItem>
            </SelectContent>
          </Select>
        </div>
      </div>
    </div>
  );
}
