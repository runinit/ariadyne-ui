import * as React from "react";
import { ScrollOrganism } from "@/registry/cojeev/ui/scroll-organism";
import { Body } from "@/registry/cojeev/ui/typography";

export default function Specimen() {
  return (
    <div style={{ position: "relative", minHeight: 300, padding: 24 }}>
      <Body>Scroll this page. The organism follows native scroll with a softly changing silhouette. Motion Off leaves it still.</Body>
      <ScrollOrganism style={{ position: "absolute", top: "50%", right: "15%", opacity: .8 }} travel={20} />
    </div>
  );
}
