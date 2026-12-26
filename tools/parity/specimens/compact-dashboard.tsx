import { CompactDashboard } from "@/registry/cojeev/ui/compact-dashboard";
import { Meta } from "@/registry/cojeev/ui/typography";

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
      <Meta>Historical sample · use WorkSidePanel for a compact task list.</Meta>
      <CompactDashboard />
    </div>
  );
}
