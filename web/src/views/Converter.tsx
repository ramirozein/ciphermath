import { ChevronDown } from 'lucide-react';
import ImageConverter, { type Limits } from '@/components/converter/ImageConverter';
import '../styles/local-tool.css';
import '@/components/converter/styles.css';

const steps = [
    ['Select an image', 'Choose a JPG, PNG or WebP file from your device, or drop it onto the converter.'],
    [
        'Choose your format',
        'Pick an output format and adjust the quality. For lossless output, select PNG or lossless WebP.',
    ],
    ['Save or share', 'Compare sizes, adjust your settings or share the converted image.'],
];

function Converter(limits: Limits) {
    const questions = [
        [
            'What are the image limits?',
            `Select one JPG, PNG or WebP file up to ${limits.maxBytes / 1_000_000} MB and ${limits.maxPixels / 1_000_000} megapixels. Each side can be up to ${limits.maxDimension} pixels. The output must also fit within 10 MB.`,
        ],
        [
            'Where is my image processed?',
            'Your browser processes the image locally. If you choose to share it, only the converted file is passed to the selected app.',
        ],
        [
            'Which format should I choose?',
            'Use JPG for photos, PNG for crisp graphics with transparency, or WebP for a balance of size and quality. JPG replaces transparent areas with white.',
        ],
    ];

    return (
        <main>
            <ImageConverter {...limits} />
            <div className="converter-help">
                <section id="how">
                    <h2>How it works</h2>
                    <ol className="mt-6 grid gap-5">
                        {steps.map(([title, body], index) => (
                            <li key={title} className="flex gap-4">
                                <span className="mt-1 text-sm font-medium text-(--ui-accent-text)" aria-hidden="true">
                                    0{index + 1}
                                </span>
                                <div>
                                    <h3>{title}</h3>
                                    <p className="mt-1 text-(--muted)">{body}</p>
                                </div>
                            </li>
                        ))}
                    </ol>
                </section>
                <section id="faq">
                    <h2>FAQ</h2>
                    {questions.map(([question, answer]) => (
                        <details className="group" key={question}>
                            <summary>
                                {question}
                                <ChevronDown size={20} aria-hidden="true" className="shrink-0 group-open:rotate-180" />
                            </summary>
                            <p className="pb-5 text-(--muted)">{answer}</p>
                        </details>
                    ))}
                </section>
            </div>
        </main>
    );
}

Converter.layout = () => ({
    headerLinks: [
        { href: '#how', label: 'How It Works' },
        { href: '#faq', label: 'FAQ' },
    ],
});

export default Converter;
