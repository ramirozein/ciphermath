import { ChevronDown } from 'lucide-react';
import { useState } from 'react';
import Button from '@/components/ui/button';
import LocalTool from '@/layouts/LocalTool';
import { Download, Failure, FilePicker } from '@/components/tools/ToolControls';
import { MetadataFields, type MetadataField } from '@/components/tools/MetadataFields';
import { toolDownload, toolInput, toolData, useToolRequest } from '@/lib/toolRequests';

type Report = { filename: string; removed: MetadataField[]; remaining: MetadataField[]; unverified: MetadataField[] };

export default function Metadata({ fileLimitMiB }: { fileLimitMiB: number }) {
    const [file, setFile] = useState<File | null>(null);
    const [fields, setFields] = useState<MetadataField[]>();
    const [selection, setSelection] = useState<string[]>([]);
    const [result, setResult] = useState<{ metadata: Report; file: Blob }>();
    const { submit, busy, error, setError } = useToolRequest();
    async function inspect() {
        if (!file) return;
        if (!file.size || !/\.(?:jpe?g|png|webp|pdf|docx|xlsx|pptx)$/i.test(file.name))
            return setError('Choose a supported image, PDF or Office document.');
        if (file.size > fileLimitMiB * 1048576) return setError('File exceeds the size limit.');
        const reply = await submit(
            'metadata',
            toolInput(file, { mode: 'inspect' }),
            toolData<{ fields: MetadataField[] }>,
        );
        if (reply) setFields(reply.fields);
    }
    async function remove() {
        if (!file) return;
        const reply = await submit(
            'metadata',
            toolInput(
                file,
                fields?.every((f) => !f.editable || selection.includes(f.id))
                    ? { mode: 'remove', all: true }
                    : { mode: 'remove', fields: selection },
            ),
            toolDownload<Report>,
        );
        if (reply) setResult(reply);
    }
    return (
        <LocalTool
            title="Metadata Remover"
            description="Inspect a file, choose what to remove and download a verified copy."
            busy={busy}
            notice="Your browser processes the file locally. Cleaning covers supported metadata only. Document content, revisions, comments and embedded files may still identify you."
        >
            <FilePicker
                label="Photo or document"
                accept=".jpg,.jpeg,.png,.webp,.pdf,.docx,.xlsx,.pptx"
                hint={`JPEG, PNG, WebP, PDF, DOCX, XLSX or PPTX · Up to ${fileLimitMiB} MiB`}
                change={(f) => {
                    setFile(f);
                    setFields(undefined);
                    setSelection([]);
                    setResult(undefined);
                    setError('');
                }}
            />
            {!fields ? (
                <Button type="button" disabled={!file} onClick={() => void inspect()}>
                    Inspect metadata
                </Button>
            ) : (
                <>
                    <h2>
                        Original · {fields.length} {fields.length === 1 ? 'field' : 'fields'}
                    </h2>
                    <MetadataFields
                        fields={fields}
                        selected={selection}
                        change={(ids) => {
                            setResult(undefined);
                            setSelection(ids);
                            setError('');
                        }}
                    />
                    {fields.length > 0 && (
                        <Button
                            variant="danger-soft"
                            type="button"
                            disabled={!selection.length}
                            onClick={() => void remove()}
                        >
                            Remove selected fields
                        </Button>
                    )}
                </>
            )}
            <Failure error={error} />
            {result && (
                <section role="status" className="local-tool-result">
                    <h2>{result.metadata.unverified.length ? 'Review incomplete removal' : 'Verified copy'}</h2>
                    {(['removed', 'remaining', 'unverified'] as const).map((key) => {
                        const rows = result.metadata[key];
                        return (
                            <details className="group" key={key} open={key !== 'remaining' && rows.length > 0}>
                                <summary>
                                    {
                                        { removed: 'Removed', remaining: 'Retained', unverified: 'Removal unverified' }[
                                            key
                                        ]
                                    }{' '}
                                    · {rows.length}
                                    <ChevronDown
                                        size={20}
                                        aria-hidden="true"
                                        className="shrink-0 group-open:rotate-180"
                                    />
                                </summary>
                                {rows.length > 0 && <MetadataFields fields={rows} />}
                            </details>
                        );
                    })}
                    <Download file={result.file} name={result.metadata.filename} label="Download copy" />
                </section>
            )}
        </LocalTool>
    );
}
