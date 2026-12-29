import {
    ArrowLeftRight,
    Camera,
    Clock,
    CodeXml,
    EyeOff,
    FileKey,
    FileSearch,
    FileText,
    Image,
    QrCode,
    Regex,
    ScanBarcode,
    ShieldCheck,
    Signature,
    type LucideIcon,
} from 'lucide-react';

const icons: Record<string, LucideIcon> = {
    image: Image,
    qr: QrCode,
    metadata: Camera,
    steganography: EyeOff,
    file: FileText,
    'password-strength': ShieldCheck,
    signatures: Signature,
    format: ArrowLeftRight,
    'file-inspector': FileSearch,
    jwt: FileKey,
    encoding: CodeXml,
    identifiers: ScanBarcode,
    cron: Clock,
    regex: Regex,
};

export default function ToolIcon({ icon }: { icon: string }) {
    const Icon = icons[icon] ?? FileText;
    return <Icon size={24} aria-hidden="true" />;
}
