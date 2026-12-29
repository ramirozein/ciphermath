import { useEffect, useState } from 'react';
import Button from '@/components/ui/button';
import Select from '@/components/ui/select';
import LocalTool from '@/layouts/LocalTool';
import { Failure } from '@/components/tools/ToolControls';
import { useToolRequest } from '@/lib/toolRequests';

const examples = [
    ['Every 15 minutes', '*/15 * * * *'],
    ['Weekdays at 09:00', '0 9 * * MON-FRI'],
    ['First of each month', '0 0 1 * *'],
] as const;

export default function CronTester() {
    const [expression, setExpression] = useState('*/15 * * * *');
    const [zone, setZone] = useState('UTC');
    const [zones, setZones] = useState(['UTC']);
    const [start, setStart] = useState('');
    const [runs, setRuns] = useState<Date[]>([]);
    const { submitJson, busy, error, setError } = useToolRequest();
    useEffect(() => {
        const local = Intl.DateTimeFormat().resolvedOptions().timeZone;
        setZones(Array.from(new Set(['UTC', local, ...(Intl.supportedValuesOf?.('timeZone') ?? [])])));
        setZone(local);
    }, []);
    function reset() {
        setRuns([]);
        setError('');
    }
    async function preview() {
        reset();
        if (expression.length > 512) {
            setError('Use a cron expression up to 512 characters.');
            return;
        }
        if (
            !zones.includes(zone) ||
            !/^(?:@[a-z]+|\S+(?:\s+\S+){4,5})$/i.test(expression.trim()) ||
            (start && !/^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}$/.test(start))
        ) {
            setError('Check the schedule, time zone and start date.');
            return;
        }
        const reply = await submitJson<{ runs: string[] }>('cron', { expression, zone, start: start || null });
        if (reply) setRuns(reply.runs.map((date) => new Date(date)));
    }
    const clock = new Intl.DateTimeFormat('en-GB', {
        timeZone: zone,
        weekday: 'short',
        day: '2-digit',
        month: 'short',
        year: 'numeric',
        hour: '2-digit',
        minute: '2-digit',
        second: '2-digit',
        timeZoneName: 'shortOffset',
    });
    return (
        <LocalTool
            busy={busy}
            title="Cron Tester"
            description="Validate a schedule and preview the next ten runs."
            notice="Your browser calculates the preview without scheduling or executing any commands."
        >
            <label className="local-tool-field">
                Cron expression
                <input
                    className="bg-white font-mono wrap-anywhere"
                    spellCheck={false}
                    value={expression}
                    onChange={(e) => {
                        reset();
                        setExpression(e.target.value);
                    }}
                />
                <small>Minute · hour · day of month · month · day of week. Add a leading field for seconds.</small>
            </label>
            <div className="local-tool-result-actions">
                {examples.map(([name, pattern]) => (
                    <button
                        type="button"
                        className="link"
                        key={pattern}
                        onClick={() => {
                            reset();
                            setExpression(pattern);
                        }}
                    >
                        {name}
                    </button>
                ))}
            </div>
            <Select
                label="Time zone"
                value={zone}
                onChange={(event) => {
                    reset();
                    setZone(event.target.value);
                }}
            >
                {zones.map((item) => (
                    <option key={item}>{item}</option>
                ))}
            </Select>
            <label className="local-tool-field">
                Start after (optional)
                <input
                    type="datetime-local"
                    value={start}
                    onChange={(e) => {
                        reset();
                        setStart(e.target.value);
                    }}
                />
                <small>In the selected time zone. Leave blank to start from now.</small>
            </label>
            <Button type="button" disabled={!expression.trim()} onClick={preview}>
                Preview runs
            </Button>
            <Failure error={error} />
            {runs.length > 0 && (
                <section className="local-tool-result" role="status">
                    <h2>Next runs · {zone}</h2>
                    <ol className="developer-list">
                        {runs.map((date) => (
                            <li key={date.toISOString()}>
                                <time dateTime={date.toISOString()}>{clock.format(date)}</time>
                            </li>
                        ))}
                    </ol>
                </section>
            )}
        </LocalTool>
    );
}
