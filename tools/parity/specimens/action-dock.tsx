import { useState } from "react";
import { ActionDock } from "@/registry/cojeev/ui/action-dock";

const plainTrigger = {
  minWidth: 96,
  padding: "6px 12px",
  border: "1px solid var(--v-border)",
  borderRadius: "var(--r-md)",
  background: "var(--v-surface)",
  color: "var(--v-text)",
  fontSize: 13,
  lineHeight: "18px",
  cursor: "pointer",
} as const;

export default function Specimen() {
  const [assembled, setAssembled] = useState(true);

  return (
    <div
      style={{
        display: "grid",
        gap: 12,
        width: "100%",
        maxWidth: 440,
        minWidth: 0,
        marginInline: "auto",
      }}
    >
      <div style={{ display: "flex", alignItems: "center", gap: 6, flexWrap: "wrap" }}>
        <button
          id="toggle-assembled"
          type="button"
          style={plainTrigger}
          aria-pressed={!assembled}
          onClick={() => setAssembled((value) => !value)}
        >
          {assembled ? "Scatter" : "Assemble"}
        </button>
      </div>

      <ActionDock assembled={assembled} />
    </div>
  );
}
