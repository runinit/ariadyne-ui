import * as React from "react";
import {
  Field,
  FieldControl,
  FieldDescription,
  FieldError,
  FieldGroup,
  FieldLabel,
  FieldLegend,
  FieldSet,
} from "@/registry/cojeev/ui/field";

export default function Specimen() {
  const pair: React.CSSProperties = {
    display: "grid",
    gridTemplateColumns: "repeat(auto-fit,minmax(220px,1fr))",
    gap: 10,
    marginBottom: 10,
  };
  const trio: React.CSSProperties = {
    display: "grid",
    gridTemplateColumns: "repeat(auto-fit,minmax(160px,1fr))",
    gap: 10,
    marginBottom: 10,
  };
  const inputStyle: React.CSSProperties = {
    width: "100%",
    height: 32,
    padding: "0 12px",
    border: "1px solid var(--v-edge)",
    borderRadius: "var(--r-pill)",
    background: "var(--v-beige)",
    color: "var(--v-text)",
    fontSize: "var(--fs-control)",
  };
  const appearanceInput: React.CSSProperties = {
    width: "100%",
    height: 32,
    border: 0,
    color: "var(--v-text)",
    fontSize: "var(--fs-control)",
  };
  const paddedAppearance: React.CSSProperties = {
    width: "100%",
    height: 32,
    padding: "0 12px",
    border: 0,
    color: "var(--v-text)",
    fontSize: "var(--fs-control)",
  };
  return (
    <>
      <div style={pair}>
        <Field controlId="project">
          <FieldLabel id="project-label">Project</FieldLabel>
          <FieldControl>
            <input type="text" className="v-input" placeholder="Cojeev" style={inputStyle} />
          </FieldControl>
          <FieldDescription>Short display name.</FieldDescription>
        </Field>
        <Field invalid controlId="slug">
          <FieldLabel>Slug</FieldLabel>
          <FieldControl>
            <input type="text" className="v-input" defaultValue="Cojeev!" style={inputStyle} />
          </FieldControl>
          <FieldDescription>Lowercase letters and dashes.</FieldDescription>
          <FieldError>Already taken.</FieldError>
        </Field>
      </div>
      <div style={{ display: "grid", gap: 10, marginBottom: 10 }}>
        <Field layout="inline" appearance="contour" controlId="owner">
          <FieldLabel>Owner</FieldLabel>
          <FieldControl>
            <input type="text" className="v-input" placeholder="Ada" style={paddedAppearance} />
          </FieldControl>
          <FieldDescription>Primary contact.</FieldDescription>
        </Field>
        <Field layout="integrated" appearance="inset" radius="soft" controlId="note">
          <FieldLabel>Note</FieldLabel>
          <FieldControl>
            <input type="text" className="v-input" placeholder="Release checklist" style={appearanceInput} />
          </FieldControl>
          <FieldDescription>Visible to collaborators.</FieldDescription>
        </Field>
      </div>
      <div style={trio}>
        <Field appearance="contour" controlId="app-contour">
          <FieldLabel>Contour</FieldLabel>
          <FieldControl>
            <input type="text" className="v-input" placeholder="Contour" style={paddedAppearance} />
          </FieldControl>
        </Field>
        <Field appearance="editorial" controlId="app-editorial">
          <FieldLabel>Editorial</FieldLabel>
          <FieldControl>
            <input type="text" className="v-input" placeholder="Editorial" style={appearanceInput} />
          </FieldControl>
        </Field>
        <Field appearance="inset" controlId="app-inset">
          <FieldLabel>Inset</FieldLabel>
          <FieldControl>
            <input type="text" className="v-input" placeholder="Inset" style={appearanceInput} />
          </FieldControl>
        </Field>
      </div>
      <FieldSet id="contact-set" style={{ gap: 10 }}>
        <FieldLegend>Contact</FieldLegend>
        <FieldGroup id="contact-group" style={{ gridTemplateColumns: "repeat(auto-fit,minmax(160px,1fr))", gap: 10 }}>
          <Field controlId="email">
            <FieldLabel>Email</FieldLabel>
            <FieldControl>
              <input type="email" className="v-input" placeholder="ada@example.com" style={inputStyle} />
            </FieldControl>
          </Field>
          <Field controlId="handle">
            <FieldLabel>Handle</FieldLabel>
            <FieldControl>
              <input type="text" className="v-input" placeholder="@ada" style={inputStyle} />
            </FieldControl>
          </Field>
        </FieldGroup>
      </FieldSet>
    </>
  );
}
