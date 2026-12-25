// Renders one specimen with upstream's React source, framed exactly as the gallery's `?only=` page.
import { createRoot } from "react-dom/client";

const query = new URLSearchParams(location.search);
const name = query.get("only");
document.documentElement.dataset.mode = query.get("mode") ?? "light";

const { default: Specimen } = await import(`./specimens/${name}.tsx`);
createRoot(document.getElementById("main")!).render(
  <main style={{ padding: "var(--s-8)" }}>
    <section id={name!}><Specimen /></section>
  </main>,
);
