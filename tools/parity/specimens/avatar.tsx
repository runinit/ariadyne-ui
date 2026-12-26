import * as React from "react";
import {
  Avatar,
  AvatarEdit,
  AvatarFallback,
  AvatarGroup,
  AvatarHex,
  AvatarHexGroup,
  AvatarImage,
  AvatarMore,
  AvatarWrapper,
  type AvatarProps,
} from "@/registry/cojeev/ui/avatar";
import { Button } from "@/registry/cojeev/ui/button";
import { Icon } from "@/registry/cojeev/ui/icon";

const PORTRAITS = [
  "data:image/svg+xml,%3Csvg%20xmlns%3D%22http%3A%2F%2Fwww.w3.org%2F2000%2Fsvg%22%20width%3D%22160%22%20height%3D%22160%22%20viewBox%3D%220%200%20160%20160%22%3E%3Crect%20width%3D%22160%22%20height%3D%22160%22%20fill%3D%22%23F2D9D3%22%2F%3E%3Cpath%20d%3D%22M-20%20166C4%2060%2073%20154%20181%2040L180%20180Z%22%20fill%3D%22%23A2BFCC%22%2F%3E%3Cpath%20d%3D%22M34%2090C0%2059%2049%2027%2085%2042C102%208%20140%2033%20127%2076C165%2092%20141%20144%20105%20123C77%20164%2030%20139%2034%2090Z%22%20fill%3D%22%23EDB4C4%22%2F%3E%3Cpath%20d%3D%22M43%20113C67%2075%20102%20101%20121%2060%22%20fill%3D%22none%22%20stroke%3D%22%23292D32%22%20stroke-width%3D%222%22%2F%3E%3Ccircle%20cx%3D%2252%22%20cy%3D%2248%22%20r%3D%226%22%20fill%3D%22%23292D32%22%2F%3E%3C%2Fsvg%3E",
  "data:image/svg+xml,%3Csvg%20xmlns%3D%22http%3A%2F%2Fwww.w3.org%2F2000%2Fsvg%22%20width%3D%22160%22%20height%3D%22160%22%20viewBox%3D%220%200%20160%20160%22%3E%3Crect%20width%3D%22160%22%20height%3D%22160%22%20fill%3D%22%23DEE6CC%22%2F%3E%3Cpath%20d%3D%22M-20%20166C4%2060%2073%20154%20181%2040L180%20180Z%22%20fill%3D%22%23E3BE67%22%2F%3E%3Cpath%20d%3D%22M34%2090C0%2059%2049%2027%2085%2042C102%208%20140%2033%20127%2076C165%2092%20141%20144%20105%20123C77%20164%2030%20139%2034%2090Z%22%20fill%3D%22%23AAC7D8%22%2F%3E%3Cpath%20d%3D%22M43%20113C67%2075%20102%20101%20121%2060%22%20fill%3D%22none%22%20stroke%3D%22%23292D32%22%20stroke-width%3D%222%22%2F%3E%3Ccircle%20cx%3D%2252%22%20cy%3D%2248%22%20r%3D%226%22%20fill%3D%22%23292D32%22%2F%3E%3C%2Fsvg%3E",
  "data:image/svg+xml,%3Csvg%20xmlns%3D%22http%3A%2F%2Fwww.w3.org%2F2000%2Fsvg%22%20width%3D%22160%22%20height%3D%22160%22%20viewBox%3D%220%200%20160%20160%22%3E%3Crect%20width%3D%22160%22%20height%3D%22160%22%20fill%3D%22%23DBE4EF%22%2F%3E%3Cpath%20d%3D%22M-20%20166C4%2060%2073%20154%20181%2040L180%20180Z%22%20fill%3D%22%23DCB2C3%22%2F%3E%3Cpath%20d%3D%22M34%2090C0%2059%2049%2027%2085%2042C102%208%20140%2033%20127%2076C165%2092%20141%20144%20105%20123C77%20164%2030%20139%2034%2090Z%22%20fill%3D%22%23BAA586%22%2F%3E%3Cpath%20d%3D%22M43%20113C67%2075%20102%20101%20121%2060%22%20fill%3D%22none%22%20stroke%3D%22%23292D32%22%20stroke-width%3D%222%22%2F%3E%3Ccircle%20cx%3D%2252%22%20cy%3D%2248%22%20r%3D%226%22%20fill%3D%22%23292D32%22%2F%3E%3C%2Fsvg%3E",
];

const BROKEN_SRC = "data:image/svg+xml,broken";

type ImageMode = "artwork" | "broken" | "initials";

const VARIANTS: Array<[NonNullable<AvatarProps["variant"]>, string]> = [
  ["default", "MS"],
  ["square", "SQ"],
  ["pink", "PK"],
  ["yellow", "YL"],
  ["olive", "OL"],
  ["blue", "BL"],
  ["ink", "IN"],
];

