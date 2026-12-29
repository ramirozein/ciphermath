import { useId, type ComponentProps, type ReactNode } from 'react';
import { Search, X } from 'lucide-react';

type SearchFieldProps = Omit<ComponentProps<'input'>, 'type'> & {
    label: ReactNode;
    hideLabel?: boolean;
    onClear?: () => void;
    clearLabel?: string;
};

const inputClasses = [
    'min-h-11 min-w-0 flex-1 rounded-full bg-transparent py-2.5 ps-[42px] pe-3.5 text-base font-[450] text-(--ui-text)',
    'placeholder:text-(--ui-muted) focus-visible:outline-hidden disabled:cursor-not-allowed',
    'aria-[invalid=true]:ring-1 aria-[invalid=true]:ring-(--ui-danger-text)',
    'user-invalid:ring-1 user-invalid:ring-(--ui-danger-text)',
].join(' ');

const clearButtonClasses = [
    'grid w-11 shrink-0 cursor-pointer place-items-center rounded-full',
    'hover:not-disabled:text-(--ui-text) disabled:cursor-not-allowed disabled:opacity-100',
    'focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-(--ui-focus) forced-colors:focus-visible:outline-[Highlight]',
].join(' ');

function SearchField({
    label,
    hideLabel,
    id,
    onClear,
    clearLabel = 'Clear search',
    disabled,
    className,
    ...props
}: SearchFieldProps) {
    const fieldId = useId();
    const inputId = id ?? fieldId;

    return (
        <div className="grid min-w-0 grid-cols-1 gap-1.5 text-[15px] font-[560] text-(--ui-text) has-[input:disabled]:[&>label]:opacity-60">
            <label htmlFor={inputId} className={hideLabel ? 'sr-only' : 'px-0.5'}>
                {label}
            </label>
            <div className="relative flex rounded-xl border border-(--ui-border) bg-white focus-within:outline-2 focus-within:outline-offset-2 focus-within:outline-(--ui-focus) has-[input:disabled]:opacity-60">
                <Search
                    size={20}
                    aria-hidden="true"
                    className="pointer-events-none absolute inset-s-3.5 top-1/2 -translate-y-1/2 text-(--muted)"
                />
                <input
                    {...props}
                    id={inputId}
                    type="search"
                    disabled={disabled}
                    className={[inputClasses, onClear && '[&::-webkit-search-cancel-button]:hidden', className]
                        .filter(Boolean)
                        .join(' ')}
                />
                {onClear && (
                    <button
                        type="button"
                        className={clearButtonClasses}
                        aria-label={clearLabel}
                        disabled={disabled}
                        onClick={onClear}
                    >
                        <X size={20} aria-hidden="true" />
                    </button>
                )}
            </div>
        </div>
    );
}

export default SearchField;
