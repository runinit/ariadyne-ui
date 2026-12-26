import { useState } from "react";
import { Button } from "@/registry/cojeev/ui/button";
import { InviteCard } from "@/registry/cojeev/ui/invite-card";
import type { OrganismAction } from "@/registry/cojeev/ui/organism-composition";
import { Meta } from "@/registry/cojeev/ui/typography";

export default function Specimen() {
  const [assembled, setAssembled] = useState(true);
  const [receipt, setReceipt] = useState(
    "A fictional open-studio invitation. Your response stays in this preview.",
  );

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
      <div style={{ display: "flex", alignItems: "center", gap: 8, flexWrap: "wrap" }}>
        <Button
          id="toggle-assembled"
          variant="outline"
          size="sm"
          style={{ minWidth: 96 }}
          aria-pressed={!assembled}
          onClick={() => setAssembled((value) => !value)}
        >
          {assembled ? "Scatter" : "Assemble"}
        </Button>
      </div>

      <InviteCard
        id="invite-card-specimen"
        assembled={assembled}
        name="An afternoon of making"
        description="Bring a small idea. Leave with a little momentum."
        inviteDate="Friday"
        inviteTime="15:00–16:00"
        inviteLocation="Studio room · online"
        participants={[
          { name: "Mira", initials: "MK" },
          { name: "Theo", initials: "TN" },
          { name: "Asha", initials: "AS" },
        ]}
        onAction={(event: OrganismAction) => {
          setReceipt(
            event.value === "yes" || event.checked === true
              ? "Marked as attending in this local preview."
              : event.value === "no" || event.checked === false
                ? "Marked as unable to attend in this local preview."
                : "Your response changed in this local preview.",
          );
        }}
      />

      <Meta data-example-receipt="invite-card">{receipt}</Meta>
    </div>
  );
}
