import * as React from "react";
import {
  Collapsible,
  CollapsibleContent,
  CollapsibleTrigger,
} from "@/registry/cojeev/ui/collapsible";

export default function Specimen() {
  const stack = { display: "grid", gap: 12, maxWidth: 640 } as const;
  return (
    <div style={stack}>
      <Collapsible>
        <CollapsibleTrigger id="default-trigger">Default closed</CollapsibleTrigger>
        <CollapsibleContent>
          Short detail kept tucked away until expanded.
        </CollapsibleContent>
      </Collapsible>
      <Collapsible defaultOpen>
        <CollapsibleTrigger id="open-trigger">Default open</CollapsibleTrigger>
        <CollapsibleContent>Visible from the first render.</CollapsibleContent>
      </Collapsible>
      <Collapsible disabled>
        <CollapsibleTrigger id="disabled-trigger">
          Disabled trigger
        </CollapsibleTrigger>
        <CollapsibleContent>Should stay hidden.</CollapsibleContent>
      </Collapsible>
      <Collapsible appearance="inline">
        <CollapsibleTrigger id="inline-trigger">Inline detail</CollapsibleTrigger>
        <CollapsibleContent>
          <p>A quiet section framed by top and bottom hairlines.</p>
        </CollapsibleContent>
      </Collapsible>
      <Collapsible appearance="checklist">
        <CollapsibleTrigger id="checklist-trigger">
          <span className="v-collapsible__summary">
            <span>Before you share</span>
            <small>A short preparation list</small>
          </span>
        </CollapsibleTrigger>
        <CollapsibleContent>
          <ol className="v-collapsible__checklist">
            <li>
              <span aria-hidden="true">01</span>Give the work a clear title
            </li>
            <li>
              <span aria-hidden="true">02</span>Leave one next step
            </li>
          </ol>
        </CollapsibleContent>
      </Collapsible>
      <Collapsible appearance="inspector">
        <CollapsibleTrigger id="inspector-trigger">
          <span className="v-collapsible__summary">
            <span>Behind this file</span>
            <small>Labelled metadata</small>
          </span>
        </CollapsibleTrigger>
        <CollapsibleContent>
          <dl className="v-collapsible__inspector">
            <div>
              <dt>Document</dt>
              <dd>Field notes.md</dd>
            </div>
            <div>
              <dt>Format</dt>
              <dd>Plain Markdown</dd>
            </div>
          </dl>
        </CollapsibleContent>
      </Collapsible>
      <Collapsible>
        <CollapsibleTrigger asChild>
          <button id="as-child-trigger" type="button">
            Custom asChild button
          </button>
        </CollapsibleTrigger>
        <CollapsibleContent>
          Rendered without an extra indicator sibling.
        </CollapsibleContent>
      </Collapsible>
    </div>
  );
}
