import * as React from "react";
import { ItemAdornment } from "@/registry/cojeev/ui/item-adornment";
import { Icon, loadLucideIcons } from "@/registry/cojeev/ui/icon";

await loadLucideIcons();

const identities = [
  "Create project",
  "Save document",
  "Share link",
  "Open settings",
  "Visit GitHub",
];

export default function Specimen() {
  const row = { display: "flex", flexWrap: "wrap", gap: 14, alignItems: "center", marginBottom: 18 } as const;
  const tile = { display: "flex", flexDirection: "column", alignItems: "center", gap: 6, width: 82, textAlign: "center" } as const;
  const label = { fontSize: 11, lineHeight: 1.25, color: "var(--v-text-3)" } as const;
  const emptyBox = { display: "inline-grid", placeItems: "center", width: 30, height: 30, border: "1px dashed var(--v-border)", borderRadius: 8 } as const;

  return (
    <>
      <div style={row}>
        {identities.map((identity) => (
          <span key={identity} style={tile}>
            <ItemAdornment identity={identity} />
            <span style={label}>{identity}</span>
          </span>
        ))}
      </div>
      <div style={row}>
        <span style={tile}>
          <ItemAdornment identity="Save document" size="sm" />
          <span style={label}>sm</span>
        </span>
        <span style={tile}>
          <ItemAdornment identity="Save document" />
          <span style={label}>default</span>
        </span>
        <span style={tile}>
          <ItemAdornment identity="Save document" size="lg" />
          <span style={label}>lg</span>
        </span>
        <span style={tile}>
          <ItemAdornment
            identity="explicit"
            value={{ shape: "clover-soft", color: "blue", icon: "save" }}
          />
          <span style={label}>clover blue</span>
        </span>
        <span style={tile}>
          <ItemAdornment
            identity="custom-color"
            value={{ shape: "cloud-3", color: "#3b3556", foreground: "#ffffff", icon: "zap" }}
          />
          <span style={label}>custom color</span>
        </span>
      </div>
      <div style={row}>
        <span style={tile}>
          <ItemAdornment
            identity="Share link"
            value={{ shape: "daisy-12", color: "pink", icon: "sparkles" }}
          />
          <span style={label}>both</span>
        </span>
        <span style={tile}>
          <ItemAdornment
            identity="Share link"
            value={{ shape: "cushion", color: "olive", showIcon: false }}
          />
          <span style={label}>shape only</span>
        </span>
        <span style={tile}>
          <ItemAdornment
            identity="Share link"
            value={{ icon: "leaf", showBackground: false }}
          />
          <span style={label}>icon only</span>
        </span>
        <span style={tile} data-disabled="true">
          <ItemAdornment identity="Open settings" />
          <span style={label}>disabled</span>
        </span>
        <span style={tile}>
          <ItemAdornment identity="custom" value={<Icon name="github" />} />
          <span style={label}>custom</span>
        </span>
        <span style={tile}>
          <span style={emptyBox}>
            <ItemAdornment identity="none" value="none" />
          </span>
          <span style={label}>none</span>
        </span>
      </div>
    </>
  );
}
