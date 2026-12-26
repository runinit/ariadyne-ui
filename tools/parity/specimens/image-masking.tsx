import * as React from "react";
import { Button } from "@/registry/cojeev/ui/button";
import { ImageMasking } from "@/registry/cojeev/ui/image-masking";
import {
  signatureShapePaths,
  type SignatureShapeName,
} from "@/registry/cojeev/lib/signature-shapes";

const SHAPES = ["clover-soft", "daisy-12", "pebble-soft"] as const;

const STUDIO_IMAGE = (() => {
  const first = Object.entries(signatureShapePaths)[0];
  const [name, path] = first;
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 120 150"><rect width="120" height="150" fill="#F5B8DB"/><path transform="translate(10 25)" d="${path}" fill="#FBF4E6" stroke="#111" stroke-width=".7"/></svg>`;
  return {
    alt: `${name.replaceAll("-", " ")} shape study`,
    src: `data:image/svg+xml,${encodeURIComponent(svg)}`,
  };
})();

export default function Specimen() {
  const [shape, setShape] = React.useState<SignatureShapeName>("clover-soft");

  return (
    <div style={{ display: "grid", gap: 20, width: "100%" }}>
      <div
        style={{
          display: "grid",
          gridTemplateColumns: "repeat(auto-fit,minmax(220px,1fr))",
          gap: 20,
          width: "100%",
        }}
      >
        <ImageMasking
          id="mask-demo"
          src={STUDIO_IMAGE.src}
          alt={STUDIO_IMAGE.alt}
          shape={shape}
          method="mask"
          caption="CSS mask method."
        />
        <ImageMasking
          id="clip-demo"
          src={STUDIO_IMAGE.src}
          alt={STUDIO_IMAGE.alt}
          shape={shape}
          method="clip"
          caption="SVG clip path method."
        />
      </div>
      <div style={{ display: "flex", flexWrap: "wrap", justifyContent: "center", gap: 10 }}>
        {SHAPES.map((candidate) => (
          <Button
            key={candidate}
            size="sm"
            variant="secondary"
            aria-pressed={shape === candidate ? "true" : "false"}
            onClick={() => setShape(candidate)}
          >
            {candidate.replaceAll("-", " ")}
          </Button>
        ))}
      </div>
    </div>
  );
}
