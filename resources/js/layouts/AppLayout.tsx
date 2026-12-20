import { Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

interface AppLayoutProps {
    children: ReactNode;
}

export default function AppLayout({ children }: AppLayoutProps) {
    const page = usePage();
    const currentUrl = page.url.split('?')[0];
    const flash = page.flash ?? {};
    const status = typeof flash.status === 'string' ? flash.status : null;
    const error = typeof flash.error === 'string' ? flash.error : null;

    const navClass = (active: boolean) =>
        `px-3 py-1.5 rounded-md text-sm transition-colors ${
            active ? 'bg-slate-800 text-white' : 'text-slate-400 hover:text-white'
        }`;

    return (
        <div className="bg-slate-950 text-slate-100 min-h-screen flex flex-col">
            <header className="border-b border-slate-800 bg-slate-900/80 backdrop-blur sticky top-0 z-30">
                <div className="max-w-7xl mx-auto px-4 sm:px-6 h-14 flex items-center justify-between">
                    <div className="flex items-center gap-6">
                        <Link href="/" className="flex items-center gap-2 font-semibold text-white">
                            <span className="inline-block w-2.5 h-2.5 rounded-full bg-emerald-400" />
                            <span>MikroTik Syslog Hub</span>
                        </Link>
                        <nav className="flex items-center gap-1">
                            <Link href="/" className={navClass(currentUrl === '/')}>
                                Dashboard
                            </Link>
                            <Link href="/routers" className={navClass(currentUrl.startsWith('/routers'))}>
                                Routers
                            </Link>
                            <Link href="/settings" className={navClass(currentUrl.startsWith('/settings'))}>
                                Settings
                            </Link>
                        </nav>
                    </div>
                    <div className="text-xs text-slate-400 hidden sm:block">100% Rust · Laravel Rust</div>
                </div>
            </header>

            <main className="max-w-7xl w-full mx-auto px-4 sm:px-6 py-6 flex-1">
                {status && (
                    <div className="mb-4 rounded-lg border border-emerald-700/60 bg-emerald-950/60 px-4 py-2.5 text-sm text-emerald-200">
                        {status}
                    </div>
                )}
                {error && (
                    <div className="mb-4 rounded-lg border border-rose-700/60 bg-rose-950/60 px-4 py-2.5 text-sm text-rose-200">
                        {error}
                    </div>
                )}
                {children}
            </main>
        </div>
    );
}
