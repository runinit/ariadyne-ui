import * as React from "react";
import { Dropzone } from "@/registry/cojeev/ui/dropzone";

export default function Specimen() {
  return (
    <div style={{ display: "grid", gridTemplateColumns: "repeat(auto-fit,minmax(280px,1fr))", gap: 8 }}>
      <Dropzone id="default" />
      <Dropzone id="filtered" variant="compact" accept="image/*,.pdf,.txt" maxSize={1024 * 1024} />
      <Dropzone id="single" variant="compact" multiple={false} />
      <Dropzone id="disabled" variant="compact" disabled />
    </div>
  );
}
