import * as React from "react";
import { Kbd } from "@/registry/cojeev/ui/kbd";

export default function Specimen() {
  const row = { display: "flex", flexWrap: "wrap", gap: 8, alignItems: "center", marginBottom: 16 } as const;
  return (
    <>
      <p style={{ margin: "0 0 16px", fontSize: 14, lineHeight: 1.6 }}>
        {"Open search with "}
        <Kbd id="kbd-cmd">⌘</Kbd>
        {" "}
        <Kbd>K</Kbd>
        {". Use "}
        <Kbd>Esc</Kbd>
        {" to close it."}
      </p>
      <div style={row}>
        <Kbd id="kbd-ctrl">Ctrl</Kbd>
        <span style={{ fontSize: 12 }}>+</span>
        <Kbd>Shift</Kbd>
        <span style={{ fontSize: 12 }}>+</span>
        <Kbd>P</Kbd>
        <span style={{ marginInline: 8, fontSize: 12 }}>·</span>
        <Kbd>Enter</Kbd>
        <Kbd>Tab</Kbd>
        <Kbd>Space</Kbd>
        <Kbd>↑</Kbd>
        <Kbd>↓</Kbd>
      </div>
      <div style={row}>
        <Kbd id="kbd-as-span" as="span">As span</Kbd>
        <Kbd className="custom-kbd" style={{ letterSpacing: "0.06em" }}>Option</Kbd>
        <Kbd aria-label="Delete key">⌫</Kbd>
      </div>
    </>
  );
}
