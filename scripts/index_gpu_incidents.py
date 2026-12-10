"""Index evidence from archived LARP sessions in a local SQLite database."""
import argparse
import json
import re
import sqlite3
from collections import defaultdict
from contextlib import closing
from pathlib import Path

from analyze_gpu_faults import SIGNS, decoded, parse_session

LOGS = ("play.log", "play.log.err", "crashes.log")
APP_ID = 0x4E4C4649  # NLFI
SCHEMA = (
    """CREATE TABLE sessions (
        session_id TEXT PRIMARY KEY, version TEXT, profile TEXT, render TEXT,
        swap_chain TEXT, execution_mode TEXT, xefg_last_enabled INTEGER)""",
    """CREATE TABLE sources (
        session_id TEXT REFERENCES sessions, source TEXT, timed_engine_samples INTEGER,
        PRIMARY KEY(session_id, source))""",
    """CREATE TABLE observations (
        session_id TEXT, source TEXT, signature TEXT, occurrences INTEGER NOT NULL,
        timed_count INTEGER NOT NULL, first_utc TEXT, last_utc TEXT,
        PRIMARY KEY(session_id, source, signature),
        FOREIGN KEY(session_id, source) REFERENCES sources(session_id, source))""",
    """CREATE VIEW incidents AS
        SELECT session_id, signature,
               CASE WHEN EXISTS (SELECT 1 FROM sources s WHERE s.session_id=o.session_id
                                 AND s.source!='decoded_dred')
                    THEN SUM(CASE WHEN source!='decoded_dred' THEN occurrences ELSE 0 END)
               END AS log_mentions,
               CASE WHEN EXISTS (SELECT 1 FROM sources s WHERE s.session_id=o.session_id
                                 AND s.source='decoded_dred')
                    THEN SUM(CASE WHEN source='decoded_dred' THEN occurrences ELSE 0 END)
               END AS decoded_dred_observations,
               SUM(occurrences-timed_count) AS observations_without_time,
               MIN(first_utc) AS first_utc, MAX(last_utc) AS last_utc
        FROM observations o GROUP BY session_id, signature""",
    "CREATE INDEX observations_by_signature ON observations(signature, session_id)",
)


def prepare_database(db, create):
    app_id = db.execute("PRAGMA application_id").fetchone()[0]
    if app_id == APP_ID and db.execute("PRAGMA user_version").fetchone()[0] == 1:
        return
    if app_id or not create or db.execute("SELECT 1 FROM sqlite_master LIMIT 1").fetchone():
        raise ValueError("Expected a Nexus GPU incident index with schema version 1")
    for statement in SCHEMA:
        db.execute(statement)
    db.execute(f"PRAGMA application_id={APP_ID}")
    db.execute("PRAGMA user_version=1")


def collect(folder, dred=None, offset=None, fallback_id=None):
    if not folder.is_dir():
        raise ValueError(f"Expected a session directory: {folder}")
    meta = folder / "session.json"
    metadata = json.loads(meta.read_text(encoding="utf-8-sig")) if meta.is_file() else {}
    if not isinstance(metadata, dict):
        raise ValueError("Expected a session.json object")
    if fallback_id and metadata.get("id") and metadata["id"] != fallback_id:
        raise ValueError("The supplied session ID conflicts with session.json")
    session_id = metadata.get("id") or fallback_id
    if not session_id and re.fullmatch(r"\d{8}-\d{6}(?:-[0-9a-fA-F]+)?", folder.name):
        session_id = folder.name
    if not isinstance(session_id, str) or not session_id.strip():
        raise ValueError("Provide --session-id for an archive without a recorded ID")
    sources = {}
    for name in LOGS:
        path = folder / name
        if path.is_file():
            events, samples, _ = parse_session([path], offset)
            signs = defaultdict(list)
            for stamp, event in events:
                for signature in event["signatures_mentioned"]:
                    signs[signature].append(stamp)
            sources[name] = (len(samples), signs)
    if dred is None and (folder / "dred.json").is_file():
        dred = folder / "dred.json"
    if dred is not None:
        stamp, capture = decoded(dred, offset)
        reason = capture["device_removed_reason"]
        if type(reason) == int:
            reason = hex(reason & 0xffffffff)
        reason = reason if isinstance(reason, str) else ""
        signs = {key: [stamp] for key in ("device_removed", "device_hung") if SIGNS[key].search(reason)}
        if capture["page_fault_va"]:
            signs["page_fault"] = [stamp]
        sources["decoded_dred"] = (None, signs)
    if not sources and not meta.is_file():
        raise ValueError("The archive has no known log, session metadata or decoded DRED")
    fields = ("version", "profile", "render", "swap_chain", "execution_mode", "xefg_last_enabled")
    return session_id, tuple(metadata.get(k) for k in fields), sources


