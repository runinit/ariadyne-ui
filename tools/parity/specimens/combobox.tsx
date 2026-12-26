import * as React from "react";
import {
  Combobox,
  ComboboxContent,
  ComboboxEmpty,
  ComboboxGroup,
  ComboboxInput,
  ComboboxItem,
} from "@/registry/cojeev/ui/combobox";

const collectionOptions = [
  { value: "notes", label: "Personal notes" },
  { value: "ideas", label: "Project ideas" },
  { value: "reading", label: "Reading list" },
  { value: "archive", label: "Archive", disabled: true },
];

export default function Specimen() {
  const [mainValue, setMainValue] = React.useState("");
  const [presetValue, setPresetValue] = React.useState("notes");
  const [groupedValue, setGroupedValue] = React.useState("reading");

  return (
    <div style={{ display: "grid", gap: 16, maxWidth: 380, width: "100%" }}>
      <div style={{ display: "grid", gap: 8 }}>
        <Combobox
          id="combo-main"
          value={mainValue}
          onValueChange={setMainValue}
          placeholder="Search collections…"
          aria-label="Choose a collection"
          options={collectionOptions}
        />
        <p
          id="combo-status"
          role="status"
          style={{
            margin: 0,
            fontSize: "var(--fs-control)",
            color: "var(--v-text-2)",
          }}
        >
          {mainValue
            ? `Selected collection: ${mainValue}`
            : "Selected collection: none"}
        </p>
      </div>
      <Combobox
        id="combo-preset"
        value={presetValue}
        onValueChange={setPresetValue}
        aria-label="Saved collection"
        options={collectionOptions}
      />
      <Combobox
        id="combo-grouped"
        value={groupedValue}
        onValueChange={setGroupedValue}
        aria-label="Grouped collections"
      >
        <ComboboxInput placeholder="Filter library…" />
        <ComboboxContent>
          <ComboboxEmpty>No matching collections.</ComboboxEmpty>
          <ComboboxGroup heading="Library">
            <ComboboxItem
              id="grouped-notes"
              value="notes"
              label="Personal notes"
              showIndicator
            >
              Personal notes
            </ComboboxItem>
            <ComboboxItem
              id="grouped-reading"
              value="reading"
              label="Reading list"
              showIndicator
            >
              Reading list
            </ComboboxItem>
          </ComboboxGroup>
          <ComboboxGroup heading="Other">
            <ComboboxItem
              id="grouped-plain"
              value="inbox"
              label="Inbox"
              adornment={false}
              showIndicator
            >
              Inbox
            </ComboboxItem>
          </ComboboxGroup>
        </ComboboxContent>
      </Combobox>
    </div>
  );
}
