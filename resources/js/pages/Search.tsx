import { Link } from '@inertiajs/react';

import AppLayout from '../layouts/AppLayout';
import type { Release } from '../types/Release';

interface Props {
    q: string | null;
    releases: Release[];
    barcodes: Record<number, string[]>;
}

export default function Search({ q, releases, barcodes }: Props) {
    return (
        <AppLayout>
            {!q && (
                <p className="text-sm text-[#1b1b18]/60">
                    Enter a GTIN/barcode number or an artist or title in the search box above to find records,
                    cassettes, CDs and more.
                </p>
            )}

            {q && (
                <p className="mb-4 text-sm text-[#1b1b18]/60">
                    {releases.length > 0
                        ? `${releases.length} result${releases.length === 1 ? '' : 's'} for “${q}”`
                        : `No releases found for “${q}”`}
                </p>
            )}

            <ul className="divide-y divide-[#1b1b18]/10">
                {releases.map((release) => {
                    const barcode = barcodes[release.id]?.[0];
                    return (
                        <li key={release.id}>
                            {barcode ? (
                                <Link
                                    href={`/product/${barcode}`}
                                    className="group flex items-baseline justify-between gap-4 py-3"
                                >
                                    <ResultDetails release={release} />
                                    <ResultMeta release={release} />
                                </Link>
                            ) : (
                                <div className="flex items-baseline justify-between gap-4 py-3">
                                    <ResultDetails release={release} />
                                    <ResultMeta release={release} />
                                </div>
                            )}
                        </li>
                    );
                })}
            </ul>
        </AppLayout>
    );
}

function ResultDetails({ release }: { release: Release }) {
    return (
        <div className="min-w-0">
            <p className="truncate font-medium group-hover:underline">{release.artist}</p>
            <p className="truncate text-sm text-[#1b1b18]/60">{release.title}</p>
        </div>
    );
}

function ResultMeta({ release }: { release: Release }) {
    return (
        <div className="shrink-0 text-right text-xs text-[#1b1b18]/50">
            {release.medium && <p>{release.medium}</p>}
            {release.year != null && <p>{release.year}</p>}
        </div>
    );
}
