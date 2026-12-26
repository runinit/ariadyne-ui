import { WorkSidePanel } from "@/registry/cojeev/ui/work-side-panel";

export default function Specimen() {
  return (
    <div
      style={{
        display: "grid",
        gap: 12,
        width: "100%",
        maxWidth: 440,
        minWidth: 0,
        marginInline: "auto",
      }}
    >
      <WorkSidePanel />
    </div>
  );
}
