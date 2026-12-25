import * as React from "react";
import { Badge } from "@/registry/cojeev/ui/badge";
import { Icon } from "@/registry/cojeev/ui/icon";
import { InputControl, InputWrapper } from "@/registry/cojeev/ui/input";
import {
  InputGroup,
  InputGroupAddon,
  InputGroupButton,
  InputGroupInput,
  InputGroupText,
  InputGroupTextarea,
  InputSearch,
  InputSearchDisk,
  InputSearchScope,
} from "@/registry/cojeev/ui/input-group";

export default function Specimen() {
  const [address, setAddress] = React.useState("personal-space");
  const [saved, setSaved] = React.useState("");
  const [note, setNote] = React.useState("");
  const [sent, setSent] = React.useState(false);

  const stack = {
    display: "grid",
    gridTemplateColumns: "minmax(0,1fr)",
    gap: 10,
    maxWidth: 640,
  } as const;
  const statusStyle = {
    margin: 0,
    fontSize: "var(--fs-meta)",
    color: "var(--v-text-2)",
  } as const;
  const statusText = sent
    ? "Instruction added locally."
    : saved
      ? `Saved notes / ${saved}`
      : "Choose a short, memorable address.";

  return (
    <div style={stack}>
      <InputGroup id="address-group">
        <InputGroupAddon>
          <InputGroupText>notes /</InputGroupText>
        </InputGroupAddon>
        <InputGroupInput
          id="address-input"
          aria-label="Workspace address"
          value={address}
          onChange={(e) => {
            setAddress(e.target.value);
            setSent(false);
          }}
        />
        <InputGroupAddon>
          <InputGroupButton
            id="save-btn"
            disabled={!address.trim()}
            onClick={() => {
              setSaved(address);
              setSent(false);
            }}
          >
            Save
          </InputGroupButton>
        </InputGroupAddon>
      </InputGroup>
      <InputGroup id="contour-group" appearance="contour" radius="soft">
        <Icon name="search" />
        <InputGroupInput
          id="contour-input"
          aria-label="Filter notes"
          placeholder="Filter notes"
        />
        <InputGroupButton id="contour-btn" variant="accent">
          Find
        </InputGroupButton>
      </InputGroup>
      <InputGroup id="editorial-group" appearance="editorial" radius="square">
        <InputGroupText>https://</InputGroupText>
        <InputGroupInput
          id="editorial-input"
          aria-label="Custom domain"
          defaultValue="cojeev.dev"
        />
        <InputGroupText>.org</InputGroupText>
      </InputGroup>
      <InputGroup id="inset-group" appearance="inset" radius="round">
        <InputGroupInput
          id="inset-input"
          aria-label="Read only preview"
          disabled
          defaultValue="Locked value"
        />
        <InputGroupButton id="inset-btn" disabled>
          Locked
        </InputGroupButton>
      </InputGroup>
      <InputGroup id="textarea-group">
        <InputGroupTextarea
          id="note-input"
          aria-label="Instruction"
          rows={3}
          placeholder="Describe what to watch for..."
          value={note}
          onChange={(e) => {
            setNote(e.target.value);
            setSent(false);
          }}
        />
        <InputGroupButton
          id="note-btn"
          disabled={!note.trim()}
          onClick={() => setSent(true)}
        >
          Add note
        </InputGroupButton>
      </InputGroup>
      <InputSearch id="search-row">
        <InputSearchDisk id="search-disk">
          <Icon name="search" />
        </InputSearchDisk>
        <InputWrapper id="search-wrapper">
          <InputControl
            id="search-input"
            aria-label="Search workspace"
            placeholder="Search workspace"
          />
        </InputWrapper>
        <InputSearchScope id="search-scope">
          <Badge>All</Badge>
          <Badge variant="dashed">⌘K</Badge>
        </InputSearchScope>
      </InputSearch>
      <p id="group-status" role="status" style={statusStyle}>
        {statusText}
      </p>
    </div>
  );
}
