import * as React from "react";
import {
  Accordion,
  AccordionContent,
  AccordionItem,
  AccordionTrigger,
} from "@/registry/cojeev/ui/accordion";
import { Icon } from "@/registry/cojeev/ui/icon";
import { ShapeMorph } from "@/registry/cojeev/ui/shape";

export default function Specimen() {
  const stack = { display: "grid", gap: 8, maxWidth: 640 } as const;
  return (
    <div style={stack}>
      <Accordion
        id="acc-default"
        type="single"
        collapsible
        defaultValue="one"
      >
        <AccordionItem id="acc-default-one" value="one">
          <AccordionTrigger>
            <Icon name="book-open" feedback={false} />
            Painted card
          </AccordionTrigger>
          <AccordionContent>
            Default open card with watermark.
          </AccordionContent>
        </AccordionItem>
        <AccordionItem id="acc-default-two" value="two">
          <AccordionTrigger>Second card</AccordionTrigger>
          <AccordionContent>Yellow accent when opened.</AccordionContent>
        </AccordionItem>
        <AccordionItem id="acc-default-disabled" value="three" disabled>
          <AccordionTrigger>Disabled card</AccordionTrigger>
          <AccordionContent>Should stay closed.</AccordionContent>
        </AccordionItem>
      </Accordion>
      <Accordion
        id="acc-faq"
        type="single"
        appearance="faq"
        collapsible
      >
        <AccordionItem id="acc-faq-one" value="f1">
          <AccordionTrigger>
            <span className="v-acc__summary">
              <span>Quick answer</span>
            </span>
          </AccordionTrigger>
          <AccordionContent>
            <div className="v-acc__detail">
              <p>Plus becomes a minus.</p>
            </div>
          </AccordionContent>
        </AccordionItem>
        <AccordionItem id="acc-faq-two" value="f2">
          <AccordionTrigger>
            <span className="v-acc__summary">
              <span>Second question</span>
            </span>
          </AccordionTrigger>
          <AccordionContent>
            <div className="v-acc__detail">
              <p>Rest carries an accent tint.</p>
            </div>
          </AccordionContent>
        </AccordionItem>
      </Accordion>
      <Accordion
        id="acc-chapters"
        type="single"
        appearance="chapters"
        collapsible
      >
        <AccordionItem id="acc-chapters-one" value="c1">
          <AccordionTrigger>
            <span className="v-acc__index" aria-hidden="true">
              01
            </span>
            <span className="v-acc__summary">
              <span>First step</span>
              <small>Numbered guide</small>
            </span>
          </AccordionTrigger>
          <AccordionContent>
            <div className="v-acc__detail">
              <span className="v-acc__eyebrow">01 / Guide</span>
              <p>Aligned along the dashed spine.</p>
            </div>
          </AccordionContent>
        </AccordionItem>
      </Accordion>
      <Accordion
        id="acc-editorial"
        type="single"
        appearance="editorial"
        collapsible
      >
        <AccordionItem id="acc-editorial-one" value="e1">
          <AccordionTrigger>
            <span className="v-acc__index" aria-hidden="true">
              01
            </span>
            <span className="v-acc__summary">
              <span>Preview card</span>
              <small>Motif inside</small>
            </span>
          </AccordionTrigger>
          <AccordionContent>
            <div className="v-acc__preview" aria-hidden="true">
              <ShapeMorph
                className="v-acc__preview-echo"
                name="clover-soft"
                variant="outline"
              />
              <ShapeMorph className="v-acc__preview-shape" name="cushion" />
              <span className="v-acc__preview-letter">Aa</span>
            </div>
            <div className="v-acc__detail">
              <span className="v-acc__eyebrow">01 / Ownership</span>
              <p>Supporting motif beside copy.</p>
            </div>
          </AccordionContent>
        </AccordionItem>
      </Accordion>
      <Accordion id="acc-multi" type="multiple">
        <AccordionItem id="acc-multi-one" value="m1">
          <AccordionTrigger>Multiple first</AccordionTrigger>
          <AccordionContent>First open panel.</AccordionContent>
        </AccordionItem>
        <AccordionItem id="acc-multi-two" value="m2">
          <AccordionTrigger asChild>
            <button type="button">Custom trigger</button>
          </AccordionTrigger>
          <AccordionContent>
            Rendered without default indicator.
          </AccordionContent>
        </AccordionItem>
      </Accordion>
    </div>
  );
}
