import * as React from "react";
import {
  Pagination,
  PaginationContent,
  PaginationEllipsis,
  PaginationItem,
  PaginationLink,
  PaginationNext,
  PaginationPrevious,
} from "@/registry/cojeev/ui/pagination";

export default function Specimen() {
  const [customPage, setCustomPage] = React.useState(2);
  const stack = {
    display: "grid",
    gap: 20,
    maxWidth: 560,
    minWidth: 0,
  } as const;

  return (
    <div style={stack}>
      <Pagination id="pages" aria-label="Pages" defaultPage={1} totalPages={12} />
      <Pagination
        id="chapter"
        aria-label="Chapter"
        defaultPage={3}
        totalPages={12}
        appearance="chapter"
      />
      <Pagination
        id="jump"
        aria-label="Jump"
        defaultPage={2}
        totalPages={12}
        appearance="jump"
      />
      <Pagination id="composed" aria-label="Custom pagination">
        <PaginationContent>
          <PaginationItem>
            <PaginationPrevious
              disabled={customPage === 1}
              onClick={() => setCustomPage((p) => Math.max(1, p - 1))}
            />
          </PaginationItem>
          {[1, 2, 3].map((n) => (
            <PaginationItem key={n}>
              <PaginationLink isActive={customPage === n} asChild>
                <a
                  href={`#page-${n}`}
                  onClick={(event) => {
                    event.preventDefault();
                    setCustomPage(n);
                  }}
                >
                  {n}
                </a>
              </PaginationLink>
            </PaginationItem>
          ))}
          <PaginationItem>
            <PaginationEllipsis />
          </PaginationItem>
          <PaginationItem>
            <PaginationNext
              disabled={customPage === 3}
              onClick={() => setCustomPage((p) => Math.min(3, p + 1))}
            />
          </PaginationItem>
        </PaginationContent>
      </Pagination>
    </div>
  );
}
