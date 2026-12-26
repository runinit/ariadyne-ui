import * as React from "react";
import { DataTable } from "@/registry/cojeev/ui/data-table";
import { Button } from "@/registry/cojeev/ui/button";

type RecordRow = {
  id: string;
  name: string;
  status: "Draft" | "Ready";
  words: number;
};

const RECORDS: RecordRow[] = [
  { id: "01", name: "Morning notes", status: "Draft", words: 230 },
  { id: "02", name: "Reading list", status: "Ready", words: 125 },
  { id: "03", name: "Project ideas", status: "Draft", words: 450 },
  { id: "04", name: "Weekend plan", status: "Ready", words: 80 },
  { id: "05", name: "Small discoveries", status: "Ready", words: 312 },
  { id: "06", name: "A blank page", status: "Draft", words: 0 },
];

export default function Specimen() {
  const [selected, setSelected] = React.useState("");
  const [pinned, setPinned] = React.useState<string[]>([]);

  return (
    <div style={{ display: "grid", gap: 12, width: "100%", minWidth: 0 }}>
      <DataTable
        id="data-table-demo"
        appearance="ledger"
        aria-label="Notebook records"
        data={RECORDS}
        getRowId={(row) => row.id}
        pageSize={3}
        caption="Notebook records — sort, filter or select a note"
        onRowClick={(row) => setSelected(row.name)}
        filters={[
          {
            id: "ready",
            label: "Ready",
            predicate: (row) => row.status === "Ready",
          },
          {
            id: "draft",
            label: "Draft",
            predicate: (row) => row.status === "Draft",
          },
          {
            id: "empty",
            label: "Empty",
            predicate: () => false,
          },
        ]}
        columns={[
          {
            id: "name",
            header: "Note",
            sortValue: (row) => row.name,
            cell: (row) => (
              <div className="v-table__record">
                <span className="v-table__record-number">{row.id}</span>
                <b>{row.name}</b>
              </div>
            ),
          },
          {
            id: "status",
            header: "Status",
            sortValue: (row) => row.status,
            cell: (row) => (
              <span
                className="v-table__status"
                data-ready={row.status === "Ready" ? "true" : "false"}
              >
                {row.status}
              </span>
            ),
          },
          {
            id: "words",
            header: "Words",
            numeric: true,
            sortValue: (row) => row.words,
            cell: (row) => row.words,
          },
          {
            id: "action",
            header: "Action",
            cell: (row) => {
              const isPinned = pinned.includes(row.id);
              const verb = isPinned ? "Unpin" : "Pin";
              return (
                <Button
                  type="button"
                  variant={isPinned ? "accent" : "outline"}
                  size="sm"
                  data-stable-hit=""
                  aria-label={`${verb} ${row.name}`}
                  aria-pressed={isPinned}
                  onClick={() =>
                    setPinned((old) =>
                      old.includes(row.id)
                        ? old.filter((id) => id !== row.id)
                        : [...old, row.id],
                    )
                  }
                >
                  {verb}
                </Button>
              );
            },
          },
        ]}
      />
      <div
        id="dt-receipt"
        role="status"
        style={{
          display: "flex",
          alignItems: "center",
          justifyContent: "space-between",
          gap: 12,
          flexWrap: "wrap",
          fontSize: 12,
          color: "var(--v-text-2)",
        }}
      >
        <span id="dt-selected">
          {selected ? `Selected: ${selected}` : "Selected: none"}
        </span>
        <span id="dt-pinned">{`Pinned: ${pinned.length}`}</span>
      </div>
    </div>
  );
}
