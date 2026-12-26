import * as React from "react";
import {
  Item,
  ItemContent,
  ItemDescription,
  ItemGroup,
  ItemTitle,
  ItemTrailing,
} from "@/registry/cojeev/ui/item";
import { Button } from "@/registry/cojeev/ui/button";
import { Icon } from "@/registry/cojeev/ui/icon";

const wrap: React.CSSProperties = {
  display: "grid",
  gap: 12,
  width: "100%",
  maxWidth: 560,
  minWidth: 0,
};
const statusStyle: React.CSSProperties = {
  margin: 0,
  fontSize: "var(--fs-meta)",
  color: "var(--v-text-2)",
  lineHeight: 1.4,
};
const coverStyle: React.CSSProperties = {
  display: "grid",
  gridTemplateColumns: "72px minmax(0,1fr) 28px",
  gap: 12,
  padding: 12,
  alignItems: "center",
};
const detailStyle: React.CSSProperties = {
  display: "grid",
  gap: 12,
  padding: "12px 14px",
};
const detailActions: React.CSSProperties = {
  display: "flex",
  flexWrap: "wrap",
  gap: 8,
  paddingTop: 10,
  borderTop: "1px solid var(--v-edge)",
};
const markBase: React.CSSProperties = {
  padding: 0,
  width: 28,
  height: 28,
  justifyContent: "center",
  border: "1px solid var(--v-edge)",
  background: "transparent",
  color: "var(--v-text)",
};
const markActive: React.CSSProperties = {
  padding: 0,
  width: 28,
  height: 28,
  justifyContent: "center",
  border: "1px solid transparent",
  background: "var(--v-blue)",
  color: "var(--v-on-accent)",
};

export default function Specimen() {
  const [selected, setSelected] = React.useState(0);
  const [kept, setKept] = React.useState(false);

  const selLabel =
    selected === 0 ? "Morning plan" : selected === 1 ? "Reading list" : "Field notes";
  const statusText = kept ? `Selected: ${selLabel} · Kept` : `Selected: ${selLabel}`;

  return (
    <div style={wrap}>
      <ItemGroup id="item-flow-group">
        <Item
          id="item-row-0"
          variant={selected === 0 ? "selected" : "default"}
          aria-pressed={selected === 0}
          onClick={() => setSelected(0)}
        >
          <ItemContent as="span">
            <ItemTitle as="span">Morning plan</ItemTitle>
            <ItemDescription as="span">Daily intentions · 3 items</ItemDescription>
          </ItemContent>
          <ItemTrailing variant="blue">09:15</ItemTrailing>
        </Item>
        <Item
          id="item-row-1"
          variant={selected === 1 ? "selected" : "default"}
          aria-pressed={selected === 1}
          onClick={() => setSelected(1)}
        >
          <ItemContent as="span">
            <ItemTitle as="span">Reading list</ItemTitle>
            <ItemDescription as="span">Saved articles · 8 notes</ItemDescription>
          </ItemContent>
          <ItemTrailing variant="pink">10:30</ItemTrailing>
        </Item>
        <Item id="item-row-2" disabled aria-disabled="true">
          <ItemContent as="span">
            <ItemTitle as="span">Archive sync</ItemTitle>
            <ItemDescription as="span">Completed earlier today</ItemDescription>
          </ItemContent>
          <ItemTrailing variant="olive">Done</ItemTrailing>
        </Item>
      </ItemGroup>

      <ItemGroup
        id="item-grouped"
        variant="grouped"
        data-morph="none"
        data-flow="off"
      >
        <Item id="item-flat" variant="flat" onClick={() => setSelected(0)}>
          <ItemContent as="span">
            <ItemTitle as="span">Quiet walk</ItemTitle>
            <ItemDescription as="span">Weekend notes</ItemDescription>
          </ItemContent>
          <ItemTrailing>12m</ItemTrailing>
        </Item>
        <Item
          id="item-grouped-selected"
          variant="selected"
          onClick={() => setSelected(1)}
        >
          <ItemContent as="span">
            <ItemTitle as="span">Field sketch</ItemTitle>
            <ItemDescription as="span">Updated now</ItemDescription>
          </ItemContent>
          <ItemTrailing variant="yellow">Now</ItemTrailing>
        </Item>
      </ItemGroup>

      <ItemGroup
        id="item-appearances"
        data-morph="none"
        data-flow="off"
        style={{ gap: 10 }}
      >
        <Item
          id="item-ledger"
          appearance="ledger"
          radius="soft"
          variant={selected === 2 ? "selected" : "default"}
          aria-pressed={selected === 2}
          style={{ padding: "12px 14px", gap: 12 }}
          onClick={() => setSelected(2)}
        >
          <ItemContent as="span">
            <ItemTitle as="span">Ledger note</ItemTitle>
            <ItemDescription as="span">Soft corners · selectable row</ItemDescription>
          </ItemContent>
          <ItemTrailing
            data-morph="none"
            aria-hidden="true"
            style={selected === 2 ? markActive : markBase}
          >
            <Icon name={selected === 2 ? "check" : "arrow-right"} />
          </ItemTrailing>
        </Item>

        <Item
          id="item-cover"
          appearance="cover"
          radius="round"
          variant="default"
          style={coverStyle}
          onClick={() => setSelected(1)}
        >
          <svg
            aria-hidden="true"
            width="72"
            height="48"
            viewBox="0 0 160 110"
            fill="none"
            style={{
              display: "block",
              width: 72,
              height: 48,
              flex: "none",
              pointerEvents: "none",
            }}
          >
            <rect width="160" height="110" rx="12" fill="var(--v-blue-soft)" />
            <path
              d="M30 72C-4 22 58-10 83 38C128-3 167 60 111 76C95 127 45 118 30 72Z"
              fill="var(--v-blue)"
            />
            <circle cx="118" cy="85" r="9" fill="var(--v-yellow)" />
          </svg>
          <ItemContent as="span">
            <ItemTitle as="span">Cover edition</ItemTitle>
            <ItemDescription as="span">Round corners · illustrated</ItemDescription>
          </ItemContent>
          <ItemTrailing data-morph="none" aria-hidden="true" style={markBase}>
            <Icon name="arrow-right" />
          </ItemTrailing>
        </Item>

        <Item
          id="item-detail"
          as="article"
          appearance="detail"
          radius="square"
          variant={selected === 2 ? "selected" : "default"}
          style={detailStyle}
        >
          <ItemContent as="span">
            <ItemTitle as="span">Field notes</ItemTitle>
            <ItemDescription as="span">Square corners · article with actions</ItemDescription>
          </ItemContent>
          <div style={detailActions}>
            <Button
              id="item-detail-select"
              size="sm"
              variant={selected === 2 ? "accent" : "outline"}
              aria-pressed={selected === 2}
              onClick={() => setSelected(2)}
            >
              <Icon name={selected === 2 ? "check" : "arrow-right"} />
              {selected === 2 ? "Selected" : "Select note"}
            </Button>
            <Button
              id="item-detail-keep"
              size="sm"
              variant="ghost"
              aria-pressed={kept}
              onClick={() => setKept((prev) => !prev)}
            >
              <Icon name={kept ? "check" : "bookmark"} />
              {kept ? "Kept" : "Keep"}
            </Button>
          </div>
        </Item>
      </ItemGroup>

      <p id="item-status" role="status" style={statusStyle}>
        {statusText}
      </p>
    </div>
  );
}
