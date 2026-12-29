export default function Philosophy() {
    return (
        <section id="philosophy" className="reveal">
            <div>
                <span className="label">Our philosophy</span>
                <h2>Your files stay on your device.</h2>
                <p>
                    Ciphermath is a free, independent project. Convert images, inspect files and transform text right in
                    your browser.
                </p>
            </div>
            <svg viewBox="0 0 440 300" fill="none" aria-hidden="true">
                <g transform="translate(220 150) rotate(-24)">
                    <ellipse rx="215" ry="50" stroke="var(--divider)" />
                    <g stroke="var(--muted)" fill="var(--surface)">
                        <circle r="117" />
                        {Array.from({ length: 17 }, (_, i) => (
                            <ellipse key={i} rx={117 * Math.cos(((i + 1) * Math.PI) / 36)} ry="117" />
                        ))}
                        <path d="M0 -117V117" />
                    </g>
                    <path d="M-215 0a215 50 0 0 0 430 0" stroke="var(--accent)" />
                    <circle cx="172" cy="30" r="6" fill="var(--accent)" />
                </g>
            </svg>
        </section>
    );
}
