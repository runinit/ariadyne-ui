import * as React from "react";
import { ThemeToggle, type ThemeMode } from "@/registry/cojeev/ui/theme-toggle";

export default function Specimen() {
  const [light, setLight] = React.useState<ThemeMode>("light");
  const [dark, setDark] = React.useState<ThemeMode>("dark");
  const [iconOnly, setIconOnly] = React.useState<ThemeMode>("light");
  const [custom, setCustom] = React.useState<ThemeMode>("light");
  const [responsive, setResponsive] = React.useState<ThemeMode>("light");
  const row = { display: "flex", flexWrap: "wrap", gap: 16, alignItems: "center" } as const;
  return (
    <div style={{ display: "grid", gap: 16, justifyItems: "start" }}>
      <div style={row}>
        <ThemeToggle id="toggle" mode={light} onModeChange={(next) => setLight(next)} />
        <ThemeToggle id="dark-toggle" mode={dark} onModeChange={(next) => setDark(next)} />
        <ThemeToggle id="icon-only" mode={iconOnly} showLabel={false} onModeChange={(next) => setIconOnly(next)} />
      </div>
      <div style={row}>
        <ThemeToggle id="custom-label" mode={custom} label={custom === "dark" ? "Night" : "Day"} onModeChange={(next) => setCustom(next)} />
        <ThemeToggle id="responsive-toggle" mode={responsive} responsive onModeChange={(next) => setResponsive(next)} />
        <ThemeToggle id="disabled-toggle" mode="light" disabled onModeChange={() => {}} />
        <button id="flip-mode" type="button" onClick={() => setLight((prev) => (prev === "dark" ? "light" : "dark"))}>Flip mode</button>
      </div>
    </div>
  );
}
