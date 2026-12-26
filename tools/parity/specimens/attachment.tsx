import * as React from "react";
import {
  Attachment,
  AttachmentAction,
  AttachmentActions,
  AttachmentMeta,
  AttachmentName,
  AttachmentType,
} from "@/registry/cojeev/ui/attachment";
import { Button } from "@/registry/cojeev/ui/button";
import { Icon } from "@/registry/cojeev/ui/icon";

const wrap: React.CSSProperties = {
  display: "grid",
  gap: 12,
  width: "100%",
  maxWidth: 480,
  minWidth: 0,
};
const statusStyle: React.CSSProperties = {
  margin: 0,
  fontSize: "var(--fs-meta)",
  color: "var(--v-text-2)",
  lineHeight: 1.4,
};
const rowRestore: React.CSSProperties = {
  display: "flex",
  alignItems: "center",
  minHeight: 56,
};

export default function Specimen() {
  const [present, setPresent] = React.useState(true);
  const [status, setStatus] = React.useState("Ready");

  return (
    <div style={wrap}>
      {present ? (
        <Attachment id="attach-main">
          <AttachmentType>TXT</AttachmentType>
          <AttachmentName>
            weekly-notes.txt
            <AttachmentMeta>Local example · plain text</AttachmentMeta>
          </AttachmentName>
          <AttachmentActions>
            <AttachmentAction
              id="attach-download"
              aria-label="Download weekly notes"
              onClick={() => setStatus("Downloaded weekly-notes.txt")}
            >
              <Icon name="download" />
            </AttachmentAction>
            <AttachmentAction
              id="attach-remove"
              aria-label="Remove attachment"
              onClick={() => {
                setPresent(false);
                setStatus("Removed weekly-notes.txt");
              }}
            >
              <Icon name="x" />
            </AttachmentAction>
          </AttachmentActions>
        </Attachment>
      ) : (
        <div style={rowRestore}>
          <Button
            id="attach-restore"
            onClick={() => {
              setPresent(true);
              setStatus("Restored weekly-notes.txt");
            }}
          >
            Restore attachment
          </Button>
        </div>
      )}

      <Attachment id="attach-long">
        <AttachmentType>PDF</AttachmentType>
        <div>
          <AttachmentName title="quarterly-research-synthesis-notes-and-appendix-2026-final-reviewed.pdf">
            quarterly-research-synthesis-notes-and-appendix-2026-final-reviewed.pdf
          </AttachmentName>
          <AttachmentMeta>2.4 MB · 18 pages</AttachmentMeta>
        </div>
        <AttachmentActions>
          <AttachmentAction
            id="attach-preview"
            aria-label="Preview quarterly research synthesis"
            onClick={() => setStatus("Previewed report")}
          >
            <Icon name="eye" />
          </AttachmentAction>
        </AttachmentActions>
      </Attachment>

      <Attachment id="attach-disabled">
        <AttachmentType aria-hidden="true">
          <Icon name="file-text" style={{ width: 16, height: 16 }} />
        </AttachmentType>
        <AttachmentName>metrics-export.csv</AttachmentName>
        <AttachmentActions>
          <AttachmentAction
            id="attach-disabled-btn"
            aria-label="Remove metrics export"
            disabled
          >
            <Icon name="trash-2" />
          </AttachmentAction>
        </AttachmentActions>
      </Attachment>

      <p id="attach-status" role="status" style={statusStyle}>
        {status}
      </p>
    </div>
  );
}
