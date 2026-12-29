import { Fragment, useState } from 'react';
import Button from '@/components/ui/button';
import LocalTool from '@/layouts/LocalTool';
import { Failure } from '@/components/tools/ToolControls';
import { useToolRequest } from '@/lib/toolRequests';
import TextareaField from '@/components/ui/TextareaField';

type RegexReport = {
    matches: {
        start: number;
        end: number;
        groups: (string | null)[];
        named: [string, string | null][];
        clipped: boolean;
    }[];
    truncated: boolean;
};
const options = [
    ['g', 'Global'],
    ['i', 'Ignore case'],
    ['m', 'Multiline'],
    ['s', 'Dot all'],
    ['y', 'Sticky'],
] as const;

function Matches({ subject, report }: { subject: string; report: RegexReport }) {
    const { matches, truncated } = report;
    return (
        <section role="status" className="local-tool-result">
            <h2>
                {truncated ? 'First ' : ''}
                {matches.length} {matches.length === 1 ? 'match' : 'matches'}
            </h2>
            {matches.length > 0 && (
                <>
                    <pre className="regex-preview">
                        {matches.map(({ start, end }, i) => (
                            <Fragment key={start}>
                                {subject.slice(matches[i - 1]?.end ?? 0, start)}
                                <mark>{start === end ? '│' : subject.slice(start, end)}</mark>
                            </Fragment>
                        ))}
                        {subject.slice(matches[matches.length - 1].end)}
                    </pre>
                    <small>UTF-16 offsets start at 0 and exclude the end. A vertical bar marks an empty match.</small>
                    <ol className="developer-list">
                        {matches.map(({ start, end, groups, named, clipped }) => (
                            <li key={start}>
                                <strong>
                                    {start}–{end}
                                </strong>{' '}
                                <code>{JSON.stringify(subject.slice(start, end))}</code>
                                {groups.map((group, index) => (
                                    <div key={index}>
                                        Group {index + 1} ·{' '}
                                        <code>{group === null ? 'Unmatched' : JSON.stringify(group)}</code>
                                    </div>
                                ))}
                                {named.map(([name, value]) => (
                                    <div key={name}>
                                        {name} · <code>{value === null ? 'Unmatched' : JSON.stringify(value)}</code>
                                    </div>
                                ))}
                                {clipped && <small>Showing the first 20 capture groups.</small>}
                            </li>
                        ))}
                    </ol>
                </>
            )}
        </section>
    );
}

export default function RegexTester() {
    const [pattern, setPattern] = useState('(?<key>\\w+)=(\\d+)');
    const [flags, setFlags] = useState('g');
    const [subject, setSubject] = useState('width=640 height=480');
    const [report, setReport] = useState<RegexReport>();
    const { submitJson, busy, error, setError } = useToolRequest();
    function reset() {
        setReport(undefined);
        setError('');
    }
    async function run() {
        reset();
        if (!pattern || pattern.length > 4096 || subject.length > 250000) {
            setError('Use a pattern up to 4,096 characters and a test string up to 250,000 characters.');
            return;
        }
        setReport(await submitJson<RegexReport>('regex', { pattern, flags, subject }));
    }
    return (
        <LocalTool
            title="Regex Tester"
            description="Test Rust regular expressions and inspect captures and offsets."
            busy={busy}
            notice="Ciphermath uses fancy-regex with Unicode enabled. Results show up to 200 matches and preview 256 characters per capture."
        >
            <label className="local-tool-field">
                Pattern
                <input
                    className="bg-white font-mono wrap-anywhere"
                    spellCheck={false}
                    value={pattern}
                    onChange={(e) => {
                        reset();
                        setPattern(e.target.value);
                    }}
                />
                <small>Enter the pattern without surrounding slashes. Choose flags below.</small>
            </label>
            <fieldset className="local-tool-checks">
                <legend>Flags · {flags || 'none'}</legend>
                {options.map(([flag, name]) => (
                    <label key={flag}>
                        <input
                            type="checkbox"
                            checked={flags.includes(flag)}
                            onChange={(e) => {
                                reset();
                                setFlags(e.target.checked ? flags + flag : flags.replace(flag, ''));
                            }}
                        />
                        <span>
                            <code>{flag}</code> {name}
                        </span>
                    </label>
                ))}
            </fieldset>
            <TextareaField
                label="Test string"
                monospace
                rows={5}
                value={subject}
                onChange={(e) => {
                    reset();
                    setSubject(e.target.value);
                }}
                spellCheck={false}
            />
            <Button type="button" disabled={!pattern} onClick={run}>
                {busy ? 'Testing…' : 'Test regex'}
            </Button>
            <Failure error={error} />
            {report && <Matches subject={subject} report={report} />}
        </LocalTool>
    );
}
