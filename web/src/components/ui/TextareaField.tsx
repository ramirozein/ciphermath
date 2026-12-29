import type { ComponentProps, ReactNode } from 'react';

type TextareaFieldProps = ComponentProps<'textarea'> & {
    label: ReactNode;
    hint?: ReactNode;
    monospace?: boolean;
};

const textareaClasses = [
    'min-h-11 w-full min-w-0 resize-y rounded-xl border border-(--ui-border) px-3 py-2.5 font-[450]',
    'focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-(--ui-focus)',
    'forced-colors:border-[FieldText] forced-colors:focus-visible:outline-[Highlight]',
].join(' ');

export default function TextareaField({
    label,
    hint,
    monospace = false,
    className,
    wrap,
    ...props
}: TextareaFieldProps) {
    const surfaceClasses = monospace ? 'bg-white font-mono wrap-anywhere' : 'bg-white';
    const wrapClasses = wrap === 'off' ? 'overflow-x-auto text-sm whitespace-pre' : 'text-base';

    return (
        <label className="grid min-w-0 grid-cols-1 gap-[7px] font-[560]">
            {label}
            <textarea
                {...props}
                wrap={wrap}
                className={[textareaClasses, surfaceClasses, wrapClasses, className].filter(Boolean).join(' ')}
            />
            {hint && <small className="text-[13px] font-[450] text-(--muted)">{hint}</small>}
        </label>
    );
}
