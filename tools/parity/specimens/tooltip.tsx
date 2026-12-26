import * as React from "react";
import { Button } from "@/registry/cojeev/ui/button";
import { Icon } from "@/registry/cojeev/ui/icon";
import {
  Tooltip,
  TooltipContent,
  TooltipPortal,
  TooltipProvider,
  TooltipTrigger,
} from "@/registry/cojeev/ui/tooltip";

export default function Specimen() {
  const row = { display: "flex", flexWrap: "wrap", gap: 16, alignItems: "center" } as const;
  const plainTrigger = {
    padding: "8px 14px",
    border: "1px solid var(--v-border)",
    borderRadius: "var(--r-md)",
    background: "var(--v-surface)",
    color: "var(--v-text)",
    cursor: "pointer",
    minHeight: 44,
  } as const;
  return (
    <TooltipProvider delayDuration={200} skipDelayDuration={300}>
      <div style={row}>
        <Tooltip>
          <TooltipTrigger id="tip-plain" style={plainTrigger}>Plain</TooltipTrigger>
          <TooltipContent side="bottom" sideOffset={8}>
            Make a little room for ideas.
          </TooltipContent>
        </Tooltip>
        <Tooltip>
          <TooltipTrigger asChild>
            <Button id="tip-callout" variant="secondary">
              <Icon name="check" aria-hidden="true" />
              Save note
            </Button>
          </TooltipTrigger>
          <TooltipPortal>
            <TooltipContent appearance="callout" side="top" sideOffset={12}>
              Keep this note in the local preview.
            </TooltipContent>
          </TooltipPortal>
        </Tooltip>
        <Tooltip>
          <TooltipTrigger asChild>
            <Button id="tip-shortcut" variant="secondary">Shortcut</Button>
          </TooltipTrigger>
          <TooltipContent appearance="shortcut" side="top" sideOffset={12}>
            <span>Save this note</span>
            <kbd>⌘ / Ctrl S</kbd>
          </TooltipContent>
        </Tooltip>
        <Tooltip>
          <TooltipTrigger asChild>
            <Button id="tip-annotation" variant="secondary">Annotation</Button>
          </TooltipTrigger>
          <TooltipContent appearance="annotation" side="bottom" sideOffset={12}>
            <strong>One small detail</strong>Only this local example is updated.
          </TooltipContent>
        </Tooltip>
        <Tooltip>
          <TooltipTrigger id="tip-inline" style={plainTrigger}>Inline</TooltipTrigger>
          <TooltipContent portal={false} side="bottom" sideOffset={8}>
            Rendered inline without top layer.
          </TooltipContent>
        </Tooltip>
        <Tooltip>
          <TooltipTrigger id="tip-edge" style={{ marginLeft: "auto", ...plainTrigger }}>Edge</TooltipTrigger>
          <TooltipContent appearance="callout" side="right" collisionPadding={12}>
            Flips inward near the edge.
          </TooltipContent>
        </Tooltip>
      </div>
    </TooltipProvider>
  );
}
