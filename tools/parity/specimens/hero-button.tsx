import * as React from "react";
import { HeroButton } from "@/registry/cojeev/ui/hero-button";

export default function Specimen() {
  const stack = { display: "flex", flexDirection: "column", gap: 12 } as const;
  const row = { display: "flex", flexWrap: "wrap", gap: 10, alignItems: "center" } as const;
  return (
    <div style={stack}>
      <div style={row}>
        <HeroButton id="hero-main" size="sm">Start here</HeroButton>
        <HeroButton size="sm" shape="capsule">Capsule</HeroButton>
        <HeroButton size="sm" variant="accent">Accent</HeroButton>
        <HeroButton size="sm" variant="secondary">Secondary</HeroButton>
        <HeroButton size="sm" variant="outline">Outline</HeroButton>
        <HeroButton size="sm" variant="danger">Danger</HeroButton>
      </div>
      <div style={row}>
        <HeroButton size="default">Medium</HeroButton>
        <HeroButton size="lg">Large</HeroButton>
        <HeroButton size="sm" showArrow={false}>No arrow</HeroButton>
        <HeroButton id="hero-disabled" size="sm" disabled>Disabled</HeroButton>
        <HeroButton size="sm" loading>Loading</HeroButton>
        <HeroButton size="sm" variant="secondary" asChild>
          <a href="#go">Link</a>
        </HeroButton>
      </div>
      <div style={row}>
        <HeroButton size="sm" appearance="liquid">Liquid</HeroButton>
        <HeroButton size="sm" appearance="split-arrow">Split</HeroButton>
        <HeroButton size="sm" appearance="paper-fold">Fold</HeroButton>
        <HeroButton size="sm" appearance="pressed-key">Key</HeroButton>
        <HeroButton size="sm" appearance="ribbon">Ribbon</HeroButton>
        <HeroButton size="sm" appearance="ticket">Ticket</HeroButton>
        <HeroButton id="hero-seal" size="sm" appearance="seal">Seal</HeroButton>
        <HeroButton size="sm" appearance="ink-sweep">Ink</HeroButton>
        <HeroButton size="sm" appearance="orbit">Orbit</HeroButton>
        <HeroButton id="hero-sliding" size="sm" appearance="sliding-window">Slide</HeroButton>
        <HeroButton size="sm" appearance="stacked-paper">Stack</HeroButton>
        <HeroButton id="hero-spotlight" size="sm" appearance="spotlight">Spot</HeroButton>
      </div>
    </div>
  );
}
