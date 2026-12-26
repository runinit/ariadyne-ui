import * as React from "react";
import {
  AppearanceControls,
  AppearanceMenu,
  AppearanceProvider,
  defaultAppearance,
  type AppearanceSettings,
} from "@/registry/cojeev/ui/appearance";

export default function Specimen() {
  const [settings, setSettings] = React.useState<AppearanceSettings>(defaultAppearance);

  return (
    <AppearanceProvider>
      <div style={{ display: "grid", gap: 20, maxWidth: 420, width: "100%" }}>
        <div style={{ display: "flex", alignItems: "center", gap: 12, flexWrap: "wrap" }}>
          <AppearanceMenu className="menu-default" />
          <AppearanceMenu compact className="menu-compact" />
          <AppearanceMenu responsive className="menu-responsive" />
        </div>
        <AppearanceControls
          id="appearance-controls"
          value={settings}
          onValueChange={setSettings}
        />
      </div>
    </AppearanceProvider>
  );
}
