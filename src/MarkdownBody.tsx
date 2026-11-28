import { lazy, Suspense, useState } from "react";
import Markdown from "react-markdown";
import remarkGfm from "remark-gfm";
import rehypeHighlight from "rehype-highlight";
import { parseVisualScene, type VisualScene } from "./visualScene";

const VisualExplanation = lazy(() => import("./VisualExplanation"));

function VisualPreview({ scene }: { scene: VisualScene }) {
  const [opened, setOpened] = useState(false);
  return <details className="visual-message" onToggle={event => setOpened(event.currentTarget.open)}>
    <summary>Open visual explanation · {scene.title}</summary>
    {opened && <Suspense fallback={<p role="status">Loading visual explanation…</p>}>
      <VisualExplanation scene={scene} />
    </Suspense>}
  </details>;
}

export default function MarkdownBody({ text, visual }: { text: string; visual?: boolean }) {
  return <div className="markdown"><Markdown remarkPlugins={[remarkGfm]} rehypePlugins={[rehypeHighlight]} components={{
    a: ({ children }) => <span className="markdown-link">{children}</span>,
    img: ({ alt }) => <span>{alt}</span>,
    pre: ({ node, children }) => {
      const code = node?.children[0];
      if (visual && code?.type === "element" && code.tagName === "code"
        && Array.isArray(code.properties.className) && code.properties.className.includes("language-continuum-scene")
        && code.children.every(child => child.type === "text")) {
        const scene = parseVisualScene(code.children.map(child => child.type === "text" ? child.value : "").join(""));
        if (scene) return <VisualPreview scene={scene} />;
      }
      return <pre>{children}</pre>;
    },
  }}>{text}</Markdown></div>;
}
