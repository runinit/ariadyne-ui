import * as React from "react";
import {
  Breadcrumb,
  BreadcrumbBack,
  BreadcrumbEllipsis,
  BreadcrumbItem,
  BreadcrumbLink,
  BreadcrumbList,
  BreadcrumbPage,
  BreadcrumbSeparator,
} from "@/registry/cojeev/ui/breadcrumb";
import { Icon } from "@/registry/cojeev/ui/icon";

export default function Specimen() {
  const section = { marginBottom: 16 } as const;
  const label = { margin: "0 0 6px", fontSize: "var(--fs-meta)", color: "var(--v-text-2)" } as const;
  return (
    <>
      <div style={section}>
        <p style={label}>Default with back and ellipsis</p>
        <Breadcrumb>
          <BreadcrumbBack id="back" aria-label="Go to Projects" />
          <BreadcrumbList>
            <BreadcrumbItem>
              <BreadcrumbLink id="home-link" href="#library">Library</BreadcrumbLink>
            </BreadcrumbItem>
            <BreadcrumbSeparator />
            <BreadcrumbItem>
              <BreadcrumbEllipsis />
            </BreadcrumbItem>
            <BreadcrumbSeparator />
            <BreadcrumbItem>
              <BreadcrumbLink href="#projects">Projects</BreadcrumbLink>
            </BreadcrumbItem>
            <BreadcrumbSeparator />
            <BreadcrumbItem>
              <BreadcrumbPage>Garden journal</BreadcrumbPage>
            </BreadcrumbItem>
          </BreadcrumbList>
        </Breadcrumb>
      </div>
      <div style={section}>
        <p style={label}>Custom separator</p>
        <Breadcrumb>
          <BreadcrumbList>
            <BreadcrumbItem>
              <BreadcrumbLink href="#library">Library</BreadcrumbLink>
            </BreadcrumbItem>
            <BreadcrumbSeparator>/</BreadcrumbSeparator>
            <BreadcrumbItem>
              <BreadcrumbLink href="#notes">Field notes</BreadcrumbLink>
            </BreadcrumbItem>
            <BreadcrumbSeparator>/</BreadcrumbSeparator>
            <BreadcrumbItem>
              <BreadcrumbPage>Seeds</BreadcrumbPage>
            </BreadcrumbItem>
          </BreadcrumbList>
        </Breadcrumb>
      </div>
      <div style={section}>
        <p style={label}>Trail presentation</p>
        <Breadcrumb presentation="trail">
          <BreadcrumbList>
            <BreadcrumbItem>
              <BreadcrumbLink href="#library">Library</BreadcrumbLink>
            </BreadcrumbItem>
            <BreadcrumbSeparator />
            <BreadcrumbItem>
              <BreadcrumbLink href="#projects">Projects</BreadcrumbLink>
            </BreadcrumbItem>
            <BreadcrumbSeparator />
            <BreadcrumbItem>
              <BreadcrumbPage>
                <Icon name="file-text" size="sm" />
                Garden journal
              </BreadcrumbPage>
            </BreadcrumbItem>
          </BreadcrumbList>
        </Breadcrumb>
      </div>
      <div style={section}>
        <p style={label}>Pocket presentation</p>
        <Breadcrumb presentation="pocket">
          <BreadcrumbBack aria-label="Go to Projects" />
          <BreadcrumbList>
            <BreadcrumbItem>
              <BreadcrumbEllipsis />
            </BreadcrumbItem>
            <BreadcrumbSeparator />
            <BreadcrumbItem>
              <BreadcrumbLink href="#projects">Projects</BreadcrumbLink>
            </BreadcrumbItem>
            <BreadcrumbSeparator />
            <BreadcrumbItem>
              <BreadcrumbPage>
                <Icon name="file-text" size="sm" />
                Garden journal
              </BreadcrumbPage>
            </BreadcrumbItem>
          </BreadcrumbList>
        </Breadcrumb>
      </div>
      <div>
        <p style={label}>Directory presentation</p>
        <Breadcrumb presentation="directory">
          <BreadcrumbList>
            <BreadcrumbItem style={{ "--crumb-depth": 0 } as React.CSSProperties}>
              <BreadcrumbLink href="#library">Library</BreadcrumbLink>
            </BreadcrumbItem>
            <BreadcrumbItem style={{ "--crumb-depth": 1 } as React.CSSProperties}>
              <BreadcrumbSeparator />
              <BreadcrumbLink href="#projects">Projects</BreadcrumbLink>
            </BreadcrumbItem>
            <BreadcrumbItem style={{ "--crumb-depth": 2 } as React.CSSProperties}>
              <BreadcrumbSeparator />
              <BreadcrumbPage>
                <Icon name="file-text" size="sm" />
                Garden journal
              </BreadcrumbPage>
            </BreadcrumbItem>
          </BreadcrumbList>
        </Breadcrumb>
      </div>
    </>
  );
}
