import { runTool } from '@/js/wasm/client';
import '../styles/directory.css';
import { useEffect, useRef, useState } from 'react';
import ToolList, { type Tool } from '@/components/directory/ToolList';
import SearchField from '@/components/ui/search';
import { Search } from 'lucide-react';
import Select from '@/components/ui/select';
import Switcher from '../components/ui/Switcher';

interface DirectoryProps {
    tools: Tool[];
    categories: string[];
    counts: Record<string, number>;
    query: string;
    category: string | null;
    availability: string | null;
    upcoming: string | null;
    directoryUrl: string;
}

function Directory(initial: DirectoryProps) {
    const { categories, directoryUrl } = initial;
    const [{ tools, counts, upcoming }, setDirectory] = useState(initial);
    const pending = useRef<AbortController | null>(null);
    const options = ['All tools', ...categories];
    const [filters, setFilters] = useState({
        category: initial.category ?? 'All tools',
        availability: initial.availability ?? 'all',
        query: initial.query,
    });
    const { category, availability, query } = filters;
    const [failed, setFailed] = useState(false);
    const timer = useRef<number | undefined>(undefined);
    useEffect(() => {
        function readLocation() {
            const params = new URLSearchParams(window.location.search);
            const query = params.get('q') ?? '';
            const category = params.get('category') ?? 'All tools';
            const availability = params.get('availability') ?? 'all';
            if (params.size) {
                setSearching(Boolean(query));
                update({ query, category, availability });
            }
        }
        readLocation();
        return () => {
            window.clearTimeout(timer.current);
            pending.current?.abort();
        };
    }, []);

    function update(change: Partial<typeof filters>, delay = 0) {
        const next = { ...filters, ...change };
        if (
            next.query.length > 100 ||
            !options.includes(next.category) ||
            !['all', 'available', 'upcoming'].includes(next.availability)
        )
            return;
        setFilters(next);
        window.clearTimeout(timer.current);
        pending.current?.abort();
        timer.current = window.setTimeout(async () => {
            const params = new URLSearchParams();
            if (next.category !== 'All tools') params.set('category', next.category);
            if (next.availability !== 'all') params.set('availability', next.availability);
            if (next.query) params.set('q', next.query);
            history.replaceState(null, '', directoryUrl + (params.size ? '?' + params : '') + location.hash);
            const controller = new AbortController();
            pending.current = controller;
            try {
                const result = await runTool('directory', { options: Object.fromEntries(params) }, controller);
                if (controller.signal.aborted) return;
                if (result.kind !== 'data') throw new Error('Directory unavailable');
                setDirectory(result.data as DirectoryProps);
                setFailed(false);
            } catch {
                if (!controller.signal.aborted) setFailed(true);
            }
        }, delay);
    }

    const search = useRef<HTMLInputElement>(null);
    const searchButton = useRef<HTMLButtonElement>(null);
    const [searching, setSearching] = useState(Boolean(query));

    function showSearch() {
        setSearching(true);
        requestAnimationFrame(() => {
            search.current?.focus({ preventScroll: true });
            search.current?.select();
        });
    }

    useEffect(() => {
        function focusSearch(event: KeyboardEvent) {
            if (
                (event.metaKey || event.ctrlKey) &&
                event.key.toLowerCase() === 'k' &&
                !document.querySelector('dialog[open]')
            ) {
                event.preventDefault();
                showSearch();
                (search.current ?? searchButton.current)?.scrollIntoView({ block: 'nearest' });
            }
        }

        window.addEventListener('keydown', focusSearch);
        return () => window.removeEventListener('keydown', focusSearch);
    }, []);

    function clearSearch(reset = false) {
        update(reset ? { category: 'All tools', availability: 'all', query: '' } : { query: '' });
        setSearching(false);
        requestAnimationFrame(() => searchButton.current?.focus());
    }

    return (
        <main id="overview" className="directory">
            <div className="directory-heading">
                <h1>Tool Directory</h1>
                <p>Convert images, protect files and test code in your browser.</p>
            </div>
            <section id="tools" aria-label="Tools">
                <div className="tool-controls">
                    <div className="tool-search">
                        {searching ? (
                            <SearchField
                                label="Search tools"
                                hideLabel
                                ref={search}
                                maxLength={100}
                                placeholder="Search tools"
                                value={query}
                                onChange={(event) => update({ query: event.target.value }, 200)}
                                onClear={() => clearSearch()}
                                onKeyDown={(event) => {
                                    if (event.key === 'Escape') {
                                        event.preventDefault();
                                        clearSearch();
                                    }
                                }}
                            />
                        ) : (
                            <button
                                type="button"
                                ref={searchButton}
                                className="flex min-h-[46px] items-center gap-2 rounded-xl border border-(--ui-border) bg-white px-3.5 text-(--muted) hover:border-(--ink)"
                                onClick={showSearch}
                                aria-label="Search tools"
                                aria-keyshortcuts="Control+k Meta+k"
                                title="Search tools (Ctrl/⌘ K)"
                            >
                                <Search size={20} aria-hidden="true" />
                                <span>
                                    Search<span className="max-[480px]:hidden"> tools</span>
                                </span>
                                <kbd aria-hidden="true" className="ml-auto hidden font-sans text-xs sm:inline">
                                    ⌘ / Ctrl K
                                </kbd>
                            </button>
                        )}
                    </div>
                    <div className="tool-availability">
                        <Select
                            label="Tool availability"
                            hideLabel
                            value={availability}
                            onChange={(event) => update({ availability: event.target.value })}
                        >
                            <option value="all">All statuses</option>
                            <option value="available">Available</option>
                            <option value="upcoming">Coming soon</option>
                        </Select>
                    </div>
                    <Switcher
                        label="Tool categories"
                        tone="accent"
                        className="tool-categories"
                        buttonClassName="wrap-anywhere"
                        options={options}
                        active={category}
                        onSelect={(category) => update({ category })}
                        render={(option) => (
                            <>
                                {option}
                                <span className="ml-2 text-xs font-[450] max-[601px]:hidden">{counts[option]}</span>
                            </>
                        )}
                    />
                </div>
                {failed ? (
                    <div role="alert" className="py-8 text-center">
                        <p>Couldn’t load the tools. Check your connection and try again.</p>
                        <button
                            type="button"
                            className="min-h-11 font-medium text-(--ui-accent-text) underline"
                            onClick={() => update({})}
                        >
                            Retry
                        </button>
                    </div>
                ) : (
                    <ToolList tools={tools} upcoming={upcoming} reset={() => clearSearch(true)} />
                )}
            </section>
        </main>
    );
}

Directory.layout = () => ({
    headerClassName: 'directory-header',
    headerLinks: [{ href: '#tools', label: 'All Tools' }],
});

export default Directory;
