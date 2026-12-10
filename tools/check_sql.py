#!/usr/bin/env python3
"""The generated SQL runs in real databases, in every variant: the ER test diagrams, the samples and the
relational examples (app/crates/core/tests/data/rm_examples.json), each with both naming styles; as
stored with both quotings and both rule sets, with every other option of every decision, and, where
the diagram has functional dependencies, decomposed by 3NF synthesis and by BCNF (`devtool sql-variants`). Each script runs twice, so that its DROP statements are tried too.

  sqlite      in memory, with Python's own sqlite3
  postgresql  in a throwaway local server (initdb, pg_ctl), where PostgreSQL is installed
  oracle      in a throwaway container of gvenzl/oracle-free:23-slim-faststart (podman or docker,
              the image pulled); slow, so only when asked for: a release check

    tools/check_sql.py [sqlite] [postgresql] [oracle]      (default: sqlite postgresql)
"""
import json
import shutil
import sqlite3
import subprocess
import sys
import tempfile
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
APP = ROOT / "app"
PORT = "54331"
ORACLE_IMAGE = "docker.io/gvenzl/oracle-free:23-slim-faststart"
_cache: dict[str, list[tuple[str, str]]] = {}


def scripts(dialect: str) -> list[tuple[str, str]]:
    """(name, script) for every variant in this dialect."""
    if dialect in _cache:
        return _cache[dialect]
    subprocess.run(["cargo", "build", "--quiet", "--release", "-p", "devtool"], cwd=APP, check=True)
    with tempfile.TemporaryDirectory() as tmp:
        files = sorted(str(p) for d in ("test_diagrams", "samples") for p in (APP / d).glob("*.erd"))
        examples = json.loads((APP / "crates/core/tests/data/rm_examples.json").read_text())
        for group, items in examples.items():
            for key, text in items.items():
                f = Path(tmp) / f"example_{group}_{key}.erd"
                f.write_text(text)
                files.append(str(f))
        out = subprocess.run([str(APP / "target/release/devtool"), "sql-variants", dialect, *files],
                             capture_output=True, text=True, check=True)
    _cache[dialect] = [(v["name"], v["sql"]) for v in json.loads(out.stdout)]
    return _cache[dialect]


def run_sqlite() -> list[str]:
    failed = []
    for name, sql in scripts("sqlite"):
        try:
            db = sqlite3.connect(":memory:")
            db.executescript(sql)
            db.executescript(sql)
            db.close()
        except sqlite3.Error as e:
            failed.append(f"{name}: {e}")
    print(f"sqlite: {len(scripts('sqlite'))} scripts, {len(failed)} failed")
    return failed


def run_postgresql() -> list[str]:
    if not (shutil.which("initdb") and shutil.which("pg_ctl") and shutil.which("psql")):
        print("postgresql: not installed, skipped")
        return []
    failed = []
    with tempfile.TemporaryDirectory() as tmp:
        db = Path(tmp) / "db"
        subprocess.run(["initdb", "-D", str(db), "-A", "trust", "-U", "postgres"], capture_output=True, check=True)
        subprocess.run(["pg_ctl", "-D", str(db), "-l", str(Path(tmp) / "log"), "-w", "-o",
                        f"-p {PORT} -k {tmp} -c listen_addresses=''", "start"], capture_output=True, check=True)
        psql = ["psql", "-h", tmp, "-p", PORT, "-U", "postgres", "-q"]
        try:
            for name, sql in scripts("postgresql"):
                subprocess.run(psql + ["-c", "DROP SCHEMA public CASCADE; CREATE SCHEMA public;"], capture_output=True)
                r = subprocess.run(psql + ["-v", "ON_ERROR_STOP=1"], input=sql + sql, capture_output=True, text=True)
                if r.returncode != 0:
                    errors = [l for l in r.stderr.splitlines() if not l.startswith("NOTICE")]
                    failed.append(f"{name}: {' '.join(errors)[:400]}")
        finally:
            subprocess.run(["pg_ctl", "-D", str(db), "-m", "fast", "stop"], capture_output=True)
    print(f"postgresql: {len(scripts('postgresql'))} scripts, {len(failed)} failed")
    return failed


def run_oracle() -> list[str]:
    tool = shutil.which("podman") or shutil.which("docker")
    if not tool:
        print("oracle: podman/docker not found, skipped")
        return []
    if subprocess.run([tool, "image", "exists", ORACLE_IMAGE], capture_output=True).returncode:
        print(f"oracle: image {ORACLE_IMAGE} not present (pull it first), skipped")
        return []
    name = "erdtex-check-oracle"
    subprocess.run([tool, "run", "-d", "--rm", "--name", name, "-e", "ORACLE_PASSWORD=check", ORACLE_IMAGE],
                   check=True, capture_output=True)
    failed = []
    try:
        for _ in range(100):
            log = subprocess.run([tool, "logs", name], capture_output=True, text=True)
            if "DATABASE IS READY TO USE" in log.stdout + log.stderr:
                break
            time.sleep(3)
        sqlplus = [tool, "exec", "-i", name, "sqlplus", "-s"]
        subprocess.run(sqlplus + ["system/check@localhost/FREEPDB1"], capture_output=True, text=True,
                       input="create user erd identified by erd quota unlimited on users;\n"
                             "grant create session, create table, create view to erd;\nexit\n")
        clean = ("BEGIN FOR t IN (SELECT view_name FROM user_views) LOOP EXECUTE IMMEDIATE "
                 "'DROP VIEW \"'||t.view_name||'\"'; END LOOP; END;\n/\n"
                 "BEGIN FOR t IN (SELECT table_name FROM user_tables) LOOP EXECUTE IMMEDIATE "
                 "'DROP TABLE \"'||t.table_name||'\" CASCADE CONSTRAINTS PURGE'; END LOOP; END;\n/\n")
        for case, sql in scripts("oracle"):
            script = "WHENEVER SQLERROR EXIT FAILURE\nSET FEEDBACK OFF\n" + clean + sql + "\n" + sql + "\nEXIT\n"
            r = subprocess.run(sqlplus + ["erd/erd@localhost/FREEPDB1"], input=script, capture_output=True, text=True)
            if r.returncode:
                failed.append(f"{case}: {(r.stdout + r.stderr).strip()[-400:]}")
    finally:
        subprocess.run([tool, "stop", name], capture_output=True)
    print(f"oracle: {len(scripts('oracle'))} scripts, {len(failed)} failed")
    return failed


def main() -> int:
    which = sys.argv[1:] or ["sqlite", "postgresql"]
    runners = {"sqlite": run_sqlite, "postgresql": run_postgresql, "oracle": run_oracle}
    unknown = [w for w in which if w not in runners]
    if unknown:
        print(f"unknown: {' '.join(unknown)} (sqlite, postgresql, oracle)")
        return 2
    failed = [f for w in which for f in runners[w]()]
    for f in failed:
        print("FAIL", f)
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
