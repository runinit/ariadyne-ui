import * as React from "react";
import { Button } from "@/registry/cojeev/ui/button";
import {
  HoverCard,
  HoverCardContent,
  HoverCardPortal,
  HoverCardTrigger,
} from "@/registry/cojeev/ui/hover-card";

export default function Specimen() {
  const row = { display: "flex", flexWrap: "wrap", gap: 16, alignItems: "center" } as const;
  const plainTrigger = {
    display: "inline-flex",
    alignItems: "center",
    padding: "8px 14px",
    border: "1px solid var(--v-border)",
    borderRadius: "var(--r-md)",
    background: "var(--v-surface)",
    color: "var(--v-text)",
    textDecoration: "none",
    cursor: "pointer",
    minHeight: 44,
  } as const;
  const initialsBadge = {
    width: 40,
    height: 40,
    borderRadius: 999,
    background: "var(--v-pink)",
    color: "var(--v-on-ink)",
    display: "inline-flex",
    alignItems: "center",
    justifyContent: "center",
    fontFamily: "var(--font-display)",
    fontSize: "var(--fs-small)",
    flexShrink: 0,
  } as const;
  return (
    <div style={row}>
      <HoverCard>
        <HoverCardTrigger id="hc-plain" href="#plain" style={plainTrigger}>Plain</HoverCardTrigger>
        <HoverCardContent side="bottom" align="start" sideOffset={8}>
          Make a little room for quiet previews.
        </HoverCardContent>
      </HoverCard>
      <HoverCard>
        <HoverCardTrigger asChild>
          <Button id="hc-identity" variant="secondary">Identity</Button>
        </HoverCardTrigger>
        <HoverCardPortal>
          <HoverCardContent appearance="identity" side="bottom" align="start" aria-label="Identity preview">
            <div className="v-hovercard-detail">
              <div className="v-hovercard-detail__top">
                <span style={initialsBadge}>MS</span>
                <div>
                  <h3>Mira Sen</h3>
                  <span className="v-hovercard-detail__meta">Design · Sample author</span>
                </div>
              </div>
              <p>Collecting useful little discoveries about type, motion and everyday interfaces.</p>
              <div className="v-hovercard-detail__footer">
                <span className="v-hovercard-detail__meta">12 sample notes</span>
                <span className="v-hovercard-detail__meta">Local preview</span>
              </div>
            </div>
          </HoverCardContent>
        </HoverCardPortal>
      </HoverCard>
      <HoverCard>
        <HoverCardTrigger asChild>
          <Button id="hc-preview" variant="secondary">Preview</Button>
        </HoverCardTrigger>
        <HoverCardContent appearance="preview" side="bottom" align="start" aria-label="Excerpt preview">
          <div className="v-hovercard-detail">
            <span className="v-hovercard-detail__meta">Excerpt · 01 / 12</span>
            <h3>Make room for the small things.</h3>
            <p className="v-hovercard-detail__excerpt">
              A useful interface does not need to shout. One considered detail can make the next step feel obvious.
            </p>
            <div className="v-hovercard-detail__footer">
              <span className="v-hovercard-detail__meta">12 sample notes</span>
              <span className="v-hovercard-detail__meta">Local preview</span>
            </div>
          </div>
        </HoverCardContent>
      </HoverCard>
      <HoverCard>
        <HoverCardTrigger asChild>
          <Button id="hc-media" variant="secondary">Media</Button>
        </HoverCardTrigger>
        <HoverCardContent appearance="media" side="bottom" align="start" aria-label="Media preview">
          <div className="v-hovercard-detail">
            <svg
              className="v-hovercard-detail__art"
              viewBox="0 0 320 160"
              role="img"
              aria-label="An abstract notebook study with a pink flower and a winding ink line"
            >
              <rect width="320" height="160" fill="var(--v-blue-soft)" />
              <path d="M-10 150Q70 40 160 112T340 30V170H-10Z" fill="var(--v-olive-soft)" />
              <path d="M75 90C39 87 38 55 65 47C58 12 98 1 109 30C140 10 161 44 138 63C169 82 146 115 121 99C107 133 72 119 75 90Z" fill="var(--v-pink)" />
              <path d="M28 131C104 59 169 160 280 35" stroke="var(--v-text)" strokeWidth="2" fill="none" />
              <circle cx="248" cy="51" r="7" fill="var(--v-yellow)" />
            </svg>
            <h3>A little field study</h3>
            <p>Authored shapes, one ink line and room to breathe.</p>
          </div>
        </HoverCardContent>
      </HoverCard>
      <HoverCard>
        <HoverCardTrigger id="hc-inline" href="#inline" style={plainTrigger}>Inline</HoverCardTrigger>
        <HoverCardContent portal={false} side="bottom" align="start" sideOffset={8}>
          Rendered inline without top layer.
        </HoverCardContent>
      </HoverCard>
      <HoverCard openDelay={0} closeDelay={0}>
        <HoverCardTrigger id="hc-instant" href="#instant" style={plainTrigger}>Instant</HoverCardTrigger>
        <HoverCardContent side="bottom" align="start" sideOffset={8}>
          Opens immediately with zero delay.
        </HoverCardContent>
      </HoverCard>
      <HoverCard>
        <HoverCardTrigger id="hc-edge" href="#edge" style={{ marginLeft: "auto", ...plainTrigger }}>Edge</HoverCardTrigger>
        <HoverCardContent appearance="preview" side="right" collisionPadding={12} aria-label="Edge preview">
          <div className="v-hovercard-detail">
            <span className="v-hovercard-detail__meta">Collision check</span>
            <h3>Flips inward near the edge.</h3>
            <p>Stays inside the viewport with comfortable padding.</p>
          </div>
        </HoverCardContent>
      </HoverCard>
    </div>
  );
}
