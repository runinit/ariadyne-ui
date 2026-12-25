import * as React from "react";
import {
  Alert,
  AlertActions,
  AlertBody,
  AlertClose,
  AlertDescription,
  AlertIcon,
  AlertKicker,
  AlertTitle,
  type AlertProps,
} from "@/registry/cojeev/ui/alert";
import { Button } from "@/registry/cojeev/ui/button";
import { Icon } from "@/registry/cojeev/ui/icon";

const tones: Array<[NonNullable<AlertProps["variant"]>, string, string]> = [
  ["default", "bell", "Default"],
  ["info", "info", "Info"],
  ["ok", "check", "Ok"],
  ["warn", "triangle-alert", "Warn"],
  ["danger", "octagon-alert", "Danger"],
  ["pink", "sparkles", "Pink"],
];

export default function Specimen() {
  const [dismissed, setDismissed] = React.useState(false);
  const toneGrid = {
    display: "grid",
    gridTemplateColumns: "repeat(auto-fit,minmax(158px,1fr))",
    gap: 8,
    marginBottom: 10,
  } as const;
  const presGrid = {
    display: "grid",
    gridTemplateColumns: "repeat(auto-fit,minmax(280px,1fr))",
    gap: 10,
  } as const;

  return (
    <>
      <div style={toneGrid}>
        {tones.map(([variant, icon, title]) => (
          <Alert
            key={variant}
            variant={variant}
            role={variant === "danger" ? "alert" : "status"}
          >
            <AlertIcon>
              <Icon name={icon} />
            </AlertIcon>
            <AlertBody>
              <AlertTitle>{title}</AlertTitle>
            </AlertBody>
          </Alert>
        ))}
      </div>
      <div style={presGrid}>
        <Alert id="alert-note" variant="info" presentation="note" role="status">
          <AlertIcon>
            <Icon name="info" />
          </AlertIcon>
          <AlertBody>
            <AlertKicker>Note</AlertKicker>
            <AlertTitle>Quiet reminder</AlertTitle>
            <AlertDescription>Local drafts stay on this device.</AlertDescription>
          </AlertBody>
        </Alert>
        <Alert id="alert-banner" variant="ok" presentation="banner" role="status">
          <AlertIcon>
            <Icon name="check" />
          </AlertIcon>
          <AlertBody>
            <AlertTitle>Ready to share</AlertTitle>
            <AlertDescription>All sections are checked.</AlertDescription>
            <AlertActions>
              <Button id="banner-action" size="sm" variant="outline">Review</Button>
            </AlertActions>
          </AlertBody>
        </Alert>
        {!dismissed ? (
          <Alert id="alert-dispatch" variant="warn" presentation="dispatch" role="status">
            <AlertIcon>
              <Icon name="triangle-alert" />
            </AlertIcon>
            <AlertBody>
              <AlertKicker>Dispatch</AlertKicker>
              <AlertTitle>Release ready</AlertTitle>
              <AlertDescription>Confirm notes before publishing.</AlertDescription>
              <AlertActions>
                <Button size="sm" variant="outline">Open notes</Button>
              </AlertActions>
            </AlertBody>
            <AlertClose id="dismiss-btn" onClick={() => setDismissed(true)}>
              <Icon name="close" />
            </AlertClose>
          </Alert>
        ) : (
          <div id="dismissed-state" className="v-message-example__restored">
            <p>Dispatch dismissed.</p>
            <Button
              id="restore-btn"
              variant="secondary"
              size="sm"
              onClick={() => setDismissed(false)}
            >
              Show dispatch
            </Button>
          </div>
        )}
      </div>
    </>
  );
}
