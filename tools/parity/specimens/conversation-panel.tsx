import { ConversationPanel } from "@/registry/cojeev/ui/conversation-panel";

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
      <ConversationPanel />
    </div>
  );
}
