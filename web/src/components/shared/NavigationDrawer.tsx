import { useRef, type ReactNode } from 'react';
import { Menu, X } from 'lucide-react';

function NavigationDrawer({ children }: { children: ReactNode }) {
    const menu = useRef<HTMLDialogElement>(null);
    const close = () => menu.current?.close();

    return (
        <>
            <button
                type="button"
                className="icon-button"
                aria-label="Toggle navigation"
                aria-haspopup="dialog"
                onClick={() => menu.current?.showModal()}
            >
                <Menu aria-hidden="true" />
            </button>
            <dialog
                className="drawer"
                ref={menu}
                aria-label="Navigation"
                onClick={(event) => {
                    if (event.target === event.currentTarget) close();
                }}
            >
                <div className="drawer-content">
                    <button type="button" className="close" aria-label="Close menu" onClick={close}>
                        <X aria-hidden="true" />
                    </button>
                    <nav
                        aria-label="Site"
                        onClick={(event) => {
                            if (event.target instanceof Element && event.target.closest('a')) close();
                        }}
                    >
                        {children}
                    </nav>
                </div>
            </dialog>
        </>
    );
}

export default NavigationDrawer;
