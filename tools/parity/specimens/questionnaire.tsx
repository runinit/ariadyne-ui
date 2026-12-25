import * as React from "react";
import {
  Questionnaire,
  QuestionnaireLabel,
  QuestionnaireOption,
  QuestionnaireOptionBody,
  QuestionnaireOptions,
  QuestionnaireProgress,
  QuestionnaireQuestion,
  QuestionnaireWeekday,
  QuestionnaireWeekdays,
} from "@/registry/cojeev/ui/questionnaire";

const DAYS = [
  ["M", "Monday", false],
  ["T", "Tuesday", false],
  ["W", "Wednesday", true],
  ["Th", "Thursday", false],
  ["F", "Friday", false],
  ["S", "Saturday", false],
  ["Su", "Sunday", false],
] as const;

export default function Specimen() {
  const [rhythm, setRhythm] = React.useState<string | undefined>("daily");
  const [wed, setWed] = React.useState(false);
  const answered = (rhythm !== undefined ? 1 : 0) + (wed ? 1 : 0);

  return (
    <>
      <form id="quest-form" onSubmit={(e) => e.preventDefault()}>
        <Questionnaire style={{ gap: 12 }}>
          <QuestionnaireProgress value={answered} total={2} />
          <QuestionnaireQuestion style={{ gap: 8 }}>
            <legend style={{ marginBottom: 4, fontWeight: "var(--fw-semibold)" }}>
              Working rhythm
            </legend>
            <QuestionnaireOptions
              id="rhythm-group"
              name="rhythm"
              aria-label="Working rhythm"
              value={rhythm}
              onValueChange={setRhythm}
            >
              <QuestionnaireOption id="opt-daily" value="daily">
                <QuestionnaireOptionBody>
                  <b>Daily</b>
                  <small>Short check-in</small>
                </QuestionnaireOptionBody>
              </QuestionnaireOption>
              <QuestionnaireOption id="opt-locked" value="locked" disabled>
                <QuestionnaireOptionBody>
                  <b>Locked</b>
                  <small>Unavailable</small>
                </QuestionnaireOptionBody>
              </QuestionnaireOption>
              <QuestionnaireOption
                id="opt-weekly"
                value="weekly"
                selectorShape="pebble"
                selectorTone="blue"
              >
                <QuestionnaireOptionBody>
                  <b>Weekly</b>
                  <small>Friday note</small>
                </QuestionnaireOptionBody>
              </QuestionnaireOption>
            </QuestionnaireOptions>
          </QuestionnaireQuestion>
          <QuestionnaireWeekdays id="weekdays">
            {DAYS.map(([code, label, isWed]) =>
              isWed ? (
                <QuestionnaireWeekday key={code} id="day-wed">
                  <input
                    type="checkbox"
                    name="days"
                    value={code}
                    aria-label={label}
                    checked={wed}
                    onChange={(e) => setWed(e.target.checked)}
                  />
                  {code}
                </QuestionnaireWeekday>
              ) : (
                <QuestionnaireWeekday key={code}>
                  <input
                    type="checkbox"
                    name="days"
                    value={code}
                    aria-label={label}
                  />
                  {code}
                </QuestionnaireWeekday>
              ),
            )}
          </QuestionnaireWeekdays>
        </Questionnaire>
      </form>
      <div
        style={{
          display: "grid",
          gridTemplateColumns: "repeat(auto-fit,minmax(220px,1fr))",
          gap: 12,
          marginTop: 14,
        }}
      >
        <Questionnaire presentation="stacked" radius="soft">
          <QuestionnaireQuestion style={{ gap: 8, paddingBottom: 12 }}>
            <legend style={{ marginBottom: 0 }}>Stacked</legend>
            <QuestionnaireLabel>Pace</QuestionnaireLabel>
            <QuestionnaireOptions
              name="stacked-pace"
              aria-label="Stacked pace"
              defaultValue="calm"
            >
              <QuestionnaireOption
                value="calm"
                style={{ minHeight: 56, padding: "8px 12px" }}
              >
                <QuestionnaireOptionBody>
                  <b>Calm</b>
                </QuestionnaireOptionBody>
              </QuestionnaireOption>
            </QuestionnaireOptions>
          </QuestionnaireQuestion>
        </Questionnaire>
        <Questionnaire presentation="journey">
          <QuestionnaireQuestion style={{ gap: 8, paddingBottom: 12 }}>
            <legend style={{ marginBottom: 0 }}>Journey</legend>
            <QuestionnaireLabel>Step</QuestionnaireLabel>
            <QuestionnaireOptions
              name="journey-step"
              aria-label="Journey step"
              defaultValue="now"
              selectorShape="flower"
              selectorTone="olive"
            >
              <QuestionnaireOption
                value="now"
                style={{ minHeight: 56, padding: "8px 12px" }}
              >
                <QuestionnaireOptionBody>
                  <b>Now</b>
                </QuestionnaireOptionBody>
              </QuestionnaireOption>
            </QuestionnaireOptions>
          </QuestionnaireQuestion>
        </Questionnaire>
        <Questionnaire presentation="worksheet">
          <QuestionnaireQuestion style={{ gap: 8, paddingBottom: 12 }}>
            <legend style={{ marginBottom: 0 }}>Worksheet</legend>
            <QuestionnaireLabel>Scope</QuestionnaireLabel>
            <QuestionnaireOptions
              name="worksheet-scope"
              aria-label="Worksheet scope"
              defaultValue="team"
              selectorShape="circle"
              selectorTone="yellow"
            >
              <QuestionnaireOption
                value="team"
                style={{ minHeight: 56, padding: "8px 12px" }}
              >
                <QuestionnaireOptionBody>
                  <b>Team</b>
                </QuestionnaireOptionBody>
              </QuestionnaireOption>
            </QuestionnaireOptions>
          </QuestionnaireQuestion>
        </Questionnaire>
      </div>
    </>
  );
}
