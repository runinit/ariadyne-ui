import * as React from "react";
import { Toggle, ToggleWell } from "@/registry/cojeev/ui/toggle";
import { Icon } from "@/registry/cojeev/ui/icon";

export default function Specimen() {
  const [pressed, setPressed] = React.useState(false);
  const [tool, setTool] = React.useState(false);
  const [bookmark, setBookmark] = React.useState(true);
  const [pref, setPref] = React.useState(false);
  const row = { display: "flex", flexWrap: "wrap", gap: 12, alignItems: "center", marginBottom: 16 } as const;
  return (
    <>
      <div style={row}>
        <ToggleWell>
          <Toggle id="controlled-toggle" pressed={pressed} onPressedChange={setPressed}>
            Default
          </Toggle>
          <Toggle id="pink-toggle" variant="pink" pressed={pressed} onPressedChange={setPressed}>
            Pink
          </Toggle>
          <Toggle
            id="circle-toggle"
            variant="circle"
            pressed={pressed}
            onPressedChange={setPressed}
            aria-label="Pin note"
          >
            <Icon name="pin" />
          </Toggle>
        </ToggleWell>
        <Toggle
          id="disabled-toggle"
          variant="pressed"
          defaultPressed
          disabled
          aria-label="Unavailable pin"
        >
          Unavailable
        </Toggle>
        <Toggle id="radius-toggle" radius="square">
          Square
        </Toggle>
        <span
          id="toggle-status"
          role="status"
          style={{ fontSize: "var(--fs-meta)", color: "var(--v-text-2)" }}
        >
          {pressed ? "Pinned" : "Not pinned"}
        </span>
      </div>
      <div style={{ display: "flex", flexWrap: "wrap", gap: 16, alignItems: "flex-start", marginBottom: 16 }}>
        <Toggle
          id="tool-toggle"
          appearance="tool"
          radius="soft"
          pressed={tool}
          onPressedChange={setTool}
        >
          <Icon name={tool ? "check" : "pin"} />
          <strong style={{ fontWeight: "var(--fw-medium)" }}>Pin note</strong>
          <span
            style={{
              fontSize: "var(--fs-caps)",
              opacity: 0.8,
              borderInlineStart: "1px solid currentColor",
              paddingInlineStart: "var(--s-3)",
            }}
          >
            {tool ? "Pinned" : "Off"}
          </span>
        </Toggle>
        <Toggle
          id="bookmark-toggle"
          appearance="bookmark"
          pressed={bookmark}
          onPressedChange={setBookmark}
        >
          <Icon name={bookmark ? "check" : "pin"} />
          <strong style={{ fontWeight: "var(--fw-medium)" }}>Field note</strong>
        </Toggle>
      </div>
      <div style={{ maxWidth: 460 }}>
        <Toggle
          id="preference-toggle"
          appearance="preference"
          pressed={pref}
          onPressedChange={setPref}
        >
          <span
            style={{
              width: 40,
              height: 40,
              border: "1px solid currentColor",
              borderRadius: "50%",
              display: "grid",
              placeItems: "center",
            }}
            aria-hidden="true"
          >
            <Icon name={pref ? "check" : "pin"} />
          </span>
          <span style={{ minWidth: 0, display: "grid", gap: "var(--s-1)" }}>
            <strong style={{ fontWeight: "var(--fw-medium)" }}>Keep at top</strong>
            <span style={{ fontSize: "var(--fs-meta)", fontWeight: "var(--fw-regular)", opacity: 0.85 }}>
              Pin this note to your notebook.
            </span>
          </span>
          <span style={{ fontSize: "var(--fs-caps)", whiteSpace: "nowrap", opacity: 0.8 }}>
            {pref ? "On" : "Off"}
          </span>
        </Toggle>
      </div>
    </>
  );
}
