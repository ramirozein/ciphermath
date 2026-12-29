import './styles.css';
import { ChevronDown } from 'lucide-react';
import { useId, type ComponentProps, type ReactNode } from 'react';

type SelectProps = Omit<ComponentProps<'select'>, 'multiple' | 'size'> & {
    label: ReactNode;
    hideLabel?: boolean;
    placeholder?: string;
};

function Select({
    label,
    hideLabel,
    placeholder,
    id,
    children,
    value,
    defaultValue,
    className,
    ...props
}: SelectProps) {
    const fieldId = useId();
    const selectId = id ?? fieldId;

    return (
        <div className="grid min-w-0 grid-cols-1 gap-1.5 text-[15px] font-[560] text-(--ui-text) has-[select:disabled]:[&>label]:opacity-60">
            <label htmlFor={selectId} className={hideLabel ? 'sr-only' : 'px-0.5'}>
                {label}
            </label>
            <div className="relative text-(--muted) has-[select:disabled]:opacity-60">
                <select
                    {...props}
                    id={selectId}
                    value={value}
                    defaultValue={value === undefined ? (defaultValue ?? (placeholder ? '' : undefined)) : undefined}
                    className={[
                        'select-field-control peer block min-h-11 w-full min-w-0 cursor-pointer appearance-none rounded-xl',
                        'border border-(--ui-border) bg-white py-2.5 ps-3.5 pe-10 text-base font-normal text-(--ink)',
                        'focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-(--ui-focus)',
                        className,
                    ]
                        .filter(Boolean)
                        .join(' ')}
                >
                    {placeholder && (
                        <option value="" disabled data-select-placeholder>
                            {placeholder}
                        </option>
                    )}
                    {children}
                </select>
                <ChevronDown
                    size={20}
                    aria-hidden="true"
                    className="pointer-events-none absolute end-3.5 top-1/2 -translate-y-1/2 peer-open:rotate-180"
                />
            </div>
        </div>
    );
}

export default Select;
