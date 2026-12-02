import AppLayout from '../layouts/AppLayout';
import type { Release } from '../types/Release';

interface Props {
    barcode: string;
    releases: Release[];
    barcodes: Record<number, string[]>;
}

function details(release: Release): [string, string][] {
    return [
        ['Medium', release.medium ?? ''],
        ['Genre', release.genre ?? ''],
        ['Style', release.style ?? ''],
        ['Label', release.label ?? ''],
        ['Released', release.released ?? ''],
    ].filter(([, value]) => value) as [string, string][];
}

export default function Product({ barcode, releases, barcodes }: Props) {
    const [primary] = releases;

    return (
        <AppLayout>
            <p className="font-mono text-xs text-[#1b1b18]/50">GTIN {barcode}</p>
            <h1 className="mt-2 text-3xl font-semibold">{primary.artist}</h1>
            <h2 className="mt-1 text-xl text-[#1b1b18]/70">{primary.title}</h2>

            <dl className="mt-6 grid grid-cols-[6rem_1fr] gap-x-6 gap-y-2 text-sm">
                {details(primary).map(([label, value]) => (
                    <Row key={label} label={label} value={value} />
                ))}
            </dl>

            {releases.length > 1 && (
                <section className="mt-10">
                    <h3 className="mb-3 text-sm font-medium uppercase tracking-wide text-[#1b1b18]/50">
                        {releases.length} releases share this barcode
                    </h3>
                    <ul className="divide-y divide-[#1b1b18]/10">
                        {releases.map((release) => (
                            <li key={release.id} className="flex items-baseline justify-between gap-4 py-3">
                                <div className="min-w-0">
                                    <p className="truncate font-medium">{release.artist}</p>
                                    <p className="truncate text-sm text-[#1b1b18]/60">{release.title}</p>
                                </div>
                                <div className="shrink-0 text-right text-xs text-[#1b1b18]/50">
                                    <p className="font-mono">{(barcodes[release.id] ?? []).join('  ')}</p>
                                    <p>
                                        {details(release)
                                            .map(([, value]) => value)
                                            .join(' · ')}
                                    </p>
                                </div>
                            </li>
                        ))}
                    </ul>
                </section>
            )}
        </AppLayout>
    );
}

function Row({ label, value }: { label: string; value: string }) {
    return (
        <>
            <dt className="font-medium text-[#1b1b18]/50">{label}</dt>
            <dd>{value}</dd>
        </>
    );
}
