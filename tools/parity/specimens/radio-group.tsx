import * as React from "react";
import { Icon, loadLucideIcons } from "@/registry/cojeev/ui/icon";
import { RadioGroup, RadioGroupBody, RadioGroupItem } from "@/registry/cojeev/ui/radio-group";

await loadLucideIcons();

export default function Specimen() {
  const [rhythm, setRhythm] = React.useState("daily");
  const [focus, setFocus] = React.useState("learn");
  const section = { display: "grid", gap: 14, width: "100%", maxWidth: 460 } as const;

  return (
    <div style={section}>
      <div style={{ display: "grid", gap: 6 }}>
        <RadioGroup
          id="rhythm"
          aria-label="Digest rhythm"
          orientation="horizontal"
          style={{ display: "flex", flexWrap: "wrap", gap: 16 }}
          value={rhythm}
          onValueChange={setRhythm}
        >
          <RadioGroupItem id="rhythm-daily" value="daily">Daily</RadioGroupItem>
          <RadioGroupItem id="rhythm-weekly" value="weekly">Weekly</RadioGroupItem>
          <RadioGroupItem id="rhythm-monthly" value="monthly" disabled>Monthly</RadioGroupItem>
        </RadioGroup>
        <p
          id="rhythm-status"
          role="status"
          style={{ margin: 0, color: "var(--v-text-2)", fontSize: "var(--fs-small)" }}
        >
          Selected: {rhythm}
        </p>
      </div>
      <RadioGroup
        id="focus"
        aria-label="Focus mode"
        pictographic
        shape="pebble"
        value={focus}
        onValueChange={setFocus}
      >
        <RadioGroupItem id="focus-learn" value="learn" tone="blue">
          <Icon name="leaf" />
          <small>Learn</small>
        </RadioGroupItem>
        <RadioGroupItem id="focus-make" value="make" tone="olive">
          <Icon name="heart" />
          <small>Make</small>
        </RadioGroupItem>
        <RadioGroupItem id="focus-rest" value="rest" tone="yellow">
          <Icon name="clock" />
          <small>Rest</small>
        </RadioGroupItem>
      </RadioGroup>
      <RadioGroup
        id="row-group"
        aria-label="List layout"
        appearance="row"
        radius="soft"
        defaultValue="notes"
      >
        <RadioGroupItem value="notes">
          <RadioGroupBody>
            <b>Working notes</b>
            <small>Bottom hairline row</small>
          </RadioGroupBody>
        </RadioGroupItem>
        <RadioGroupItem value="links" disabled>
          <RadioGroupBody>
            <b>Reading list</b>
            <small>Disabled row</small>
          </RadioGroupBody>
        </RadioGroupItem>
      </RadioGroup>
      <div style={{ display: "grid", gap: 10 }}>
        <RadioGroup
          id="card-group"
          aria-label="Card layout"
          appearance="card"
          shape="rounded"
          tone="blue"
          defaultValue="sketch"
          style={{ gridTemplateColumns: "repeat(auto-fit,minmax(160px,1fr))" }}
        >
          <RadioGroupItem value="sketch">
            <RadioGroupBody>
              <b>Quick sketch</b>
              <small>Bordered card</small>
            </RadioGroupBody>
          </RadioGroupItem>
          <RadioGroupItem value="bare" shape="flower" showIndicator={false}>
            <RadioGroupBody>
              <b>Bare flower</b>
              <small>No inner mark</small>
            </RadioGroupBody>
          </RadioGroupItem>
        </RadioGroup>
        <RadioGroup
          id="chip-group"
          aria-label="Chip layout"
          appearance="chip"
          radius="pill"
          shape="circle"
          tone="olive"
          size="sm"
          indicator="check"
          defaultValue="calm"
          style={{ display: "flex", flexWrap: "wrap", gap: 8 }}
        >
          <RadioGroupItem value="calm">Calm</RadioGroupItem>
          <RadioGroupItem value="steady" indicator="diamond">Steady</RadioGroupItem>
          <RadioGroupItem value="bright" size="lg" tone="yellow">Bright</RadioGroupItem>
        </RadioGroup>
      </div>
    </div>
  );
}
