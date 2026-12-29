import type { ReactNode } from 'react';

interface Props<T extends string> {
    label: string;
    options: readonly T[];
    active: T;
    onSelect: (value: T) => void;
    render?: (value: T) => ReactNode;
    tone?: 'neutral' | 'accent';
    className?: string;
    buttonClassName?: string;
}

export default function Switcher<T extends string>({
    label,
    options,
    active,
    onSelect,
    render,
    tone = 'neutral',
    className = '',
    buttonClassName = '',
}: Props<T>) {
    const selectedText =
        tone === 'accent'
            ? 'aria-pressed:text-(--ui-accent-text) aria-pressed:shadow-[inset_0_-2px_var(--ui-focus)]'
            : 'aria-pressed:text-(--ui-accent-text)';

    const optionClasses = [
        'cursor-pointer px-1 py-[13px] text-sm font-[520] text-(--muted)',
        'hover:not-aria-pressed:text-(--ui-accent-text) motion-safe:transition-colors motion-safe:duration-300',
        'focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-(--ui-focus)',
        'forced-colors:focus-visible:outline-[Highlight]',
        selectedText,
        buttonClassName,
    ]
        .filter(Boolean)
        .join(' ');

    return (
        <div
            className={`relative grid auto-cols-[1fr] grid-flow-col border-b border-(--divider) ${className}`}
            role="group"
            aria-label={label}
        >
            {options.map((option) => (
                <button
                    key={option}
                    type="button"
                    className={optionClasses}
                    aria-pressed={active === option}
                    onClick={() => onSelect(option)}
                >
                    {render ? render(option) : option}
                </button>
            ))}
            {tone === 'neutral' && (
                <span
                    aria-hidden="true"
                    className="pointer-events-none absolute -bottom-px left-0 h-0.5 motion-safe:transition-transform motion-safe:duration-450 motion-safe:ease-[cubic-bezier(0.2,0.65,0.3,1)] bg-(--accent)"
                    style={{
                        width: `${100 / options.length}%`,
                        transform: `translateX(${options.indexOf(active) * 100}%)`,
                    }}
                />
            )}
        </div>
    );
}
