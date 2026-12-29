export type MetadataField = {
    id: string;
    category: string;
    name: string;
    value: string;
    source: string;
    editable: boolean;
};

export function MetadataFields({
    fields,
    selected = [],
    change,
}: {
    fields: MetadataField[];
    selected?: string[];
    change?: (ids: string[]) => void;
}) {
    const groups = Array.from(new Set(fields.map((f) => f.category)));
    function checkbox(rows: MetadataField[], label: string) {
        if (!change) return null;
        const ids = Array.from(new Set(rows.filter((f) => f.editable).map((f) => f.id)));
        if (!ids.length) return null;
        const checked = ids.every((id) => selected.includes(id));
        return (
            <input
                type="checkbox"
                aria-label={label}
                checked={checked}
                ref={(node) => {
                    if (node) node.indeterminate = !checked && ids.some((id) => selected.includes(id));
                }}
                onChange={() =>
                    change(
                        checked
                            ? selected.filter((id) => !ids.includes(id))
                            : Array.from(new Set([...selected, ...ids])),
                    )
                }
            />
        );
    }
    if (!fields.length) return <p>No supported metadata found.</p>;
    return (
        <div className="metadata-groups">
            {change && <label className="tool-check">{checkbox(fields, 'Select all')}Select all editable fields</label>}
            {groups.map((group) => {
                const rows = fields.filter((f) => f.category === group);
                return (
                    <section key={group}>
                        <h3>
                            <label className="tool-check">
                                {checkbox(rows, `Select ${group}`)}
                                {group}
                            </label>
                        </h3>
                        {rows.map((field, i) => (
                            <label className="metadata-row" key={field.id + i}>
                                {checkbox([field], field.name)}
                                <span>
                                    <strong>{field.name}</strong>
                                    <small>
                                        {field.source}
                                        {!field.editable
                                            ? ' · preserved'
                                            : field.id === 'location:gps'
                                              ? ' · grouped GPS'
                                              : ''}
                                    </small>
                                </span>
                                <span>{field.value || 'Empty'}</span>
                            </label>
                        ))}
                    </section>
                );
            })}
        </div>
    );
}
