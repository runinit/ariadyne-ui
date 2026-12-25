import * as React from "react";
import { Button } from "@/registry/cojeev/ui/button";
import { ReadingTrail } from "@/registry/cojeev/ui/reading-trail";

type Mode = "default" | "spine" | "bookmark" | "overview";

const ITEMS = [
  {
    id: "trail-notice",
    label: "Notice what matters",
    description: "Start with one useful detail.",
  },
  {
    id: "trail-connect",
    label: "Make a connection",
    description: "Give the thought some context.",
  },
  {
    id: "trail-return",
    label: "Leave a way back",
    description: "Keep the next step in sight.",
  },
] as const;

const SECTIONS = [
  {
    id: "trail-notice",
    num: "01",
    title: "Notice what matters",
    text: "A useful note starts with something specific: a question, an observation, a small detail you want to remember.",
    detail: "Keep enough context for your future self.",
  },
  {
    id: "trail-connect",
    num: "02",
    title: "Make a connection",
    text: "Ideas become more useful when they can find one another. Connect this thought to a project or decision.",
    detail: "A short link carries more context than a long explanation.",
  },
  {
    id: "trail-return",
    num: "03",
    title: "Leave a way back",
    text: "Finish with one next step. A clear place to return turns a passing thought into work you can continue.",
    detail: "Scroll back or use the trail to move directly to a section.",
  },
] as const;

export default function Specimen() {
  const [mode, setMode] = React.useState<Mode>("spine");
  const [scrollRoot, setScrollRoot] = React.useState<HTMLDivElement | null>(
    null,
  );
  const presentation = mode === "default" ? undefined : mode;

  const panelStyle: React.CSSProperties = {
    height: 180,
    overflow: "auto",
    scrollPaddingBlockStart: 24,
    border: "1px solid var(--v-border)",
    borderRadius: "var(--r-card)",
    background: "var(--v-canvas)",
    minWidth: 0,
  };
  const sectionStyle: React.CSSProperties = {
    minHeight: 180,
    padding: "var(--s-4) var(--s-5)",
    borderBottom: "1px dashed var(--v-border)",
    boxSizing: "border-box",
  };
  const lastSectionStyle: React.CSSProperties = {
    ...sectionStyle,
    borderBottom: 0,
  };
  const rowStyle: React.CSSProperties = {
    display: "flex",
    flexWrap: "wrap",
    gap: 8,
    marginBottom: 12,
  };
  const rootStyle: React.CSSProperties = {
    display: "grid",
    gap: 0,
    width: "100%",
    maxWidth: 760,
    minWidth: 0,
  };
  const editionStyle: React.CSSProperties = {
    display: "flex",
    justifyContent: "space-between",
    alignItems: "center",
    gap: 12,
    marginBottom: 16,
    color: "var(--v-text-2)",
    fontSize: "var(--fs-caps)",
    letterSpacing: "0.04em",
  };
  const headingStyle: React.CSSProperties = {
    fontFamily: "var(--font-display)",
    fontSize: "var(--fs-section)",
    lineHeight: 1.2,
    fontWeight: "var(--fw-title)",
    margin: "0 0 12px",
  };
  const bodyStyle: React.CSSProperties = {
    fontSize: "var(--fs-control)",
    lineHeight: 1.65,
    margin: "0 0 12px",
    maxWidth: "54ch",
  };
  const noteStyle: React.CSSProperties = {
    fontSize: "var(--fs-control)",
    lineHeight: 1.65,
    margin: 0,
    maxWidth: "54ch",
    color: "var(--v-text-2)",
    borderInlineStart: "2px solid var(--v-blue)",
    paddingInlineStart: "var(--s-4)",
  };

  return (
    <div style={rootStyle}>
      <div style={rowStyle}>
        <Button
          id="mode-default"
          size="sm"
          variant={mode === "default" ? "accent" : "outline"}
          onClick={() => setMode("default")}
        >
          Default
        </Button>
        <Button
          id="mode-spine"
          size="sm"
          variant={mode === "spine" ? "accent" : "outline"}
          onClick={() => setMode("spine")}
        >
          Spine
        </Button>
        <Button
          id="mode-bookmark"
          size="sm"
          variant={mode === "bookmark" ? "accent" : "outline"}
          onClick={() => setMode("bookmark")}
        >
          Bookmark
        </Button>
        <Button
          id="mode-overview"
          size="sm"
          variant={mode === "overview" ? "accent" : "outline"}
          onClick={() => setMode("overview")}
        >
          Overview
        </Button>
      </div>
      <div className="v-reading-example" data-presentation={presentation}>
        <div className="v-reading-example__layout">
          <ReadingTrail
            id="trail"
            presentation={presentation}
            items={ITEMS}
            scrollRoot={scrollRoot}
            label="In this note"
          />
          <div
            ref={setScrollRoot}
            id="trail-panel"
            role="region"
            aria-label="Example article"
            tabIndex={0}
            style={panelStyle}
          >
            {SECTIONS.map((section, index) => (
              <section
                key={section.id}
                id={section.id}
                style={index === SECTIONS.length - 1 ? lastSectionStyle : sectionStyle}
              >
                <div style={editionStyle}>
                  <span>THE PRACTICE OF NOTICING</span>
                  <span
                    style={{
                      fontSize: "var(--fs-title)",
                      fontFamily: "var(--font-mono)",
                      color: "var(--v-text-2)",
                    }}
                  >
                    {section.num}
                  </span>
                </div>
                <h4 style={headingStyle}>{section.title}</h4>
                <p style={bodyStyle}>{section.text}</p>
                <p style={noteStyle}>{section.detail}</p>
              </section>
            ))}
          </div>
        </div>
      </div>
    </div>
  );
}
