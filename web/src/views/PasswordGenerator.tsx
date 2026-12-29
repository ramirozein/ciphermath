import { useState } from 'react';
import LocalTool, { CopyResult } from '../layouts/LocalTool';
import Button from '@/components/ui/button';
import { toolData, useToolRequest } from '@/lib/toolRequests';

type Props = { characterGroups: string[]; minLength: number; maxLength: number; defaultLength: number };

export default function PasswordGenerator({ characterGroups, minLength, maxLength, defaultLength }: Props) {
    const [length, setLength] = useState(defaultLength);
    const [groups, setGroups] = useState(characterGroups);
    const [password, setPassword] = useState('');
    const { busy, error, setError, submit } = useToolRequest();

    async function generate() {
        setPassword('');
        const result = await submit(
            'password-generator',
            { options: { length, groups } },
            toolData<{ password: string }>,
        );
        if (result) setPassword(result.password);
    }

    return (
        <LocalTool
            title="Password Generator"
            description="Create a random password with the length and character groups you need."
            notice="Your browser generates the password locally."
            busy={busy}
        >
            <label className="local-tool-field">
                <span>Password length · {length}</span>
                <input
                    type="range"
                    min={minLength}
                    max={maxLength}
                    value={length}
                    onChange={(event) => {
                        setLength(event.target.valueAsNumber);
                        setPassword('');
                        setError('');
                    }}
                />
            </label>
            <fieldset className="local-tool-checks">
                <legend>Character groups</legend>
                {characterGroups.map((group) => (
                    <label key={group}>
                        <input
                            type="checkbox"
                            checked={groups.includes(group)}
                            onChange={(event) => {
                                setGroups(
                                    event.target.checked ? [...groups, group] : groups.filter((item) => item !== group),
                                );
                                setPassword('');
                                setError('');
                            }}
                        />
                        {group}
                    </label>
                ))}
            </fieldset>
            {!groups.length && (
                <p className="secondary" role="status">
                    Select at least one character group.
                </p>
            )}
            <Button type="button" disabled={!groups.length} onClick={() => void generate()}>
                {busy ? 'Generating…' : password ? 'Regenerate password' : 'Generate password'}
            </Button>
            {error && (
                <p className="failure" role="alert">
                    {error}
                </p>
            )}
            {password && <CopyResult key={password} label="Password" value={password} />}
            <span className="sr-only" role="status">
                {password ? 'Password generated.' : ''}
            </span>
        </LocalTool>
    );
}
