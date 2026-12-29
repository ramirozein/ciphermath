import { Check, ChevronDown } from 'lucide-react';
import { useEffect, useId, useRef, useState } from 'react';
import { useSite } from '@/lib/siteContext';

export default function CategoryDropdown() {
    const { categories, category, directoryUrl } = useSite().props;
    const [open, setOpen] = useState(false);
    const container = useRef<HTMLDivElement>(null);
    const trigger = useRef<HTMLButtonElement>(null);
    const listId = useId();

    useEffect(() => {
        if (!open) return;
        function closeOutside(event: Event) {
            if (event.target instanceof Node && !container.current?.contains(event.target)) setOpen(false);
        }

        document.addEventListener('pointerdown', closeOutside);
        document.addEventListener('focusin', closeOutside);
        return () => {
            document.removeEventListener('pointerdown', closeOutside);
            document.removeEventListener('focusin', closeOutside);
        };
    }, [open]);

    if (!categories?.length) return null;

    return (
        <div
            ref={container}
            className="relative"
            onKeyDown={(event) => {
                if (open && event.key === 'Escape') {
                    event.preventDefault();
                    setOpen(false);
                    trigger.current?.focus();
                }
            }}
        >
            <button
                type="button"
                ref={trigger}
                aria-expanded={open}
                aria-controls={listId}
                className="group flex min-h-11 w-full items-center justify-between gap-2 rounded px-3.5 hover:bg-current/10 aria-expanded:bg-current/10"
                onClick={() => setOpen(!open)}
            >
                Categories
                <ChevronDown aria-hidden="true" size={17} className="group-aria-expanded:rotate-180" />
            </button>
            <ul
                id={listId}
                hidden={!open}
                className="pl-4 text-(--ink) min-[881px]:absolute min-[881px]:end-0 min-[881px]:top-full min-[881px]:mt-2 min-[881px]:min-w-52 min-[881px]:rounded-xl min-[881px]:border min-[881px]:border-(--divider) min-[881px]:bg-white min-[881px]:p-2 min-[881px]:shadow-md"
            >
                {categories.map((name) => (
                    <li key={name}>
                        <a
                            href={`${directoryUrl}?category=${encodeURIComponent(name)}`}
                            aria-current={name === category ? 'page' : undefined}
                            className="w-full justify-between gap-3 aria-[current=page]:text-(--ui-accent-text)"
                            onClick={() => setOpen(false)}
                        >
                            {name}
                            {name === category && <Check aria-hidden="true" size={18} />}
                        </a>
                    </li>
                ))}
            </ul>
        </div>
    );
}
