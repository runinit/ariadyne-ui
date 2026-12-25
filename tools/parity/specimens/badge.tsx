import * as React from "react";
import { Badge, BadgeIndicator, type BadgeProps } from "@/registry/cojeev/ui/badge";

const variants: Array<[NonNullable<BadgeProps["variant"]>, string]> = [
  ["default", "Default"],
  ["pink", "Pink"],
  ["yellow", "Warn"],
  ["olive", "Ok"],
  ["blue", "Info"],
  ["ink", "Ink"],
  ["cream", "Cream"],
  ["pink-soft", "Pink soft"],
  ["yellow-soft", "Yellow soft"],
  ["olive-soft", "Olive soft"],
  ["blue-soft", "Blue soft"],
  ["danger", "Danger"],
  ["pending", "Pending"],
  ["count", "42"],
  ["dashed", "Draft"],
  ["caps", "Meta"],
  ["test", "Test"],
  ["live", "Live"],
];

export default function Specimen() {
  const row = { display: "flex", flexWrap: "wrap", gap: 10, alignItems: "center", marginBottom: 16 } as const;
  return (
    <>
      <div style={row}>
        {variants.map(([variant, label]) => (
          <Badge key={variant} variant={variant}>
            {(variant === "live" || variant === "pending") && <BadgeIndicator />}
            {label}
          </Badge>
        ))}
      </div>
      <div style={row}>
        <Badge size="sm">Small</Badge>
        <Badge>Default</Badge>
        <Badge size="lg">Large</Badge>
        <Badge variant="dashed" size="sm">Dashed sm</Badge>
        <Badge variant="count" size="lg">9</Badge>
      </div>
      <div style={row}>
        <Badge id="stamp" variant="pink-soft" appearance="stamp">Reviewed</Badge>
        <Badge variant="blue-soft" appearance="tag">Filing</Badge>
        <Badge variant="ink" appearance="counter">14</Badge>
        <Badge variant="olive-soft" appearance="stamp" radius="square">Sharp</Badge>
      </div>
    </>
  );
}
