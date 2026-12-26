import { Icon } from "@/registry/cojeev/ui/icon";
import { Marker } from "@/registry/cojeev/ui/marker";

export default function Specimen() {
  return (
    <div style={{ display: "grid", gap: 12, width: "100%", minWidth: 0 }}>
      <Marker id="marker-default">
        <Icon name="check" />
        {"Updated a moment ago"}
      </Marker>
      <Marker id="marker-ok" variant="ok">
        <Icon name="check" />
        {"All changes saved"}
      </Marker>
      <Marker id="marker-danger" variant="danger">
        <Icon name="check" />
        {"Connection needs attention"}
      </Marker>
      <Marker id="marker-text">Today</Marker>
      <Marker id="marker-as-p" variant="ok" as="p">
        Saved as paragraph
      </Marker>
      <Marker id="marker-long">
        Synced earlier today across three workspaces
      </Marker>
    </div>
  );
}
