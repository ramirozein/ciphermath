import { useEffect, useEffectEvent, useRef, useState } from 'react';
import Button from '@/components/ui/button';

export default function Camera({ capture, fail }: { capture: (file: File) => void; fail: (message: string) => void }) {
    const video = useRef<HTMLVideoElement>(null);
    const [ready, setReady] = useState(false);
    const reportFailure = useEffectEvent(fail);

    useEffect(() => {
        let stopped = false;
        let stream: MediaStream | undefined;
        function stop() {
            stream?.getTracks().forEach((track) => track.stop());
        }
        async function start() {
            try {
                stream = await navigator.mediaDevices.getUserMedia({
                    video: { facingMode: 'environment' },
                    audio: false,
                });
                if (stopped || !video.current) {
                    stop();
                    return;
                }
                video.current.srcObject = stream;
            } catch {
                if (!stopped) reportFailure('Camera unavailable. Allow camera access over HTTPS or select an image.');
            }
        }
        void start();
        return () => {
            stopped = true;
            stop();
        };
    }, []);
    function snap() {
        const el = video.current;
        if (!el?.videoWidth) return;
        const canvas = document.createElement('canvas');
        const ratio = Math.min(1, 1600 / Math.max(el.videoWidth, el.videoHeight));
        canvas.width = el.videoWidth * ratio;
        canvas.height = el.videoHeight * ratio;
        canvas.getContext('2d')?.drawImage(el, 0, 0, canvas.width, canvas.height);
        canvas.toBlob((blob) => {
            if (blob && video.current) capture(new File([blob], 'capture.png', { type: 'image/png' }));
        });
    }
    return (
        <>
            <video
                ref={video}
                className="tool-preview"
                muted
                playsInline
                autoPlay
                onLoadedData={() => setReady(true)}
            />
            <Button type="button" disabled={!ready} onClick={snap}>
                Capture and read
            </Button>
        </>
    );
}