def index_sessions(database, folders, dred=None, offset=None, fallback_id=None):
    if len(folders) != 1 and (dred or fallback_id):
        raise ValueError("--dred and --session-id require a single session directory")
    if offset and not re.fullmatch(r"[+-](?:[01]\d|2[0-3]):[0-5]\d", offset):
        raise ValueError("Expected an offset in +/-HH:MM format")
    records = [collect(folder, dred, offset, fallback_id) for folder in folders]
    with closing(sqlite3.connect(database)) as db, db:
        db.execute("PRAGMA foreign_keys=ON")
        db.execute("BEGIN IMMEDIATE")
        prepare_database(db, create=True)
        for session_id, fields, sources in records:
            db.execute("""INSERT INTO sessions VALUES (?,?,?,?,?,?,?)
                ON CONFLICT(session_id) DO UPDATE SET
                version=coalesce(excluded.version,version), profile=coalesce(excluded.profile,profile),
                render=coalesce(excluded.render,render), swap_chain=coalesce(excluded.swap_chain,swap_chain),
                execution_mode=coalesce(excluded.execution_mode,execution_mode),
                xefg_last_enabled=coalesce(excluded.xefg_last_enabled,xefg_last_enabled)""", (session_id, *fields))
            for source, (samples, signs) in sources.items():
                db.execute("""INSERT INTO sources VALUES (?,?,?) ON CONFLICT(session_id,source)
                    DO UPDATE SET timed_engine_samples=excluded.timed_engine_samples""", (session_id, source, samples))
                db.execute("DELETE FROM observations WHERE session_id=? AND source=?", (session_id, source))
                for signature, stamps in signs.items():
                    times = sorted(t.isoformat() for t in stamps if t)
                    db.execute("INSERT INTO observations VALUES (?,?,?,?,?,?,?)",
                               (session_id, source, signature, len(stamps), len(times),
                                times[0] if times else None, times[-1] if times else None))
    return [record[0] for record in records]


def read_index(database, signature=None):
    with closing(sqlite3.connect(database.resolve().as_uri() + "?mode=ro", uri=True)) as db:
        prepare_database(db, create=False)
        db.row_factory = sqlite3.Row
        db.execute("BEGIN")
        sessions = [dict(row) for row in db.execute("SELECT * FROM sessions ORDER BY session_id")]
        for row in sessions:
            present = {s["source"]: s["timed_engine_samples"] for s in db.execute(
                "SELECT source,timed_engine_samples FROM sources WHERE session_id=? ORDER BY source",
                (row["session_id"],))}
            row["sources"] = {s: {"present": s in present, "timed_engine_samples": present.get(s)}
                              for s in (*LOGS, "decoded_dred")}
        select = "SELECT * FROM incidents WHERE signature=?" if signature else "SELECT * FROM incidents"
        incidents = [dict(row) for row in db.execute(select + " ORDER BY session_id,signature",
                                                      (signature,) if signature else ())]
    return {"sessions": sessions, "incidents": incidents}


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    modes = parser.add_subparsers(dest="mode", required=True)
    ingest = modes.add_parser("add", help="Index one or more archived session directories")
    ingest.add_argument("database", type=Path)
    ingest.add_argument("sessions", type=Path, nargs="+")
    ingest.add_argument("--dred", type=Path, help="Decoded DRED JSON for a single session")
    ingest.add_argument("--local-offset", help="UTC offset for logs with local times, e.g. --local-offset=-03:00")
    ingest.add_argument("--session-id", help="Stable archive ID when session.json has none")
    show = modes.add_parser("show", help="Query an existing index in read-only mode")
    show.add_argument("database", type=Path)
    show.add_argument("--signature", choices=SIGNS)
    args = parser.parse_args()
    try:
        if args.mode == "add":
            result = {"indexed": index_sessions(args.database, args.sessions, args.dred,
                                                args.local_offset, args.session_id)}
        else:
            result = read_index(args.database, args.signature)
        print(json.dumps(result, indent=2, ensure_ascii=True))
    except (ValueError, OSError, sqlite3.Error, TypeError, KeyError) as error:
        parser.exit(2, f"Cannot process incident index: {error}\n")
