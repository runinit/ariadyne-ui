import * as React from "react";
import { Icon, IconButton } from "@/registry/cojeev/ui/icon";
import { Tree, type TreeNode } from "@/registry/cojeev/ui/tree";

type RetryState = "error" | "loading" | "ready";

function buildNodes(retryState: RetryState, onMore: () => void): readonly TreeNode[] {
  const remote: TreeNode =
    retryState === "error"
      ? {
          id: "failed",
          label: "Remote references",
          kind: "folder",
          status: "error",
          message: "References were not supplied.",
        }
      : retryState === "loading"
        ? {
            id: "failed",
            label: "Remote references",
            kind: "folder",
            status: "loading",
            message: "Retrying the local example…",
          }
        : {
            id: "failed",
            label: "Remote references",
            kind: "folder",
            children: [{ id: "source", label: "source-note.md", kind: "file" }],
          };

  return [
    {
      id: "workspace",
      label: "Workspace",
      kind: "folder",
      children: [
        {
          id: "drafts",
          label: "drafts",
          kind: "folder",
          children: [
            { id: "morning", label: "morning-walk.md", kind: "file" },
            {
              id: "branch-ledger",
              label: "the-branch-ledger-keeps-its-full-accessible-name.md",
              kind: "file",
              trailing: (
                <IconButton
                  id="tree-more"
                  size="sm"
                  aria-label="More actions for the branch ledger note"
                  onClick={onMore}
                >
                  <Icon name="ellipsis" size="sm" feedback={false} />
                </IconButton>
              ),
            },
            { id: "evening", label: "evening-light.md", kind: "file" },
          ],
        },
        {
          id: "chapters",
          label: "chapters",
          kind: "folder",
          children: [
            { id: "chapter-one", label: "01-small-beginnings.md", kind: "file" },
          ],
        },
      ],
    },
    {
      id: "empty",
      label: "Empty archive",
      kind: "folder",
      children: [],
    },
    {
      id: "loading",
      label: "Incoming notes",
      kind: "folder",
      status: "loading",
      message: "Waiting for supplied notes…",
    },
    remote,
    {
      id: "older",
      label: "Older notes",
      kind: "folder",
      truncated: true,
      children: [{ id: "archive-1", label: "archive-1.md", kind: "file" }],
    },
    {
      id: "locked",
      label: "Locked record",
      kind: "file",
      disabled: true,
    },
  ];
}

export default function Specimen() {
  const [expanded, setExpanded] = React.useState([
    "workspace",
    "drafts",
    "empty",
    "loading",
    "failed",
    "older",
  ]);
  const [selected, setSelected] = React.useState<string | undefined>("branch-ledger");
  const [retryState, setRetryState] = React.useState<RetryState>("error");
  const [announcement, setAnnouncement] = React.useState(
    "Branch state is supplied by this local example.",
  );
  const onMore = React.useCallback(() => {
    setAnnouncement("The note action stayed separate from selection.");
  }, []);
  const nodes = React.useMemo(
    () => buildNodes(retryState, onMore),
    [retryState, onMore],
  );

  return (
    <section className="v-tree-example" data-compact="true">
      <div className="v-tree-example__card">
        <Tree
          id="tree-main"
          aria-label="Example project files"
          nodes={nodes}
          expandedIds={expanded}
          selectedId={selected}
          onExpandedChange={(id, open) => {
            setExpanded((ids) =>
              open
                ? [...new Set([...ids, id])]
                : ids.filter((value) => value !== id),
            );
            setAnnouncement(`${open ? "Expanded" : "Collapsed"} ${id}.`);
          }}
          onSelectionChange={(id) => {
            setSelected(id);
            setAnnouncement(`Selected ${id}.`);
          }}
          onRetry={(id) => {
            if (id !== "failed") return;
            setRetryState("ready");
            setAnnouncement("The local example supplied one reference.");
          }}
        />
      </div>
      <p className="v-tree-example__status" role="status">
        {announcement}
      </p>
    </section>
  );
}
