import { Spinner } from "@/registry/cojeev/ui/spinner";

export default function Specimen() {
  return (
    <div style={{ display: "flex", flexWrap: "wrap", gap: 40, padding: "16px 32px" }}>
      <Spinner />
      <Spinner variant="point" />
      <Spinner appearance="orbit" />
      <Spinner appearance="relay" label="Loading notes" />
      <Spinner paused />
    </div>
  );
}
