import type { PropsWithChildren } from 'react';

export default function BareLayout({ children }: PropsWithChildren) {
    return <div className="ciphermath">{children}</div>;
}
