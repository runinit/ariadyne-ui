import * as React from "react";
import { Icon } from "@/registry/cojeev/ui/icon";
import {
  Input,
  InputAddon,
  InputAffix,
  InputClear,
  InputControl,
  InputWrapper,
} from "@/registry/cojeev/ui/input";

export default function Specimen() {
  const [query, setQuery] = React.useState("Draft note");
  const grid = {
    display: "grid",
    gridTemplateColumns: "repeat(auto-fit,minmax(240px,1fr))",
    gap: 10,
    maxWidth: 760,
  } as const;

  return (
    <div style={grid}>
      <Input id="default-input" placeholder="Your name" />
      <Input id="cream-input" variant="cream" placeholder="Cream surface" />
      <Input id="sm-input" size="sm" placeholder="Small input" />
      <Input
        id="contour-input"
        appearance="contour"
        radius="soft"
        defaultValue="Contour soft"
      />
      <Input
        id="editorial-input"
        appearance="editorial"
        defaultValue="Editorial line"
      />
      <Input
        id="inset-input"
        appearance="inset"
        radius="round"
        defaultValue="Inset round"
      />
      <Input
        id="invalid-input"
        aria-invalid="true"
        defaultValue="bad@"
      />
      <Input
        id="disabled-input"
        disabled
        defaultValue="Locked value"
      />
      <InputWrapper id="wrapper-addon" as="label">
        <InputAddon>
          <Icon name="search" />
        </InputAddon>
        <InputControl id="addon-control" placeholder="Search notes" />
        <InputAffix className="-pill">⌘K</InputAffix>
      </InputWrapper>
      <InputWrapper id="wrapper-clear">
        <InputControl
          id="clear-control"
          placeholder="Type to search"
          value={query}
          onChange={(e) => setQuery(e.target.value)}
        />
        <InputClear id="clear-btn" onClear={() => setQuery("")} />
      </InputWrapper>
      <InputWrapper id="wrapper-square" appearance="contour" radius="square">
        <InputAffix>https://</InputAffix>
        <InputControl id="url-control" defaultValue="cojeev.dev" />
        <InputAffix className="-pill -pink">Live</InputAffix>
      </InputWrapper>
      <InputWrapper id="wrapper-disabled">
        <InputAddon>
          <Icon name="lock" />
        </InputAddon>
        <InputControl
          id="disabled-control"
          disabled
          defaultValue="Disabled wrapper"
        />
      </InputWrapper>
    </div>
  );
}