export default function Specimen() {
  const [art, setArt] = React.useState(0);
  const [mode, setMode] = React.useState<ImageMode>("artwork");
  const [editDisabled, setEditDisabled] = React.useState(false);

  const row = {
    display: "flex",
    flexWrap: "wrap",
    gap: 12,
    alignItems: "center",
    marginBottom: 20,
  } as const;
  const stack = { display: "grid", gap: 8, maxWidth: 560 } as const;

  const activeSrc =
    mode === "artwork"
      ? PORTRAITS[art % PORTRAITS.length]
      : mode === "broken"
        ? BROKEN_SRC
        : null;

  const statusLabel =
    mode === "artwork"
      ? `Artwork ${(art % PORTRAITS.length) + 1}`
      : mode === "broken"
        ? "Broken image fallback"
        : "Initials fallback";

  return (
    <div style={stack}>
      <div style={row}>
        {VARIANTS.map(([variant, label]) => (
          <Avatar key={variant} variant={variant} role="img" aria-label={label}>
            <AvatarFallback>{label}</AvatarFallback>
          </Avatar>
        ))}
      </div>
      <div style={row}>
        <Avatar size="sm" variant="pink" role="img" aria-label="Small">
          <AvatarFallback>SM</AvatarFallback>
        </Avatar>
        <Avatar variant="blue" role="img" aria-label="Default">
          <AvatarFallback>DF</AvatarFallback>
        </Avatar>
        <Avatar
          size="default"
          variant="olive"
          shape="circle"
          role="img"
          aria-label="Circle"
        >
          <AvatarImage src={PORTRAITS[0]} alt="" />
          <AvatarFallback>CI</AvatarFallback>
        </Avatar>
        <Avatar
          size="default"
          variant="yellow"
          shape="rounded"
          role="img"
          aria-label="Rounded"
        >
          <AvatarImage src={PORTRAITS[1]} alt="" />
          <AvatarFallback>RD</AvatarFallback>
        </Avatar>
        <Avatar
          size="default"
          variant="pink"
          shape="pebble"
          role="img"
          aria-label="Pebble"
        >
          <AvatarImage src={PORTRAITS[2]} alt="" />
          <AvatarFallback>PB</AvatarFallback>
        </Avatar>
      </div>
      <div
        style={{
          display: "flex",
          flexWrap: "wrap",
          gap: 24,
          alignItems: "center",
          marginBottom: 20,
        }}
      >
        <AvatarWrapper id="editable-wrap">
          <Avatar
            id="editable-avatar"
            size="lg"
            variant="pink"
            shape="circle"
            role="img"
            aria-label="Mira Sen"
          >
            {activeSrc !== null && <AvatarImage src={activeSrc} alt="" />}
            <AvatarFallback>MS</AvatarFallback>
          </Avatar>
          <AvatarEdit
            id="avatar-edit"
            aria-label="Change artwork"
            disabled={editDisabled}
            onClick={() => {
              setArt((n) => n + 1);
              setMode("artwork");
            }}
          >
            <Icon name="refresh" aria-hidden="true" />
          </AvatarEdit>
        </AvatarWrapper>
        <div style={{ display: "grid", gap: 12 }}>
          <AvatarGroup id="avatar-group" aria-label="Participants">
            <Avatar variant="pink" role="img" aria-label="Mira Sen">
              <AvatarImage src={PORTRAITS[0]} alt="" />
              <AvatarFallback>MS</AvatarFallback>
            </Avatar>
            <Avatar variant="yellow" role="img" aria-label="Dev Patel">
              <AvatarImage src={PORTRAITS[1]} alt="" />
              <AvatarFallback>DP</AvatarFallback>
            </Avatar>
            <Avatar variant="blue" role="img" aria-label="Ira Shah">
              <AvatarFallback>IS</AvatarFallback>
            </Avatar>
          </AvatarGroup>
          <AvatarHexGroup id="hex-group" aria-label="Hexagonal group">
            <AvatarHex>DP</AvatarHex>
            <AvatarHex style={{ "--c": "var(--v-pink)" } as React.CSSProperties}>
              IS
            </AvatarHex>
            <AvatarHex style={{ "--c": "var(--v-olive)" } as React.CSSProperties}>
              NA
            </AvatarHex>
            <AvatarMore>+3</AvatarMore>
          </AvatarHexGroup>
        </div>
      </div>
      <div style={row}>
        <Button
          id="toggle-initials"
          variant="outline"
          size="sm"
          onClick={() =>
            setMode((prev) => (prev === "initials" ? "artwork" : "initials"))
          }
        >
          {mode === "initials" ? "Show artwork" : "Show initials"}
        </Button>
        <Button
          id="trigger-broken"
          variant="secondary"
          size="sm"
          onClick={() => setMode("broken")}
        >
          Break image
        </Button>
        <Button
          id="toggle-edit-disabled"
          variant="ghost"
          size="sm"
          onClick={() => setEditDisabled((prev) => !prev)}
        >
          {editDisabled ? "Enable edit" : "Disable edit"}
        </Button>
      </div>
      <p
        id="avatar-status"
        role="status"
        style={{
          margin: 0,
          fontSize: "var(--fs-caps)",
          color: "var(--v-text-3)",
        }}
      >
        {statusLabel}
      </p>
    </div>
  );
}
