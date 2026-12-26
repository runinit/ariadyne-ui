import {
  Body,
  BodySecondary,
  Caps,
  ControlText,
  Display,
  Hero,
  Identifier,
  Lead,
  Meta,
  SectionTitle,
  Title,
  Typography,
  Value,
} from "@/registry/cojeev/ui/typography";

export default function Specimen() {
  return (
    <div style={{ display: "grid", gap: 12, width: "100%", minWidth: 0 }}>
      <div id="type-hero-group" style={{ display: "grid", gap: 6, minWidth: 0 }}>
        <Caps>Everyday type</Caps>
        <Hero>Room to think.</Hero>
        <Display>
          42<span className="u">notes</span>
        </Display>
      </div>
      <Typography id="type-scale" style={{ gap: 8 }}>
        <SectionTitle>A considered collection</SectionTitle>
        <Title>Start with the useful details</Title>
        <Lead>Clear language gives ideas somewhere to land.</Lead>
        <Body>Body text keeps longer thoughts comfortable to read, with a steady rhythm.</Body>
        <BodySecondary>Secondary text adds context without competing.</BodySecondary>
        <div style={{ display: "flex", flexWrap: "wrap", alignItems: "baseline", gap: 12, minWidth: 0 }}>
          <ControlText>Save changes</ControlText>
          <Meta>Updated 09:41</Meta>
          <Value>
            128<span className="u">ms</span>
          </Value>
          <Identifier>note_7f3a</Identifier>
        </div>
      </Typography>
      <Typography id="type-prose" as="article" style={{ gap: 6 }}>
        <h2>Prose rules</h2>
        <p>
          {"Inline "}
          <code>code</code>
          {" and an "}
          <a id="prose-link" href="#prose-link">underlined link</a>
          {" inside prose."}
        </p>
        <ul>
          <li>First item keeps readable spacing.</li>
        </ul>
        <blockquote>A quiet note set off by a pink rule.</blockquote>
      </Typography>
    </div>
  );
}
