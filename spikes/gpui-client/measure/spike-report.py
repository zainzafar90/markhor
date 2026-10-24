#!/usr/bin/env python3
"""Summarises spike-measure.py output: per-run values, then median and p95 across runs."""

import json
import statistics
import sys

SKIP_FRAMES = 30
WARMUP_SWITCHES = 10


def pct(values, p):
    ordered = sorted(values)
    if not ordered:
        return float("nan")
    rank = max(0, min(len(ordered) - 1, round(p / 100 * len(ordered) + 0.5) - 1))
    return ordered[rank]


def frames(run, refresh_hz):
    ms = (run.get("frame_ms") or run["frameMs"])[SKIP_FRAMES:]
    budget = 1000 / refresh_hz
    seconds = sum(ms) / 1000
    return {
        "fps": len(ms) / seconds if seconds else float("nan"),
        "p50": pct(ms, 50),
        "p95": pct(ms, 95),
        "p99": pct(ms, 99),
        "max": max(ms, default=float("nan")),
        "late": sum(1 for value in ms if value > budget * 1.5) / max(1, len(ms)) * 100,
        "frames": len(ms),
    }


def across(values):
    return f"median {statistics.median(values):.1f}, p95 {pct(values, 95):.1f}"


def main() -> int:
    path, refresh_hz = sys.argv[1], float(sys.argv[2])
    runs = json.load(open(path))
    summary = {}

    for key in ("cold_fresh", "cold"):
        if key in runs:
            spawn = [r["first_paint_unix_ms"] - r["spawned_unix_ms"] for r in runs[key]]
            main_ms = [r["first_paint_since_main_ms"] for r in runs[key]]
            window = [r["window_open_ms"] for r in runs[key]]
            fetch = [r["first_fetch_ms"] for r in runs[key]]
            client = [s - f for s, f in zip(spawn, fetch)]
            print(f"{key}: spawn->paint {[round(v) for v in spawn]} ({across(spawn)})")
            print(f"{key}: main->paint {across(main_ms)}; open_window {across(window)}")
            print(f"{key}: page fetch {[round(v) for v in fetch]} ({across(fetch)}); spawn->paint minus fetch {across(client)}")
            summary[key] = {"spawn_to_paint_ms": spawn, "main_to_paint_ms": main_ms, "window_open_ms": window,
                            "fetch_ms": fetch, "client_only_ms": client}

    if "switch" in runs:
        p50 = [pct(r["switch_ms"][WARMUP_SWITCHES:], 50) for r in runs["switch"]]
        p95 = [pct(r["switch_ms"][WARMUP_SWITCHES:], 95) for r in runs["switch"]]
        pooled = [v for r in runs["switch"] for v in r["switch_ms"][WARMUP_SWITCHES:]]
        print(f"switch: per-run p50 {across(p50)}; per-run p95 {across(p95)}; pooled p95 {pct(pooled, 95):.1f} max {max(pooled):.1f} n={len(pooled)}")
        summary["switch"] = {"p50": p50, "p95": p95}

    for key in ("scroll", "stream"):
        if key not in runs:
            continue
        stats = [frames(r, refresh_hz) for r in runs[key]]
        for name in ("fps", "p50", "p95", "p99", "max", "late"):
            print(f"{key}: frame {name} {across([s[name] for s in stats])}")
        rss = [max(r["rss_kib"]) / 1024 for r in runs[key] if r["rss_kib"]]
        print(f"{key}: RSS max MiB {across(rss)}; blocks {[r['blocks_loaded'] for r in runs[key]]}; px {[round(r['scrolled_px']) for r in runs[key]]}")
        summary[key] = {"frames": stats, "rss_max_mib": rss}
        if key == "stream":
            p50 = [pct(r["event_paint_ms"], 50) for r in runs[key]]
            p95 = [pct(r["event_paint_ms"], 95) for r in runs[key]]
            count = [len(r["event_paint_ms"]) for r in runs[key]]
            print(f"stream: event->paint p50 {across(p50)}; p95 {across(p95)}; samples {count}")
            summary[key]["event_paint"] = {"p50": p50, "p95": p95, "samples": count}

    if "web_cold" in runs:
        web = runs["web_cold"]
        cold = [r["coldOpenMs"] for r in web]
        client = [r["coldOpenMs"] - r["fetchMs"] for r in web]
        print(f"web_cold: nav->paint {[round(v) for v in cold]} ({across(cold)}); minus fetch {across(client)}")
        print(f"web_cold: fetch {across([r['fetchMs'] for r in web])}; heap MiB {across([r['heapMib'] for r in web])}; browser tree RSS MiB {across([r['treeRssMib'] for r in web])}")
        summary["web_cold"] = {"nav_to_paint_ms": cold, "client_only_ms": client}

    if "web_scroll_headed" in runs:
        stats = [frames(r, refresh_hz) for r in runs["web_scroll_headed"]]
        for name in ("fps", "p50", "p95", "p99", "max", "late"):
            print(f"web_scroll_headed: frame {name} {across([s[name] for s in stats])}")
        speed = [r["px"] / (sum(r["frameMs"]) / 1000) for r in runs["web_scroll_headed"]]
        print(f"web_scroll_headed: px/s {across(speed)}; blocks {[r['loaded'] for r in runs['web_scroll_headed']]}")
        summary["web_scroll_headed"] = {"frames": stats}

    json.dump(summary, sys.stderr)
    return 0


if __name__ == "__main__":
    sys.exit(main())
