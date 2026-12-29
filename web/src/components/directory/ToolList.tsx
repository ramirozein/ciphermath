import { ChevronRight } from 'lucide-react';
import ToolIcon from './ToolIcon';

export interface Tool {
    name: string;
    description: string;
    icon: string;
    category: string;
    page: { href: string } | null;
}

function ToolFeature({ tool }: { tool: Tool }) {
    const content = (
        <>
            <span className="tool-icon">
                <ToolIcon icon={tool.icon} />
            </span>
            <div className="min-w-0">
                <h2>{tool.name}</h2>
                <p className="mt-1 text-sm text-(--muted)">{tool.description}</p>
                {!tool.page && <p className="mt-1 text-sm text-(--ui-accent-text)">Coming soon</p>}
            </div>
            {tool.page && <ChevronRight size={18} aria-hidden="true" />}
        </>
    );
    return tool.page ? (
        <a href={tool.page.href} className="tool-row" aria-label={'Open ' + tool.name}>
            {content}
        </a>
    ) : (
        <article className="tool-row">{content}</article>
    );
}

export default function ToolList({
    tools,
    upcoming,
    reset,
}: {
    tools: Tool[];
    upcoming: string | null;
    reset: () => void;
}) {
    return (
        <>
            <p className="sr-only" role="status">
                {tools.length} {tools.length === 1 ? 'tool' : 'tools'} shown
            </p>
            {tools.length > 0 && (
                <ul className="tool-list">
                    {tools.map((tool) => (
                        <li key={tool.name}>
                            <ToolFeature tool={tool} />
                        </li>
                    ))}
                </ul>
            )}
            {upcoming && (
                <aside className="mt-8 text-sm text-(--muted)" aria-label="Upcoming category">
                    {upcoming} · Coming soon
                </aside>
            )}
            {tools.length === 0 && !upcoming && (
                <div className="no-tools">
                    <h2>No matching tools</h2>
                    <button className="link" type="button" onClick={reset}>
                        Reset filters
                    </button>
                </div>
            )}
        </>
    );
}
