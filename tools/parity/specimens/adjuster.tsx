import * as React from "react";
import { Adjuster, MotionControls } from "@/registry/cojeev/ui/adjuster";

export default function Specimen() {
  const [preview, setPreview] = React.useState(true);
  return (
    <div style={{ width: "100%", maxWidth: 680, minWidth: 0, maxHeight: 720, overflow: "auto" }}>
      <Adjuster id="editor" defaultOpen={false} />
      <button id="toggle-preview" type="button" style={{ marginBlock: 12 }} onClick={() => setPreview(!preview)}>
        {preview ? "Hide preview" : "Show preview"}
      </button>
      <MotionControls id="selection" showPreview={preview} />
    </div>
  );
}
