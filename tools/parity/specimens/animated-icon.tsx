import * as React from "react";
import { AnimatedIcon, StateChevron } from "@/registry/cojeev/ui/animated-icon";
import { loadLucideIcons } from "@/registry/cojeev/ui/icon";

await loadLucideIcons();

export default function Specimen() {
  const [active, setActive] = React.useState(false);
  const [open, setOpen] = React.useState(false);
  const row = { display: "flex", flexWrap: "wrap", gap: 10, alignItems: "center", marginBottom: 14 } as const;
  const btn = {
    display: "inline-flex",
    alignItems: "center",
    gap: 6,
    minHeight: 44,
    padding: "0 12px",
    border: "1px solid var(--v-border)",
    borderRadius: 10,
    background: "var(--v-paper)",
    color: "var(--v-ink)",
    fontSize: 13,
  } as const;

  return (
    <>
      <div style={row}>
        <button id="preset-auto" type="button" style={btn}>
          <AnimatedIcon name="check" />
          Auto
        </button>
        <button id="preset-tremor" type="button" style={btn}>
          <AnimatedIcon name="bell" preset="tremor" />
          Tremor
        </button>
        <button id="preset-draw" type="button" style={btn}>
          <AnimatedIcon name="camera" preset="draw" />
          Draw
        </button>
        <button id="preset-spin" type="button" style={btn}>
          <AnimatedIcon name="loader" preset="spin" />
          Spin
        </button>
        <button id="preset-bounce" type="button" style={btn}>
          <AnimatedIcon name="arrow-right" preset="bounce" />
          Bounce
        </button>
        <button id="preset-validation" type="button" style={btn}>
          <AnimatedIcon name="alert-circle" preset="validation" />
          Valid
        </button>
        <button id="preset-pulse" type="button" style={btn}>
          <AnimatedIcon name="heart" preset="pulse" />
          Pulse
        </button>
        <button id="preset-none" type="button" style={btn}>
          <AnimatedIcon name="star" preset="none" />
          None
        </button>
      </div>
      <div style={row}>
        <button
          id="btn-active"
          type="button"
          style={btn}
          aria-pressed={active ? "true" : "false"}
          onClick={() => setActive((v) => !v)}
        >
          <AnimatedIcon name="heart" preset="pulse" active={active} />
          {active ? "Active" : "Idle"}
        </button>
        <button id="btn-loader-active" type="button" style={btn}>
          <AnimatedIcon name="loader-circle" active={true} />
          Sync
        </button>
        <button id="btn-suppressed" type="button" style={btn}>
          <AnimatedIcon name="download" amplitude={0} />
          Zero amp
        </button>
        <button id="btn-custom" type="button" style={btn}>
          <AnimatedIcon
            name="camera"
            preset="draw"
            duration={0.8}
            ease="linear"
            treatment="duotone"
            tone="pink"
          />
          Duotone
        </button>
        <button id="btn-disabled" type="button" style={btn} disabled>
          <AnimatedIcon name="bell" />
          Disabled
        </button>
      </div>
      <div style={row}>
        <button
          id="chev-toggle"
          type="button"
          style={btn}
          aria-expanded={open ? "true" : "false"}
          onClick={() => setOpen((v) => !v)}
        >
          Details
          <StateChevron direction="down" />
        </button>
        <button
          id="chev-right-toggle"
          type="button"
          style={btn}
          data-state={open ? "open" : "closed"}
          onClick={() => setOpen((v) => !v)}
        >
          Branch
          <StateChevron direction="right" />
        </button>
        <span style={{ display: "inline-flex", alignItems: "center", gap: 8, padding: "0 8px" }}>
          <StateChevron id="chev-down-closed" open={false} />
          <StateChevron id="chev-down-open" open={true} />
          <StateChevron id="chev-right-closed" open={false} direction="right" />
          <StateChevron id="chev-right-open" open={true} direction="right" />
        </span>
      </div>
    </>
  );
}
