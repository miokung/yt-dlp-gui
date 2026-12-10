import type { ReactNode } from "react";
import { useT } from "../i18n";
import type { ReleaseNotes } from "../lib/types";

/**
 * Release notes from GitHub. Renders the common Markdown bits (headings,
 * bullet lists, **bold**, `code`, [links](https://...)) as React text, so the
 * notes can never inject HTML.
 */
export default function Changelog({ releases }: { releases: ReleaseNotes[] }) {
  const t = useT();
  if (releases.length === 0) return null;
  return (
    <div className="changelog">
      {releases.map((r) => (
        <section key={r.version}>
          <h3>
            {r.version}
            {r.date && <span className="changelog-date">{r.date}</span>}
          </h3>
          {r.body ? <Markdown text={r.body} /> : <p className="muted">{t.noNotes}</p>}
          <a href={r.url} target="_blank" rel="noreferrer" className="changelog-link">
            {t.viewOnGitHub}
          </a>
        </section>
      ))}
    </div>
  );
}

function Markdown({ text }: { text: string }) {
  const blocks: ReactNode[] = [];
  let list: string[] = [];
  let para: string[] = [];
  const flush = () => {
    if (para.length) {
      blocks.push(<p key={blocks.length}>{inline(para.join(" "))}</p>);
      para = [];
    }
    if (list.length) {
      blocks.push(
        <ul key={blocks.length}>
          {list.map((li, i) => (
            <li key={i}>{inline(li)}</li>
          ))}
        </ul>,
      );
      list = [];
    }
  };
  for (const raw of text.replace(/\r/g, "").split("\n")) {
    const line = raw.trim();
    const heading = /^#{1,6}\s+(.*)$/.exec(line);
    const bullet = /^[-*+]\s+(.*)$/.exec(line);
    if (!line) {
      flush();
    } else if (heading) {
      flush();
      blocks.push(<h4 key={blocks.length}>{inline(heading[1])}</h4>);
    } else if (bullet) {
      if (para.length) flush();
      list.push(bullet[1]);
    } else if (list.length && raw.startsWith(" ")) {
      list[list.length - 1] += " " + line; // wrapped bullet text
    } else {
      if (list.length) flush();
      para.push(line);
    }
  }
  flush();
  return <>{blocks}</>;
}

function inline(text: string): ReactNode[] {
  const parts = text.split(/(\*\*[^*]+\*\*|`[^`]+`|\[[^\]]+\]\([^)\s]+\))/);
  return parts.map((part, i) => {
    if (part.startsWith("**") && part.endsWith("**") && part.length > 4) {
      return <strong key={i}>{part.slice(2, -2)}</strong>;
    }
    if (part.startsWith("`") && part.endsWith("`") && part.length > 2) {
      return <code key={i}>{part.slice(1, -1)}</code>;
    }
    const link = /^\[([^\]]+)\]\(([^)\s]+)\)$/.exec(part);
    if (link) {
      return link[2].startsWith("https://") ? (
        <a key={i} href={link[2]} target="_blank" rel="noreferrer">
          {link[1]}
        </a>
      ) : (
        link[1]
      );
    }
    return part;
  });
}
