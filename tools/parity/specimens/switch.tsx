import * as React from "react";
import { Switch, SwitchRow } from "@/registry/cojeev/ui/switch";

export default function Specimen() {
  const [controlled, setControlled] = React.useState(false);
  const row = { display: "flex", flexWrap: "wrap", gap: 16, alignItems: "center", marginBottom: 16 } as const;
  return (
    <>
      <div style={row}>
        <Switch id="toggle" checked={controlled} onCheckedChange={setControlled} aria-label="Notifications" />
        <Switch defaultChecked aria-label="Enabled" />
        <Switch id="rocker" appearance="rocker" defaultChecked aria-label="Rocker" />
        <Switch id="latch" appearance="latch" aria-label="Latch" />
        <Switch appearance="latch" defaultChecked aria-label="Latch on" />
        <Switch id="disabled-switch" disabled defaultChecked aria-label="Disabled checked" />
        <Switch disabled appearance="rocker" aria-label="Disabled rocker" />
      </div>
      <div style={row}>
        <Switch className="-olive" defaultChecked aria-label="Olive" />
        <Switch className="-blue" defaultChecked aria-label="Blue" />
        <Switch className="-yellow" defaultChecked aria-label="Yellow" />
        <Switch className="-ink" defaultChecked aria-label="Ink" />
        <Switch className="-sm" defaultChecked aria-label="Small" />
        <Switch radius="square" defaultChecked aria-label="Square" />
        <Switch radius="soft" appearance="rocker" defaultChecked aria-label="Soft rocker" />
        <Switch radius="round" appearance="latch" defaultChecked aria-label="Round latch" />
      </div>
      <div style={{ maxWidth: 360 }}>
        <SwitchRow htmlFor="row-alerts">
          <b>Quiet hours</b>
          <small>Pause non-essential alerts while you work.</small>
          <Switch id="row-alerts" defaultChecked />
        </SwitchRow>
        <SwitchRow className="-card" htmlFor="row-card">
          <b>Focus card</b>
          <small>Keep one thread in view.</small>
          <Switch id="row-card" appearance="rocker" defaultChecked />
        </SwitchRow>
        <SwitchRow htmlFor="row-disabled">
          <b>Managed policy</b>
          <small>Controlled by workspace admin.</small>
          <Switch id="row-disabled" disabled defaultChecked />
        </SwitchRow>
      </div>
    </>
  );
}
