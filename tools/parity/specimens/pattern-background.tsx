import * as React from "react";
import {
  PatternBackground,
  type PatternBackgroundVariant,
} from "@/registry/cojeev/ui/pattern-background";

const VARIANTS: Array<[PatternBackgroundVariant, string]> = [
  ["dots", "Dots"],
  ["grid", "Grid"],
  ["contours", "Contours"],
  ["weave", "Weave"],
  ["pebbles", "Pebbles"],
  ["sunwash", "Sunwash"],
  ["folds", "Folds"],
  ["sprouts", "Sprouts"],
  ["none", "None"],
];

export default function Specimen() {
  return (
    <div
      style={{
        display: "grid",
        gridTemplateColumns: "repeat(3, minmax(0, 1fr))",
        gap: 12,
        width: "100%",
        minWidth: 0,
      }}
    >
      {VARIANTS.map(([variant, label]) => (
        <div
          key={label}
          id={`pb-${variant}`}
          style={{
            position: "relative",
            isolation: "isolate",
            display: "grid",
            placeItems: "center",
            height: 96,
            borderRadius: 16,
            border: "1px solid var(--v-border)",
            background: "var(--v-surface)",
            overflow: "hidden",
            minWidth: 0,
          }}
        >
          <PatternBackground variant={variant} spacing={20} opacity={0.22} />
          <span
            style={{
              fontSize: 13,
              fontWeight: 500,
              color: "var(--v-text)",
              background: "var(--v-surface)",
              padding: "2px 8px",
              borderRadius: 999,
            }}
          >
            {label}
          </span>
        </div>
      ))}
    </div>
  );
}
