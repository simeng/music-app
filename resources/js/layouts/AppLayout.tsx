import { Form, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

interface Shared {
    name?: string;
    status?: string;
    [key: string]: unknown;
}

export default function AppLayout({ children }: { children: ReactNode }) {
    const appName = usePage<Shared>().props.name ?? 'Music App';

    return (
        <div className="flex min-h-screen flex-col bg-white text-[#1b1b18]">
            <header className="border-b border-[#1b1b18]/10">
                <div className="mx-auto flex w-full max-w-3xl flex-col gap-4 px-6 py-5 sm:flex-row sm:items-center sm:justify-between">
                    <Form action="/" method="get" className="flex w-full items-center gap-3 sm:w-auto">
                        <span className="font-semibold">{appName}</span>
                        <input
                            type="search"
                            name="q"
                            placeholder="Search GTIN, artist, title…"
                            className="w-full rounded-md border border-[#1b1b18]/15 px-3 py-1.5 text-sm outline-none focus:border-[#1b1b18]/40 sm:w-72"
                        />
                        <button
                            type="submit"
                            className="rounded-md bg-[#1b1b18] px-3 py-1.5 text-sm font-medium text-white transition hover:bg-[#1b1b18]/80"
                        >
                            Search
                        </button>
                    </Form>
                </div>
            </header>
            <main className="mx-auto w-full max-w-3xl grow px-6 py-8">{children}</main>
            <footer className="mx-auto w-full max-w-3xl px-6 pb-6 text-xs text-[#1b1b18]/50">
                Release data from Discogs (discogs.com).
            </footer>
        </div>
    );
}
