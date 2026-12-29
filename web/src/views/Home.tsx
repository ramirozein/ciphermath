import '../styles/home.css';
import Hero, { ScrollCue } from '../components/sections/home/Hero';
import Philosophy from '@/components/sections/home/philosophy';
import Transparency from '@/components/sections/home/transparency';
import Stack from '@/components/sections/home/stack';

interface Props {
    directoryUrl: string;
    privacyUrl: string;
}

function Home({ directoryUrl, privacyUrl }: Props) {
    return (
        <main>
            <Hero id="home">
                <div className="hero-intro">
                    <h1>Ciphermath</h1>
                    <p>Convert images, inspect files and transform text in your browser.</p>
                </div>
                <div className="hero-bottom">
                    <a className="hero-action" href={directoryUrl}>
                        Explore Tools
                    </a>
                    <ScrollCue href="#philosophy" label="About Ciphermath" />
                </div>
            </Hero>

            <div className="home-about">
                <Philosophy />
                <Transparency privacyUrl={privacyUrl} />
                <Stack />
            </div>
        </main>
    );
}

Home.layout = () => ({
    headerLinks: [{ href: '#philosophy', label: 'About' }],
});

export default Home;
