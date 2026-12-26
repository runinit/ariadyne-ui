import { useState } from "react";
import { AnimatePresence } from "motion/react";
import { AssemblyPart } from "@/registry/cojeev/ui/assembly-part";
import { Button } from "@/registry/cojeev/ui/button";
import { Icon } from "@/registry/cojeev/ui/icon";

export default function Specimen() {
  const [wide, setWide] = useState(false);
  const [presses, setPresses] = useState(0);
  const [settled, setSettled] = useState(false);
  const [exited, setExited] = useState(false);

  return (
    <div style={{ display: "grid", gap: 12, width: "100%", maxWidth: 340, minWidth: 0 }}>
      <div style={{ display: "flex", alignItems: "center", gap: 8, flexWrap: "wrap" }}>
        <Button
          id="reshape-btn"
          variant="secondary"
          size="sm"
          onClick={() => {
            setSettled(false);
            setWide((value) => !value);
          }}
        >
          Reshape button
        </Button>
        <Button
          id="exit-btn"
          variant="outline"
          size="sm"
          onClick={() => setExited((value) => !value)}
        >
          {exited ? "Restore part" : "Exit part"}
        </Button>
        <span
          id="state-readout"
          style={{
            fontSize: "var(--fs-small)",
            color: "var(--v-text-2)",
            fontVariantNumeric: "tabular-nums",
          }}
        >
          {wide ? `Wide · ${presses}` : `Shape · ${presses}`}
        </span>
      </div>

      <div style={{ position: "relative", height: 110, width: "100%" }}>
        <AssemblyPart
          identity="example-button"
          rect={
            wide
              ? { x: 12, y: 30, width: 212, height: 48, rotate: 0 }
              : { x: 12, y: 18, width: 76, height: 76, rotate: -12 }
          }
          contour={wide ? "rounded" : "clover-soft"}
          release={wide && settled}
          interactive={settled}
          onRest={() => setSettled(true)}
        >
          <Button
            id="native-btn"
            variant="accent"
            aria-label={`Press count: ${presses}`}
            onClick={() => setPresses((count) => count + 1)}
          >
            <span
              className="v-assembly-content"
              style={{ display: "inline-flex", alignItems: "center", gap: 6 }}
            >
              <Icon name="star" />
              {presses}
            </span>
          </Button>
        </AssemblyPart>
      </div>

      <div style={{ position: "relative", height: 80, width: "100%" }}>
        <AssemblyPart
          identity="tone-pink"
          rect={{ x: 4, y: 8, width: 64, height: 64, rotate: 0 }}
          contour="daisy-12"
          tone="pink"
          immediate
          interactive={false}
        >
          <div><span className="v-assembly-content">Pink</span></div>
        </AssemblyPart>
        <AssemblyPart
          identity="tone-blue"
          rect={{ x: 82, y: 8, width: 64, height: 64, rotate: 0 }}
          contour="scalloped-square"
          tone="blue"
          immediate
          interactive={false}
        >
          <div><span className="v-assembly-content">Blue</span></div>
        </AssemblyPart>
        <AssemblyPart
          identity="tone-olive"
          rect={{ x: 160, y: 8, width: 64, height: 64, rotate: 0 }}
          contour="circle"
          tone="olive"
          immediate
          interactive={false}
        >
          <div><span className="v-assembly-content">Olive</span></div>
        </AssemblyPart>
        <AssemblyPart
          identity="tone-yellow"
          rect={{ x: 238, y: 8, width: 64, height: 64, rotate: 0 }}
          contour="rounded"
          tone="yellow"
          immediate
          interactive={false}
        >
          <div><span className="v-assembly-content">Gold</span></div>
        </AssemblyPart>
      </div>

      <div style={{ position: "relative", height: 72, width: "100%" }}>
        <AssemblyPart
          identity="released-part"
          rect={{ x: 4, y: 14, width: 108, height: 44, rotate: 0 }}
          contour="rounded"
          release
        >
          <Button id="released-btn" variant="secondary" size="sm">
            <span className="v-assembly-content">Released</span>
          </Button>
        </AssemblyPart>
        <AssemblyPart
          identity="hidden-content"
          rect={{ x: 124, y: 8, width: 72, height: 56, rotate: 0 }}
          contour="ribbon-soft"
          tone="blue"
          reveal={false}
          interactive={false}
          immediate
        >
          <div><span className="v-assembly-content">Hidden</span></div>
        </AssemblyPart>
        <AnimatePresence>
          {!exited && (
            <AssemblyPart
              key="exit-demo"
              identity="exit-demo"
              rect={{ x: 208, y: 8, width: 92, height: 56, rotate: 0 }}
              from={{ x: 224, y: 16, width: 52, height: 40, rotate: 12 }}
              fromContour="petal-7"
              contour="petal-7"
              tone="olive"
              duration={0.6}
              interactive={false}
            >
              <div><span className="v-assembly-content">Exit</span></div>
            </AssemblyPart>
          )}
        </AnimatePresence>
      </div>
    </div>
  );
}
