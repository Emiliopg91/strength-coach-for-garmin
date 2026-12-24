import Markdown, { Components } from "react-markdown";
import remarkGfm from "remark-gfm";
import "@/styles/Markdown.css";

// A link would take the app's window away from it, so it only shows its text
const components: Components = {
    a: ({ children, href }) => (
        <span className="markdown-link" title={href}>
            {children}
        </span>
    ),
    // An image would be downloaded without the user approving the access to the web
    img: ({ alt }) => <span>{alt}</span>,
};

type Props = {
    text: string;
    className?: string;
};

/** Text written in Markdown, with tables (GitHub flavor), shown with the styles of the app. */
export function MarkdownText({ text, className }: Props) {
    return (
        <div className={className ? `markdown ${className}` : "markdown"}>
            <Markdown remarkPlugins={[remarkGfm]} components={components}>
                {text}
            </Markdown>
        </div>
    );
}
