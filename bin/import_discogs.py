#!/usr/bin/env python3
"""Stream-import a Discogs releases CSV into the `releases` and `release_barcodes` tables.

Reads the gzipped CSV, keeps only barcodes that are GTINs (EAN-8/UPC-A/EAN-13/ITF-14:
8, 12, 13, or 14 digits) and the releases that carry at least one. Discogs packs
several barcodes per row (semicolon-separated) for box sets, so each release fans
out into one row per GTIN.

COPY is one transaction per table and `release_barcodes` has a foreign key to
`releases`, so the two cannot stream in parallel: releases go straight to psql
while GTINs are buffered in a ~150 MB temp CSV, then streamed in a second COPY
after the first commits. No temp file for the source itself (800 MB compressed,
~6 GB expanded).

Usage:  python3 bin/import_discogs.py [path-to-csv.gz]
"""
import csv
import gzip
import io
import os
import subprocess
import sys
import tempfile
from datetime import UTC, datetime

CSV_PATH = sys.argv[1] if len(sys.argv) > 1 else os.path.expanduser(
    "~/discogs_lookup/discogs_releases.csv.gz"
)

GTIN_LENGTHS = (8, 12, 13, 14)


def read_db_url() -> str:
    env = os.path.expanduser("~/music-app/.env")
    with open(env) as fh:
        for line in fh:
            if line.startswith("DATABASE_URL="):
                return line.strip().split("=", 1)[1]
    raise SystemExit("DATABASE_URL not found in .env")


DB_URL = read_db_url()

RELEASES_SQL = "COPY releases (id, artist, title, medium, genre, style, label, released, year, created_at, updated_at) FROM STDIN WITH (FORMAT csv)"
BARCODES_SQL = "COPY release_barcodes (release_id, barcode) FROM STDIN WITH (FORMAT csv)"


def gtins(barcode_field: str) -> list[str]:
    """The GTINs in a Discogs barcode field: digit runs of 8, 12, 13, or 14."""
    return [
        part
        for part in (piece.strip() for piece in barcode_field.split(";"))
        if len(part) in GTIN_LENGTHS and part.isdigit()
    ]


def year_of(released: str) -> str:
    """Pull a 4-digit year off Discogs' freeform `released` values.

    Values look like `1999-07-13`, `1999-03-00`, or `2000`. Return empty for
    anything that doesn't start with a plausible year (1900..2099).
    """
    head = released.strip()[:4]
    if head.isdigit() and 1900 <= int(head) <= 2099:
        return head
    return ""


def start_psql(sql: str) -> subprocess.Popen:
    proc = subprocess.Popen(
        ["psql", DB_URL, "-v", "ON_ERROR_STOP=1", "-q", "-X", "-c", sql],
        stdin=subprocess.PIPE,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.PIPE,
    )
    assert proc.stdin is not None
    return proc


def finish(proc: subprocess.Popen) -> None:
    stderr = proc.stderr.read().decode("utf-8", "replace")
    proc.wait()
    if stderr:
        raise SystemExit(f"psql failed:\n{stderr}")


def main() -> None:
    result = subprocess.run(
        ["psql", DB_URL, "-v", "ON_ERROR_STOP=1", "-q", "-X", "-c",
         "TRUNCATE releases, release_barcodes CASCADE"],
        capture_output=True,
    )
    if result.returncode != 0:
        raise SystemExit(result.stderr.decode("utf-8", "replace"))

    # Pass 1: stream releases to psql, buffer their GTINs for pass 2.
    now = datetime.now(UTC).strftime("%Y-%m-%d %H:%M:%S.%f")[:-3]
    releases_psql = start_psql(RELEASES_SQL)
    releases = io.TextIOWrapper(releases_psql.stdin, encoding="utf-8", newline="")
    releases_writer = csv.writer(releases, lineterminator="\n")

    gtin_path = tempfile.NamedTemporaryFile(
        mode="w", suffix=".csv", encoding="utf-8", newline="", delete=False
    ).name

    kept = 0
    gtin_rows = 0
    seen: set[str] = set()

    with gzip.open(CSV_PATH, "rt", encoding="utf-8", newline="") as fh, open(
        gtin_path, "w", encoding="utf-8", newline=""
    ) as gtins_file:
        reader = csv.reader(fh)
        gtins_writer = csv.writer(gtins_file, lineterminator="\n")
        next(reader)  # release_id,barcode,artist,title,medium,genre,style,label,released
        for row in reader:
            if len(row) < 9:
                continue
            release_id, barcode, artist, title, medium, genre, style, label, released = row[:9]
            barcodes = gtins(barcode)
            if not barcodes:
                continue
            release_id = release_id.strip()
            if release_id in seen:
                continue
            seen.add(release_id)
            kept += 1
            releases_writer.writerow([
                release_id, artist, title, medium, genre, style, label, released,
                year_of(released), now, now,
            ])
            for one in barcodes:
                gtins_writer.writerow([release_id, one])
                gtin_rows += 1
            if kept % 500_000 == 0:
                print(f"... {kept:,} releases ({gtin_rows:,} GTINs)", file=sys.stderr)

    releases.close()
    finish(releases_psql)
    print(f"releases: {kept:,} rows copied", file=sys.stderr)

    # Pass 2: now that releases is committed, stream the GTINs in.
    barcodes_psql = start_psql(BARCODES_SQL)
    barcodes = io.TextIOWrapper(barcodes_psql.stdin, encoding="utf-8", newline="")
    with open(gtin_path, "r", encoding="utf-8", newline="") as gtins_file:
        for line in gtins_file:
            barcodes.write(line)
    barcodes.close()
    finish(barcodes_psql)
    os.unlink(gtin_path)

    print(f"\nDone. Imported {kept:,} releases with {gtin_rows:,} GTINs.", file=sys.stderr)


if __name__ == "__main__":
    main()
