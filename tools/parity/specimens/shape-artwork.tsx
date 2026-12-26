import * as React from "react";
import { ShapeArtworkExample } from "@/components/examples/shape-artwork";

export default function Specimen() {
  const [outline, setOutline] = React.useState(false);
  return (
    <div id="artwork-demo" style={{ maxHeight: 820, overflow: "auto", width: "100%", minWidth: 0 }}>
      <button id="artwork-outline" type="button" aria-pressed={outline} onClick={() => setOutline(!outline)}>
        Outline
      </button>
      <ShapeArtworkExample variant={outline ? "outline" : "default"} />
    </div>
  );
}
