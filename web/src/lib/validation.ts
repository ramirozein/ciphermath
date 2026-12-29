import type { Secret } from '@/components/tools/ToolControls';

export function passphraseError({ passphrase, confirmation }: Secret, minimum?: number) {
    if (!passphrase.trim()) return 'Enter a passphrase.';
    if (minimum !== undefined) {
        if (Array.from(passphrase).length < minimum) return 'Use at least ' + minimum + ' characters.';
        if (passphrase !== confirmation) return 'The passphrases do not match.';
    }
    return '';
}
