import { Fragment, useState } from 'react';
import Button from '@/components/ui/button';
import { useToolRequest } from '@/lib/toolRequests';
import LocalTool from '@/layouts/LocalTool';
import { Failure } from '@/components/tools/ToolControls';

type Report = {
    score: number;
    length: number;
    theoretical: number;
    bits: number;
    patterns: string[];
    feedback: { warning: string | null; suggestions: string[] };
    estimates: [string, string][];
};
const labels = ['Very weak', 'Weak', 'Fair', 'Strong', 'Very strong'];

export default function PasswordStrength() {
    const [value, setValue] = useState('');
    const [visible, setVisible] = useState(false);
    const [report, setReport] = useState<Report>();
    const { submitJson, busy, error, setError } = useToolRequest();
    const tooLong = Array.from(value).length > 100;
    async function analyze() {
        if (!value || tooLong) return;
        const result = await submitJson<Report>('password-strength', { password: value });
        if (result) {
            setReport(result);
            setVisible(false);
            setValue('');
        }
    }
    return (
        <LocalTool
            busy={busy}
            title="Password Strength Analyzer"
            description="See how predictable a password is and what makes it easier to guess."
            notice="Analysis uses English and Spanish dictionaries. Estimates depend on the guessing model."
        >
            <label className="local-tool-field">
                Password
                <input
                    autoComplete="off"
                    autoCapitalize="off"
                    spellCheck={false}
                    type={visible ? 'text' : 'password'}
                    value={value}
                    onChange={(e) => {
                        setError('');
                        setValue(e.target.value);
                        setReport(undefined);
                    }}
                />
            </label>
            <label className="tool-check">
                <input type="checkbox" checked={visible} onChange={() => setVisible(!visible)} />
                Show password
            </label>
            <p>Analyze sends the password to Ciphermath. Use a sample instead of an active password.</p>
            <Button type="button" disabled={!value || tooLong} onClick={analyze}>
                {busy ? 'Analyzing…' : 'Analyze password'}
            </Button>
            <Failure error={tooLong ? 'Analysis supports up to 100 characters.' : error} />
            {report && (
                <div className="local-tool-result" role="status">
                    <h2>
                        {labels[report.score]} · {report.score}/4
                    </h2>
                    <meter
                        min={0}
                        max={5}
                        low={2}
                        high={4}
                        optimum={5}
                        value={report.score + 1}
                        aria-label="Strength"
                    />
                    <dl className="tool-stats">
                        <dt>Length</dt>
                        <dd>{report.length} characters</dd>
                        <dt>Theoretical entropy</dt>
                        <dd>{report.theoretical.toFixed(1)} bits</dd>
                        <dt>Estimated guessing strength</dt>
                        <dd>{report.bits.toFixed(1)} bits</dd>
                    </dl>
                    <small>
                        Theoretical entropy assumes uniform random choices from the character groups used. Guessing
                        strength accounts for predictable patterns.
                    </small>
                    {report.patterns.length > 0 && <p>Patterns detected · {report.patterns.join(', ')}</p>}
                    {report.feedback.warning && <strong>{report.feedback.warning}</strong>}
                    {report.feedback.suggestions.map((t) => (
                        <p key={t}>{t}</p>
                    ))}
                    <h3>Estimated guessing time</h3>
                    <dl className="tool-stats">
                        {report.estimates.map(([label, time]) => (
                            <Fragment key={label}>
                                <dt>{label}</dt>
                                <dd>{time}</dd>
                            </Fragment>
                        ))}
                    </dl>
                    <small>
                        Estimates depend on the assumed guessing rate, password reuse, hashing algorithm and hardware.
                        Use a unique password for each account.
                    </small>
                </div>
            )}
        </LocalTool>
    );
}
