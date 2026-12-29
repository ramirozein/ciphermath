import { useEffect } from 'react';

export function useObjectUrlCleanup(url: string | undefined) {
    useEffect(() => {
        if (url) return () => URL.revokeObjectURL(url);
    }, [url]);
}
