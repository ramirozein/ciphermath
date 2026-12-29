import { useState } from 'react';
import Button from '@/components/ui/button';
import LocalTool from '@/layouts/LocalTool';
import { Failure, FilePicker } from '@/components/tools/ToolControls';
import { MetadataFields, type MetadataField } from '@/components/tools/MetadataFields';
import { toolInput, toolData, useToolRequest } from '@/lib/toolRequests';

type Report = {
    extension: string;
    mime: string;
    extensionMismatch: boolean;
    mimeMismatch: boolean;
    bytes: number;
    entropy: number;
    header: number[];
    hexDump: string;
    fields: MetadataField[] | null;
};

export default function FileInspector({ fileLimitMiB }: { fileLimitMiB: number }) {
    const [file, setFile] = useState<File | null>(null);
    const [report, setReport] = useState<Report>();
    const { submit, busy, error, setError } = useToolRequest();
    async function inspect() {
        if (!file) return;
        if (file.size > fileLimitMiB * 1048576) return setError('File exceeds the size limit.');
        const reply = await submit(
            'file-inspector',
            toolInput(file, { mode: 'inspect', filename: file.name, mime: file.type }),
            toolData<Report>,
        );
        if (reply) setReport(reply);
    }
    return (
        <LocalTool
            title="File Inspector"
            description="Identify a file by its binary signature and compare it with the declared format."
            busy={busy}
        >
            <FilePicker
                label="File"
                hint={`Any file up to ${fileLimitMiB} MiB`}
                change={(f) => {
                    setFile(f);
                    setReport(undefined);
                    setError('');
                }}
            />
            <Button type="button" disabled={!file} onClick={() => void inspect()}>
                Inspect file
            </Button>
            <Failure error={error} />
            {report && file && (
                <div className="local-tool-result" role="status">
                    <h2>{report.extension.toUpperCase() || 'Unknown format'}</h2>
                    {report.extensionMismatch && (
                        <p className="failure">The filename extension conflicts with the detected signature.</p>
                    )}
                    {report.mimeMismatch && (
                        <p className="failure">The declared MIME type differs from the detected type.</p>
                    )}
                    <dl className="tool-stats">
                        <dt>Filename</dt>
                        <dd>{file.name}</dd>
                        <dt>Declared MIME</dt>
                        <dd>{file.type || 'Unknown'}</dd>
                        <dt>Detected MIME</dt>
                        <dd>{report.mime || 'Unknown'}</dd>
                        <dt>Size</dt>
                        <dd>
                            {report.bytes.toLocaleString()} bytes ({(report.bytes / 1048576).toFixed(3)} MiB)
                        </dd>
                        <dt>Shannon entropy</dt>
                        <dd>{report.entropy.toFixed(4)} / 8 bits per byte</dd>
                    </dl>
                    <small>
                        A signature suggests a file type. Neither the signature nor entropy determines whether a file is
                        safe.
                    </small>
                    <h3>Header · {report.header.length} bytes</h3>
                    <pre className="tool-hex">{report.hexDump || 'Empty file'}</pre>
                    <h3>Metadata</h3>
                    {report.fields ? (
                        <MetadataFields fields={report.fields} />
                    ) : (
                        <p>Metadata unavailable for this file.</p>
                    )}
                </div>
            )}
        </LocalTool>
    );
}
