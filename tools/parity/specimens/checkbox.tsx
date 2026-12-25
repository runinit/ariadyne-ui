import * as React from "react";
import { Checkbox, CheckboxBody, CheckboxGroup } from "@/registry/cojeev/ui/checkbox";

export default function Specimen() {
  const [controlled, setControlled] = React.useState<boolean | "indeterminate">(false);
  const row = { display: "flex", flexWrap: "wrap", gap: 16, alignItems: "center", marginBottom: 16 } as const;
  return (
    <>
      <div style={row}>
        <Checkbox id="toggle" checked={controlled} onCheckedChange={setControlled}>Unchecked</Checkbox>
        <Checkbox defaultChecked>Checked</Checkbox>
        <Checkbox defaultChecked="indeterminate" tone="blue">Indeterminate</Checkbox>
        <Checkbox disabled defaultChecked>Disabled</Checkbox>
      </div>
      <div style={row}>
        <Checkbox defaultChecked shape="rounded" tone="olive" size="sm">Rounded sm</Checkbox>
        <Checkbox defaultChecked shape="circle" tone="yellow" indicator="dot">Circle dot</Checkbox>
        <Checkbox defaultChecked shape="pebble" indicator="diamond">Pebble</Checkbox>
        <Checkbox defaultChecked shape="leaf" indicator="flower" size="lg">Leaf lg</Checkbox>
        <Checkbox defaultChecked shape="flower" showIndicator={false}>Flower bare</Checkbox>
      </div>
      <CheckboxGroup style={{ maxWidth: 320 }}>
        <Checkbox appearance="row" defaultChecked>
          <CheckboxBody>
            <b>Row item</b>
            <small>Bottom hairline</small>
          </CheckboxBody>
        </Checkbox>
        <Checkbox appearance="card">
          <CheckboxBody>
            <b>Card item</b>
            <small>Bordered surface</small>
          </CheckboxBody>
        </Checkbox>
        <Checkbox appearance="chip" defaultChecked>Chip item</Checkbox>
      </CheckboxGroup>
    </>
  );
}
