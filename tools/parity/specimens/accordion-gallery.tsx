import * as React from "react";
import { AccordionGalleryExample } from "@/components/examples/reference-galleries";

export default function Specimen() {
  const [vertical, setVertical] = React.useState(false);
  return (
    <>
      <button type="button" id="gallery-vertical" aria-pressed={vertical} onClick={() => setVertical(!vertical)}>
        Vertical
      </button>
      <AccordionGalleryExample variant={vertical ? "vertical" : "horizontal"} />
    </>
  );
}
