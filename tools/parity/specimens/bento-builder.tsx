import * as React from "react";
import { BentoBuilder } from "@/registry/cojeev/ui/bento-builder";
import type { BentoLayout } from "@/registry/cojeev/lib/bento-layout";

const COMPACT_LAYOUT: BentoLayout = {
  columns: 4,
  rows: 2,
  seed: 7,
  tiles: [
    { id: "a", x: 0, y: 0, width: 2, height: 2, label: "First" },
    { id: "b", x: 2, y: 0, width: 2, height: 1, label: "Second" },
    { id: "c", x: 2, y: 1, width: 2, height: 1, label: "Third" },
  ],
};

export default function Specimen() {
  return (
    <div style={{ width: "100%" }}>
      <BentoBuilder id="bento-builder-main" initialLayout={COMPACT_LAYOUT} />
    </div>
  );
}
