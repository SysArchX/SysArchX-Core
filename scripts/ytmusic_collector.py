#!/usr/bin/env python3
"""
SysArchX - YouTube Music history collector (official ytmusicapi OAuth).

- Authenticates via ytmusicapi OAuth device flow (no cookies).
- Persists oauth.json for automatic token refresh.
- Polls listening history and writes a normalized JSON file for the Rust backend.
- Also POSTs new tracks to the SysArchX server ingest endpoint.

Usage:
  python3 ytmusic_collector.py auth          # one-time device auth
  python3 ytmusic_collector.py run           # run collector loop
  python3 ytmusic_collector.py once          # fetch once and print
"""
import json
import os
import sys
import time
import pathlib
import datetime
import urllib.request
import urllib.error

try:
    from ytmusicapi import YTMusic, setup_oauth
except Exception as e:
    print("ERROR: ytmusicapi not installed. pip install ytmusicapi", e)
    sys.exit(1)

DATA_DIR = pathlib.Path(os.environ.get("SYSARCHX_DATA_DIR", str(pathlib.Path.home() / ".local/share/sysarchx")))
OAUTH_FILE = DATA_DIR / "ytmusic_oauth.json"
HISTORY_FILE = DATA_DIR / "ytmusic_history.json"
STATE_FILE = DATA_DIR / "ytmusic_state.json"
SERVER_INGEST = os.environ.get("SYSARCHX_INGEST_URL", "http://127.0.0.1:8095/api/music/ingest")
POLL_SECONDS = int(os.environ.get("SYSARCHX_YTMUSIC_POLL", "120"))


def log(*a):
    ts = datetime.datetime.now().strftime("%Y-%m-%d %H:%M:%S")
    print(f"[{ts}]", *a, flush=True)


def ensure_dirs():
    DATA_DIR.mkdir(parents=True, exist_ok=True)


def do_auth():
    ensure_dirs()
    log("Starting OAuth device flow. You will get a code to authorize at google.com/device")
    # ytmusicapi >= 1.8
    try:
        setup_oauth(filepath=str(OAUTH_FILE), open_browser=False)
    except TypeError:
        # older signature
        setup_oauth(filepath=str(OAUTH_FILE))
    log(f"OAuth token saved to {OAUTH_FILE}")


def load_client():
    if not OAUTH_FILE.exists():
        raise FileNotFoundError(f"OAuth file not found: {OAUTH_FILE}. Run: python3 {sys.argv[0]} auth")
    # ytmusicapi 1.8+ takes auth=str path to oauth json
    try:
        return YTMusic(str(OAUTH_FILE))
    except Exception:
        return YTMusic(auth=str(OAUTH_FILE))


def normalize_track(item):
    # item from get_history()
    video_id = item.get("videoId") or ""
    title = item.get("title") or ""
    artists = item.get("artists") or []
    artist = ", ".join([a.get("name", "") for a in artists if a.get("name")]) if artists else ""
    album = ""
    if item.get("album"):
        album = item["album"].get("name") or ""
    thumbs = item.get("thumbnails") or []
    cover = thumbs[-1].get("url", "") if thumbs else ""
    # history doesn't give played_at; use now as observation time
    # we dedupe by (video_id, played_at_minute_bucket) to avoid spamming
    played_at = item.get("played") or datetime.datetime.utcnow().replace(microsecond=0).isoformat() + "Z"
    # if played is like "Today" or missing, generate a stable-ish timestamp per poll window
    if not isinstance(played_at, str) or not played_at or played_at.lower() in ("today", "yesterday"):
        # use minute bucket so repeated polls don't duplicate
        now = datetime.datetime.utcnow()
        bucket = now.replace(second=0, microsecond=0)
        played_at = bucket.isoformat() + "Z"
    return {
        "video_id": video_id,
        "title": title,
        "artist": artist,
        "album": album,
        "cover_url": cover,
        "played_at": played_at,
        "source": "ytmusic",
        "synced": True,
    }


def load_history():
    if HISTORY_FILE.exists():
        try:
            return json.loads(HISTORY_FILE.read_text())
        except Exception:
            return []
    return []


def save_history(items):
    # keep last 2000
    items = items[-2000:]
    HISTORY_FILE.write_text(json.dumps(items, ensure_ascii=False, indent=2))


def load_state():
    if STATE_FILE.exists():
        try:
            return json.loads(STATE_FILE.read_text())
        except Exception:
            return {}
    return {}


def save_state(state):
    STATE_FILE.write_text(json.dumps(state, ensure_ascii=False, indent=2))


def post_to_server(new_items):
    if not new_items:
        return
    payload = json.dumps({"items": new_items}, ensure_ascii=False).encode("utf-8")
    req = urllib.request.Request(SERVER_INGEST, data=payload, headers={"Content-Type": "application/json"}, method="POST")
    try:
        with urllib.request.urlopen(req, timeout=10) as r:
            body = r.read().decode("utf-8", errors="ignore")
            log("Ingested to server:", body[:200])
    except Exception as e:
        log("Server ingest failed (will keep local file):", e)


def fetch_once():
    yt = load_client()
    history = yt.get_history()
    tracks = []
    for item in history:
        t = normalize_track(item)
        if t["video_id"] or t["title"]:
            tracks.append(t)
    return tracks


def merge_tracks(existing, new_tracks):
    # dedupe by video_id + played_at
    seen = set()
    merged = []
    for t in existing + new_tracks:
        k = (t.get("video_id",""), t.get("played_at",""))
        if k in seen:
            continue
        seen.add(k)
        merged.append(t)
    # sort by played_at
    merged.sort(key=lambda x: x.get("played_at",""))
    return merged


def run_loop():
    ensure_dirs()
    log("Starting YTMusic collector loop")
    while True:
        try:
            new_tracks = fetch_once()
            existing = load_history()
            # determine which are actually new
            existing_keys = set((t.get("video_id",""), t.get("played_at","")) for t in existing)
            fresh = [t for t in new_tracks if (t.get("video_id",""), t.get("played_at","")) not in existing_keys]
            if fresh:
                merged = merge_tracks(existing, fresh)
                save_history(merged)
                post_to_server(fresh)
                log(f"Added {len(fresh)} new tracks (total {len(merged)})")
            else:
                # still refresh file so server can pick it up
                if not HISTORY_FILE.exists():
                    save_history(new_tracks)
                log(f"No new tracks (history size {len(existing)})")
        except FileNotFoundError as e:
            log(str(e))
            log("Waiting for auth...")
        except Exception as e:
            log("Collector error:", repr(e))
        time.sleep(POLL_SECONDS)


def main():
    if len(sys.argv) < 2:
        print(__doc__)
        sys.exit(1)
    cmd = sys.argv[1]
    if cmd == "auth":
        do_auth()
    elif cmd == "once":
        tracks = fetch_once()
        print(json.dumps(tracks[:10], ensure_ascii=False, indent=2))
        log(f"Fetched {len(tracks)} tracks")
    elif cmd == "run":
        run_loop()
    else:
        print(__doc__)
        sys.exit(1)


if __name__ == "__main__":
    main()
