import './styles.css';
import type { ComponentProps } from 'react';

export type ButtonVariant = 'primary' | 'secondary' | 'tertiary' | 'outline' | 'ghost' | 'danger' | 'danger-soft';

type ButtonProps = ComponentProps<'button'> & { variant?: ButtonVariant };
type ButtonLinkProps = ComponentProps<'a'> & { variant?: ButtonVariant };

const buttonClasses = [
    'ui-button inline-flex min-h-11 max-w-full cursor-pointer items-center justify-center gap-2',
    'rounded-full border border-(--button-border) bg-(--button-fill) px-[var(--button-padding-x,18px)] py-2.5',
    'text-center text-base/5 font-[560] text-(--button-text) wrap-anywhere motion-safe:transition-colors',
    'hover:not-disabled:bg-(--button-hover) active:not-disabled:bg-(--button-active)',
    'disabled:cursor-not-allowed disabled:opacity-55',
    'focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-(--ui-focus)',
    'forced-colors:border-[ButtonText] forced-colors:focus-visible:outline-[Highlight]',
].join(' ');

function buttonClassName(className?: string) {
    return className ? `${buttonClasses} ${className}` : buttonClasses;
}

export default function Button({ variant = 'primary', type = 'button', className, ...props }: ButtonProps) {
    return <button {...props} type={type} className={buttonClassName(className)} data-variant={variant} />;
}

export function ButtonLink({ variant = 'primary', className, ...props }: ButtonLinkProps) {
    return <a {...props} className={buttonClassName(className)} data-variant={variant} />;
}
