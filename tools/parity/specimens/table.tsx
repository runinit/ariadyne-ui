import * as React from "react";
import {
  Table,
  TableBody,
  TableCaption,
  TableCell,
  TableContainer,
  TableFooter,
  TableHead,
  TableHeader,
  TableRow,
} from "@/registry/cojeev/ui/table";

export default function Specimen() {
  const [rtl, setRtl] = React.useState(false);
  const [selected, setSelected] = React.useState("01");
  const [scrollEvents, setScrollEvents] = React.useState(0);

  return (
    <div style={{ display: "grid", gap: 12, width: "100%", minWidth: 0 }}>
      <div
        style={{
          display: "flex",
          alignItems: "center",
          gap: 12,
          flexWrap: "wrap",
          fontSize: 12,
          color: "var(--v-text-2)",
        }}
      >
        <button
          id="toggle-rtl"
          type="button"
          style={{
            minHeight: 32,
            padding: "0 10px",
            border: "1px solid var(--v-border)",
            borderRadius: 8,
            background: "var(--card)",
            color: "var(--v-text)",
            cursor: "pointer",
          }}
          onClick={() => setRtl((v) => !v)}
        >
          {rtl ? "Direction: RTL" : "Direction: LTR"}
        </button>
        <span id="selected-note">{`Selected: ${selected}`}</span>
        <span id="scroll-count">{`Scrolls: ${scrollEvents}`}</span>
      </div>
      <TableContainer
        id="ledger-container"
        dir={rtl ? "rtl" : "ltr"}
        aria-label="Notebook ledger"
        onScroll={() => setScrollEvents((n) => n + 1)}
      >
        <Table appearance="ledger">
          <TableCaption>
            Ledger — compact register with footer totals
          </TableCaption>
          <TableHeader>
            <TableRow>
              <TableHead>Note</TableHead>
              <TableHead>Status</TableHead>
              <TableHead>Updated</TableHead>
              <TableHead numeric>Words</TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            <TableRow
              id="ledger-row-1"
              tabIndex={0}
              aria-selected={selected === "01" ? "true" : undefined}
              onClick={() => setSelected("01")}
              onKeyDown={(e) => {
                if (e.key === "Enter" || e.key === " ") {
                  e.preventDefault();
                  setSelected("01");
                }
              }}
            >
              <TableCell>
                <div className="v-table__record">
                  <span className="v-table__record-number">01</span>
                  <b>Morning notes</b>
                </div>
              </TableCell>
              <TableCell>
                <span className="v-table__status" data-ready="false">
                  Draft
                </span>
              </TableCell>
              <TableCell>Today</TableCell>
              <TableCell numeric>230</TableCell>
            </TableRow>
            <TableRow
              id="ledger-row-2"
              tabIndex={0}
              aria-selected={selected === "02" ? "true" : undefined}
              onClick={() => setSelected("02")}
              onKeyDown={(e) => {
                if (e.key === "Enter" || e.key === " ") {
                  e.preventDefault();
                  setSelected("02");
                }
              }}
            >
              <TableCell>
                <div className="v-table__record">
                  <span className="v-table__record-number">02</span>
                  <b>Reading list</b>
                </div>
              </TableCell>
              <TableCell>
                <span className="v-table__status" data-ready="true">
                  Ready
                </span>
              </TableCell>
              <TableCell>Yesterday</TableCell>
              <TableCell numeric data-unavailable="true">
                —
              </TableCell>
            </TableRow>
          </TableBody>
          <TableFooter>
            <TableRow>
              <TableCell colSpan={3}>Total words</TableCell>
              <TableCell numeric>230</TableCell>
            </TableRow>
          </TableFooter>
        </Table>
      </TableContainer>
      <TableContainer id="rich-container" aria-label="Rich notebook record">
        <Table appearance="rich">
          <TableHeader>
            <TableRow>
              <TableHead>Record</TableHead>
              <TableHead>Status</TableHead>
              <TableHead numeric>Words</TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            <TableRow>
              <TableCell>
                <div className="v-table__record">
                  <span className="v-table__record-number">03</span>
                  <span>
                    <b>Project ideas</b>
                    <small>Small possibilities, still taking shape.</small>
                  </span>
                </div>
              </TableCell>
              <TableCell>
                <span className="v-table__status" data-ready="true">
                  Ready
                </span>
                <small className="v-table__updated">Monday</small>
              </TableCell>
              <TableCell numeric>450</TableCell>
            </TableRow>
          </TableBody>
        </Table>
      </TableContainer>
      <TableContainer
        id="comparison-container"
        aria-label="Compare notebook records"
      >
        <Table appearance="comparison">
          <TableCaption>
            Comparison — side by side with row headers
          </TableCaption>
          <TableHeader>
            <TableRow>
              <TableHead>Record</TableHead>
              <TableHead>
                <span className="v-table__record-number">04</span>
                <b>Weekend plan</b>
              </TableHead>
              <TableHead>
                <span className="v-table__record-number">06</span>
                <b>A blank page</b>
              </TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            <TableRow>
              <TableHead scope="row">Status</TableHead>
              <TableCell>
                <span className="v-table__status" data-ready="true">
                  Ready
                </span>
              </TableCell>
              <TableCell>
                <span className="v-table__status" data-ready="false">
                  Draft
                </span>
              </TableCell>
            </TableRow>
            <TableRow>
              <TableHead scope="row">Words</TableHead>
              <TableCell numeric>80</TableCell>
              <TableCell numeric>0</TableCell>
            </TableRow>
          </TableBody>
        </Table>
      </TableContainer>
    </div>
  );
}
