import { expect, it } from 'bun:test';
import { passphraseError } from '../src/lib/validation';

it('validates new passphrases by code point and requires an exact match', () => {
    const passphrase = '🔑'.repeat(15);
    expect(passphraseError({ passphrase, confirmation: passphrase }, 15)).toBe('');
    expect(passphraseError({ passphrase, confirmation: passphrase }, 16)).toContain('16');
    expect(passphraseError({ passphrase, confirmation: passphrase + ' ' }, 15)).toContain('match');
});

it('requires a nonblank passphrase for existing encrypted data', () => {
    expect(passphraseError({ passphrase: '  ', confirmation: '' })).toBeTruthy();
    expect(passphraseError({ passphrase: 'existing', confirmation: '' })).toBe('');
});
