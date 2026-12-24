#!/usr/bin/env python3
"""Restores the database of the demo profile, the one of the screenshots, so they all show the same
made-up athlete whatever the version.

    demo-database.py <profile folder>/database.db

The data is always the same, moved in time for its last day (2026-12-24) to be today. The app applies
the migrations added since when it opens it. The database is stored with its local times as if they
were UTC, to get the same hours in every time zone.
"""

import datetime as dt
import lzma
import sqlite3
import sys

from commons import RESOURCES_DIR

DATABASE = RESOURCES_DIR / "demo" / "database.db.xz"
LAST_DAY = dt.date(2026, 12, 24)
# Any integer from here on is a timestamp in seconds: nothing else stored gets that high
FIRST_TIMESTAMP = 1_500_000_000


def move_dates(connection: sqlite3.Connection, days: int) -> None:
    def moved(timestamp: int) -> int:
        local = dt.datetime.fromtimestamp(timestamp, dt.timezone.utc).replace(tzinfo=None)
        return int((local + dt.timedelta(days=days)).timestamp())

    connection.create_function("moved", 1, moved, deterministic=True)
    tables = connection.execute(
        "SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%'"
    ).fetchall()
    for (table,) in tables:
        for column in [row[1] for row in connection.execute(f"PRAGMA table_info({table})")]:
            # Through negatives, as the new date of a row may still be the key of another one
            connection.execute(
                f"UPDATE {table} SET {column} = -moved({column})"
                f" WHERE typeof({column}) = 'integer' AND {column} >= {FIRST_TIMESTAMP}"
            )
            connection.execute(
                f"UPDATE {table} SET {column} = -{column}"
                f" WHERE typeof({column}) = 'integer' AND {column} <= -{FIRST_TIMESTAMP}"
            )


def main() -> None:
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    target = sys.argv[1]
    try:
        # Never over the database of a profile that exists
        with open(target, "xb") as file:
            file.write(lzma.decompress(DATABASE.read_bytes()))
    except FileExistsError:
        sys.exit(f"{target} already exists")
    connection = sqlite3.connect(target)
    with connection:
        move_dates(connection, (dt.date.today() - LAST_DAY).days)
    connection.close()


if __name__ == "__main__":
    main()
