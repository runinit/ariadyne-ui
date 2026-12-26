import * as React from "react";
import { Button } from "@/registry/cojeev/ui/button";
import { Preview } from "@/registry/cojeev/ui/preview";

export default function Specimen() {
  return (
    <Preview
      title="A reusable example"
      code={'<Button variant="accent">Add a note</Button>'}
    >
      <Button variant="accent">Add a note</Button>
    </Preview>
  );
}
