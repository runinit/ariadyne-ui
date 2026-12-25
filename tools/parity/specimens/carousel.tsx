import * as React from "react";
import { Button } from "@/registry/cojeev/ui/button";
import { Card } from "@/registry/cojeev/ui/card";
import {
  Carousel,
  CarouselContent,
  CarouselDots,
  CarouselItem,
  CarouselNavigation,
  CarouselNext,
  CarouselPrevious,
  type CarouselPresentation,
} from "@/registry/cojeev/ui/carousel";

const SLIDES = [
  {
    title: "Make space",
    note: "A little breathing room changes the shape of a day.",
    tone: "pink",
  },
  {
    title: "Follow a thread",
    note: "One useful connection is worth keeping close.",
    tone: "blue",
  },
  {
    title: "Keep the useful bits",
    note: "Keep what makes a difference and return to it.",
    tone: "yellow",
  },
  {
    title: "Try something small",
    note: "A first version is a place to start, not finish.",
    tone: "olive",
  },
] as const;

export default function Specimen() {
  const [presentation, setPresentation] =
    React.useState<CarouselPresentation>("shelf");
  const [index, setIndex] = React.useState(0);

  const slideWidth =
    presentation === "story"
      ? "min(calc(var(--carousel-viewport-width, 320px) - 16px), 480px)"
      : "236px";

  return (
    <div
      style={{
        display: "grid",
        gap: 16,
        width: "100%",
        maxWidth: 720,
        minWidth: 0,
      }}
    >
      <div
        style={{
          display: "flex",
          flexWrap: "wrap",
          gap: 8,
          alignItems: "center",
        }}
      >
        <Button
          id="pres-shelf"
          size="sm"
          variant={presentation === "shelf" ? "default" : "outline"}
          onClick={() => setPresentation("shelf")}
        >
          Shelf
        </Button>
        <Button
          id="pres-story"
          size="sm"
          variant={presentation === "story" ? "default" : "outline"}
          onClick={() => setPresentation("story")}
        >
          Story
        </Button>
        <Button
          id="pres-index"
          size="sm"
          variant={presentation === "index" ? "default" : "outline"}
          onClick={() => setPresentation("index")}
        >
          Index
        </Button>
        <span
          id="carousel-status"
          style={{
            marginInlineStart: "auto",
            fontSize: "var(--fs-meta)",
            color: "var(--v-text-2)",
            fontVariantNumeric: "tabular-nums",
          }}
        >
          {`Slide ${index + 1} of ${SLIDES.length}`}
        </span>
      </div>

      <section style={{ display: "grid", gap: 6, minWidth: 0 }}>
        <p style={{ margin: 0, fontSize: "var(--fs-meta)", color: "var(--v-text-2)" }}>
          With organic scrollbar
        </p>
        <Carousel
          id="carousel-scroll"
          aria-label="Field notes"
          presentation={presentation}
          onIndexChange={setIndex}
        >
          <CarouselContent scrollbar aria-label="Field note slides">
            {SLIDES.map((slide, i) => (
              <CarouselItem
                key={slide.title}
                aria-label={`${i + 1} of ${SLIDES.length}: ${slide.title}`}
                style={{ width: slideWidth }}
              >
                <Card
                  style={{
                    height: "100%",
                    padding: "14px 16px",
                    display: "grid",
                    gap: 6,
                    alignContent: "start",
                    borderTop: `3px solid var(--v-${slide.tone})`,
                  }}
                >
                  <span style={{ fontSize: "var(--fs-caps)", color: "var(--v-text-2)" }}>
                    0{i + 1}
                  </span>
                  <h3
                    style={{
                      margin: 0,
                      fontSize: "var(--fs-body)",
                      fontWeight: "var(--fw-medium)",
                      color: "var(--v-text)",
                    }}
                  >
                    {slide.title}
                  </h3>
                  <p
                    style={{
                      margin: 0,
                      fontSize: "var(--fs-small)",
                      lineHeight: 1.45,
                      color: "var(--v-text-2)",
                    }}
                  >
                    {slide.note}
                  </p>
                </Card>
              </CarouselItem>
            ))}
          </CarouselContent>
          <CarouselNavigation>
            <CarouselDots />
            <CarouselPrevious />
            <CarouselNext />
          </CarouselNavigation>
        </Carousel>
      </section>

      <section style={{ display: "grid", gap: 6, minWidth: 0 }}>
        <p style={{ margin: 0, fontSize: "var(--fs-meta)", color: "var(--v-text-2)" }}>
          Standard native track
        </p>
        <Carousel id="carousel-basic" aria-label="Quick picks">
          <CarouselContent>
            {SLIDES.map((slide, i) => (
              <CarouselItem
                key={slide.title}
                aria-label={`${i + 1} of ${SLIDES.length}: ${slide.title}`}
                style={{ width: 210 }}
              >
                <Card style={{ padding: "12px 14px", display: "grid", gap: 4 }}>
                  <h3
                    style={{
                      margin: 0,
                      fontSize: "var(--fs-control)",
                      fontWeight: "var(--fw-medium)",
                      color: "var(--v-text)",
                    }}
                  >
                    {slide.title}
                  </h3>
                  <p style={{ margin: 0, fontSize: "var(--fs-meta)", color: "var(--v-text-2)" }}>
                    Card {i + 1}
                  </p>
                </Card>
              </CarouselItem>
            ))}
          </CarouselContent>
          <CarouselNavigation>
            <CarouselDots />
            <CarouselPrevious />
            <CarouselNext />
          </CarouselNavigation>
        </Carousel>
      </section>
    </div>
  );
}
