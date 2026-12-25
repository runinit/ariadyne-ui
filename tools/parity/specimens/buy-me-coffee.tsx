import * as React from "react";
import { BuyMeCoffee } from "@/registry/cojeev/ui/buy-me-coffee";

export default function Specimen() {
  return (
    <div style={{ display: "flex", flexWrap: "wrap", gap: 16 }}>
      <BuyMeCoffee id="primary" href="https://example.com/support" />
      <BuyMeCoffee
        href="/about#support"
        tone="pink"
        title="Buy a sketch."
        description="Keep small tools independent."
        actionLabel="Back the studio"
      />
      <BuyMeCoffee href="javascript:alert(1)" tone="blue" />
    </div>
  );
}
