//! Check the retrieval dates in a hosted store without opening it for writes.
use biomcp_fetch::Freshness;
use rusqlite::{Connection, OpenFlags, OptionalExtension};
use std::{
    error::Error,
    io::{self, Write},
    path::Path,
    process::ExitCode,
};

const COPY: &str = "SELECT c.retrieved_at, date(c.retrieved_at, 'unixepoch') FROM bundle b
    LEFT JOIN bundle_content c ON c.name = b.name WHERE b.name = ?1";

fn refresh_seconds(fresh: Freshness) -> Option<u64> {
    match fresh {
        Freshness::Minutes(n) => Some(u64::from(n) * 60),
        Freshness::Hours(n) => Some(u64::from(n) * 3_600),
        Freshness::Days(n) => Some(u64::from(n) * 86_400),
        Freshness::Never => None,
    }
}

fn check(store: &mut Connection, now: i64, out: &mut impl Write) -> Result<bool, Box<dyn Error>> {
    let snapshot = store.transaction()?;
    let mut copy = snapshot.prepare(COPY)?;
    let mut fresh = true;
    for bundle in biomcp_query::sources::hosted_bundles() {
        let (spec, name, period) = bundle.declaration();
        let Some((retrieved_at, date)) = copy
            .query_row([name], |row| {
                Ok((
                    row.get::<_, Option<i64>>(0)?,
                    row.get::<_, Option<String>>(1)?,
                ))
            })
            .optional()?
        else {
            continue;
        };
        let source: &str = spec.source.into();
        let seconds = refresh_seconds(period)
            .ok_or_else(|| io::Error::other(format!("{source} ({name}) has no refresh period")))?;
        match retrieved_at.zip(date) {
            Some((retrieved_at, date)) if retrieved_at.saturating_add_unsigned(seconds) < now => {
                writeln!(
                    out,
                    "FAIL hosted store: {source} ({name}) retrieved {date} is past its refresh period"
                )?;
            }
            Some(_) => continue,
            None => writeln!(
                out,
                "FAIL hosted store: {source} ({name}) has an unknown retrieval date"
            )?,
        }
        fresh = false;
    }
    Ok(fresh)
}

fn run(path: &Path, out: &mut impl Write) -> Result<bool, Box<dyn Error>> {
    let mut store = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    let now = store.query_row("SELECT unixepoch('now')", [], |row| row.get(0))?;
    let fresh = check(&mut store, now, out)?;
    if fresh {
        writeln!(
            out,
            "hosted store: stored copies are within their refresh periods"
        )?;
    }
    Ok(fresh)
}

fn main() -> ExitCode {
    let result = std::env::args_os()
        .nth(1)
        .ok_or_else(|| io::Error::other("expected the hosted store SQLite file").into())
        .and_then(|path| run(Path::new(&path), &mut io::stdout().lock()));
    match result {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(error) => {
            let _ = writeln!(io::stderr().lock(), "FAIL hosted store: {error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checks_the_copy_date_of_hosted_bundles_only() -> Result<(), Box<dyn Error>> {
        let mut store = Connection::open_in_memory()?;
        store.execute_batch(
            "CREATE TABLE bundle (name TEXT PRIMARY KEY, fresh_until INTEGER NOT NULL);
             CREATE TABLE bundle_content (name TEXT PRIMARY KEY, retrieved_at INTEGER NOT NULL);
             INSERT INTO bundle VALUES ('hgnc', unixepoch('2026-12-02')),
                                       ('ddinter', unixepoch('2026-01-01'));
             INSERT INTO bundle_content VALUES ('hgnc', unixepoch('2026-11-03')),
                                               ('ddinter', unixepoch('2025-01-01'));",
        )?;
        let now = store.query_row("SELECT unixepoch('2026-12-01')", [], |row| row.get(0))?;
        let mut output = Vec::new();
        assert!(
            !check(&mut store, now, &mut output)?,
            "the stored HGNC copy is stale"
        );
        assert_eq!(
            String::from_utf8(output)?,
            "FAIL hosted store: hgnc (hgnc) retrieved 2026-11-03 is past its refresh period\n",
            "the diagnosis identifies only the stale hosted copy",
        );

        store.execute(
            "UPDATE bundle_content SET retrieved_at = ?1 WHERE name = 'hgnc'",
            [now],
        )?;
        let mut output = Vec::new();
        assert!(
            check(&mut store, now, &mut output)?,
            "the hosted copy is now fresh"
        );
        assert!(output.is_empty(), "the excluded stale copy is ignored");
        Ok(())
    }
}
