import { Button } from "@/registry/cojeev/ui/button";
import {
  Empty,
  EmptyDescription,
  EmptyState,
  EmptyStateDescription,
  EmptyStateTitle,
  EmptyTitle,
} from "@/registry/cojeev/ui/empty";

export default function Specimen() {
  return (
    <div style={{ display: "grid", gap: 12, width: "100%", minWidth: 0 }}>
      <div style={{ display: "grid", gridTemplateColumns: "repeat(auto-fit,minmax(220px,1fr))", gap: 12, width: "100%", minWidth: 0 }}>
        <Empty>
          <EmptyTitle>Room for your first idea</EmptyTitle>
          <EmptyDescription>Add a note to start collecting what matters.</EmptyDescription>
        </Empty>
        <Empty className="v-card">
          <EmptyTitle>Saved as a card</EmptyTitle>
          <EmptyDescription>Combines empty spacing with the card surface.</EmptyDescription>
          <Button id="empty-action" size="sm">Create a note</Button>
        </Empty>
      </div>
      <div style={{ display: "grid", gridTemplateColumns: "repeat(2,minmax(0,1fr))", gap: 10, width: "100%", minWidth: 0 }}>
        <EmptyState>
          <EmptyStateTitle>Default</EmptyStateTitle>
          <EmptyStateDescription>Nothing has been saved here yet.</EmptyStateDescription>
        </EmptyState>
        <EmptyState variant="partial">
          <EmptyStateTitle>Partial</EmptyStateTitle>
          <EmptyStateDescription>Some notes are still loading.</EmptyStateDescription>
        </EmptyState>
        <EmptyState variant="error">
          <EmptyStateTitle>Error</EmptyStateTitle>
          <EmptyStateDescription>Could not load notes right now.</EmptyStateDescription>
        </EmptyState>
        <EmptyState variant="filtered">
          <EmptyStateTitle>Filtered</EmptyStateTitle>
          <EmptyStateDescription>Try another search.</EmptyStateDescription>
        </EmptyState>
      </div>
    </div>
  );
}
