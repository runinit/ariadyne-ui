import * as React from "react";
import { REGEXP_ONLY_DIGITS_AND_CHARS } from "input-otp";
import { InputOTP, InputOTPGroup, InputOTPSeparator, InputOTPSlot } from "@/registry/cojeev/ui/input-otp";

export default function Specimen() {
  const [code, setCode] = React.useState("");
  const [completed, setCompleted] = React.useState(false);
  const stack = { display: "grid", gap: 16, justifyItems: "start" } as const;
  return (
    <div style={stack}>
      <InputOTP
        id="otp"
        maxLength={6}
        aria-label="Verification code"
        value={code}
        onChange={(next) => {
          if (next.length < 6) setCompleted(false);
          setCode(next);
        }}
        onComplete={() => setCompleted(true)}
      >
        <InputOTPGroup>
          <InputOTPSlot index={0} />
          <InputOTPSlot index={1} />
          <InputOTPSlot index={2} />
        </InputOTPGroup>
        <InputOTPSeparator />
        <InputOTPGroup>
          <InputOTPSlot index={3} />
          <InputOTPSlot index={4} />
          <InputOTPSlot index={5} />
        </InputOTPGroup>
      </InputOTP>
      <InputOTP id="prefilled" maxLength={6} aria-label="Prefilled code" defaultValue="123456">
        <InputOTPGroup>
          <InputOTPSlot index={0} />
          <InputOTPSlot index={1} />
          <InputOTPSlot index={2} />
        </InputOTPGroup>
        <InputOTPSeparator />
        <InputOTPGroup>
          <InputOTPSlot index={3} />
          <InputOTPSlot index={4} />
          <InputOTPSlot index={5} />
        </InputOTPGroup>
      </InputOTP>
      <InputOTP id="disabled" maxLength={4} aria-label="Disabled code" defaultValue="12" disabled>
        <InputOTPGroup>
          <InputOTPSlot index={0} />
          <InputOTPSlot index={1} />
          <InputOTPSlot index={2} />
          <InputOTPSlot index={3} />
        </InputOTPGroup>
      </InputOTP>
      <InputOTP
        id="alnum"
        maxLength={4}
        aria-label="Alphanumeric code"
        pattern={REGEXP_ONLY_DIGITS_AND_CHARS}
        inputMode="text"
        defaultValue="A1"
      >
        <InputOTPGroup>
          <InputOTPSlot index={0} />
          <InputOTPSlot index={1} />
          <InputOTPSlot index={2} />
          <InputOTPSlot index={3} />
        </InputOTPGroup>
      </InputOTP>
      <div id="otp-status" style={{ fontSize: "var(--fs-small)", color: "var(--v-text-2)" }}>
        {`Value: ${code} (${completed})`}
      </div>
    </div>
  );
}
