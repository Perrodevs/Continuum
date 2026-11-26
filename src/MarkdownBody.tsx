import Markdown from "react-markdown";
import remarkGfm from "remark-gfm";
import rehypeHighlight from "rehype-highlight";

export default function MarkdownBody({ text }: { text: string }) {
  return <div className="markdown"><Markdown remarkPlugins={[remarkGfm]} rehypePlugins={[rehypeHighlight]} components={{
    a: ({ children }) => <span className="markdown-link">{children}</span>,
    img: ({ alt }) => <span>{alt}</span>,
  }}>{text}</Markdown></div>;
}
