import * as React from "react";
import { Button } from "@/registry/cojeev/ui/button";
import { Icon } from "@/registry/cojeev/ui/icon";
import { LinearModal } from "@/registry/cojeev/ui/linear-modal";

const STUDY_IMAGE =
  "data:image/svg+xml,%3Csvg%20xmlns%3D%22http%3A%2F%2Fwww.w3.org%2F2000%2Fsvg%22%20viewBox%3D%220%200%20800%20600%22%3E%3Crect%20width%3D%22800%22%20height%3D%22600%22%20fill%3D%22%23aec9d1%22%2F%3E%3Cpath%20d%3D%22M0%20470Q180%20150%20370%20380T800%20290V600H0%22%20fill%3D%22%23a7b974%22%2F%3E%3Ccircle%20cx%3D%22500%22%20cy%3D%22210%22%20r%3D%22154%22%20fill%3D%22%23edacc6%22%2F%3E%3Ccircle%20cx%3D%22140%22%20cy%3D%2290%22%20r%3D%2290%22%20fill%3D%22%23f1d58d%22%2F%3E%3Cpath%20d%3D%22M50%20500Q270%2030%20710%20480M30%20550Q330%2090%20750%20530%22%20fill%3D%22none%22%20stroke%3D%22%2325332d%22%20stroke-width%3D%223%22%2F%3E%3Cpath%20d%3D%22M500%20110v200M400%20210h200%22%20stroke%3D%22%2325332d%22%20stroke-width%3D%222%22%2F%3E%3C%2Fsvg%3E";

export default function Specimen() {
  const [variant, setVariant] = React.useState<"card" | "compact" | "centered">("card");
  const [saved, setSaved] = React.useState(false);

  return (
    <div style={{ display: "grid", gap: 16, justifyItems: "start", width: "100%" }}>
      <div style={{ display: "flex", flexWrap: "wrap", gap: 8, alignItems: "center" }}>
        <Button
          id="variant-card"
          size="sm"
          variant={variant === "card" ? "default" : "secondary"}
          aria-pressed={variant === "card"}
          onClick={() => setVariant("card")}
        >
          Card
        </Button>
        <Button
          id="variant-compact"
          size="sm"
          variant={variant === "compact" ? "default" : "secondary"}
          aria-pressed={variant === "compact"}
          onClick={() => setVariant("compact")}
        >
          Compact
        </Button>
        <Button
          id="variant-centered"
          size="sm"
          variant={variant === "centered" ? "default" : "secondary"}
          aria-pressed={variant === "centered"}
          onClick={() => setVariant("centered")}
        >
          Centered
        </Button>
      </div>
      <LinearModal
        title="Room for good ideas"
        eyebrow="Notebook study ·01"
        description="A quiet place to collect, connect and continue."
        src={STUDY_IMAGE}
        alt="Pink sun and olive hills crossed by fine ink contours"
        variant={variant}
      >
        <p>Some ideas arrive as fragments. Give them somewhere to land, and a small thread to follow back.</p>
        <p>One clear subject. Two fine lines. Enough space for the next thought.</p>
        <div style={{ display: "flex", gap: 16, alignItems: "center", flexWrap: "wrap", padding: "12px 0" }}>
          <Button
            id="keep-study"
            variant="accent"
            aria-pressed={saved}
            onClick={() => setSaved((current) => !current)}
          >
            <Icon name="bookmark" />
            {saved ? "Remove study" : "Keep this study"}
          </Button>
          <span role="status">
            {saved ? "Kept locally in this example." : "A local notebook study."}
          </span>
        </div>
      </LinearModal>
      <p
        id="study-status"
        role="status"
        style={{
          margin: 0,
          lineHeight: 1.5,
          color: "var(--v-text-2)",
          fontSize: "var(--fs-control)",
        }}
      >
        {saved
          ? "1 study kept. Your collection stays when you change the view."
          : "Open the study to keep it in this sample collection."}
      </p>
    </div>
  );
}
