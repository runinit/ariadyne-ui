import * as React from "react";
import {
  Popover,
  PopoverAnchor,
  PopoverClose,
  PopoverContent,
  PopoverPortal,
  PopoverTrigger,
} from "@/registry/cojeev/ui/popover";

export default function Specimen() {
  const row = { display: "flex", flexWrap: "wrap", gap: 16, alignItems: "center" } as const;
  const triggerStyle = {
    padding: "8px 14px",
    border: "1px solid var(--v-border)",
    borderRadius: "var(--r-md)",
    background: "var(--v-surface)",
    color: "var(--v-text)",
    cursor: "pointer",
  } as const;
  const closeStyle = {
    marginTop: 12,
    padding: "6px 12px",
    border: "1px solid var(--v-border)",
    borderRadius: "var(--r-md)",
    background: "var(--v-surface)",
    color: "var(--v-text)",
    cursor: "pointer",
  } as const;
  return (
    <div style={row}>
      <Popover>
        <PopoverTrigger id="open" style={triggerStyle}>Open popover</PopoverTrigger>
        <PopoverPortal>
          <PopoverContent aria-label="Project details">
            <h3 style={{ margin: "0 0 6px", fontSize: 15, fontWeight: 600 }}>Project details</h3>
            <p style={{ margin: 0, color: "var(--v-text-2)", fontSize: 14 }}>Quick settings anchored next to the trigger.</p>
            <PopoverClose id="close" style={closeStyle}>Done</PopoverClose>
          </PopoverContent>
        </PopoverPortal>
      </Popover>
      <Popover>
        <PopoverTrigger id="side-top" style={triggerStyle}>Top end</PopoverTrigger>
        <PopoverContent side="top" align="end" sideOffset={10}>
          <h3 style={{ margin: "0 0 6px", fontSize: 15, fontWeight: 600 }}>Above trigger</h3>
          <p style={{ margin: 0, color: "var(--v-text-2)", fontSize: 14 }}>Aligned to the trailing edge.</p>
        </PopoverContent>
      </Popover>
      <Popover>
        <div style={{ display: "inline-flex", alignItems: "center", gap: 8 }}>
          <PopoverAnchor style={{ padding: "4px 8px", border: "1px dashed var(--v-border)", borderRadius: "var(--r-sm)", fontSize: 13 }}>Anchor</PopoverAnchor>
          <PopoverTrigger id="anchored" style={triggerStyle}>Anchored</PopoverTrigger>
        </div>
        <PopoverContent>
          <p style={{ margin: 0, fontSize: 14 }}>Anchored to the dashed badge.</p>
        </PopoverContent>
      </Popover>
      <Popover>
        <PopoverTrigger id="edge" style={{ marginLeft: "auto", ...triggerStyle }}>Edge</PopoverTrigger>
        <PopoverContent side="right" align="start" collisionPadding={12}>
          <h3 style={{ margin: "0 0 6px", fontSize: 15, fontWeight: 600 }}>Edge panel</h3>
          <p style={{ margin: 0, color: "var(--v-text-2)", fontSize: 14 }}>Flips inward when near the viewport edge.</p>
        </PopoverContent>
      </Popover>
    </div>
  );
}
