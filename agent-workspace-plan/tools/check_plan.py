#!/usr/bin/env python3
"""Check planning-package consistency. This does not test the application."""
from __future__ import annotations
import json
import re
import sys
from pathlib import Path

def main() -> int:
    root = Path(__file__).resolve().parents[1]
    errors: list[str] = []
    def load(name: str) -> dict:
        try:
            return json.loads((root / name).read_text(encoding="utf-8"))
        except (OSError, json.JSONDecodeError) as exc:
            errors.append(f"{name}: {exc}")
            return {}
    def indexed(items: list[dict], kind: str) -> dict[str, dict]:
        result = {}
        for item in items:
            key = item.get("id")
            if not isinstance(key, str) or not key:
                errors.append(f"{kind}: missing/invalid ID")
                continue
            if key in result:
                errors.append(f"{kind}: duplicate ID {key}")
            result[key] = item
        return result
    reqs=indexed(load("spec/requirements.json").get("requirements",[]),"requirement")
    tests=indexed(load("spec/test-cases.json").get("tests",[]),"test")
    tasks=indexed(load("spec/backlog.json").get("tasks",[]),"task")
    adapters=load("spec/adapter-matrix.json").get("adapters",[])
    for label, records in [("requirements",reqs),("tests",tests),("tasks",tasks)]:
        if not records: errors.append(f"No {label} found")
    tested_reqs=set()
    covered_tests=set()
    for tid,test in tests.items():
        for req in test.get("requirements",[]):
            if req not in reqs: errors.append(f"{tid}: unknown requirement {req}")
            tested_reqs.add(req)
        for field in ["given","when","expected","status"]:
            if not test.get(field): errors.append(f"{tid}: missing {field}")
        if test.get("status")=="passed" and not test.get("evidence"):
            errors.append(f"{tid}: passed without evidence")
    for tid,task in tasks.items():
        for dep in task.get("depends_on",[]):
            if dep not in tasks: errors.append(f"{tid}: unknown dependency {dep}")
        for req in task.get("requirements",[]):
            if req not in reqs: errors.append(f"{tid}: unknown requirement {req}")
        for test in task.get("acceptance_tests",[]):
            if test not in tests: errors.append(f"{tid}: unknown test {test}")
            covered_tests.add(test)
        for doc in task.get("required_reading",[]):
            if not (root/doc).is_file(): errors.append(f"{tid}: missing reading {doc}")
        if task.get("status")=="done" and not task.get("evidence"):
            errors.append(f"{tid}: done without evidence")
    for req in sorted(set(reqs)-tested_reqs): errors.append(f"Uncovered requirement: {req}")
    for test in sorted(set(tests)-covered_tests): errors.append(f"Test not assigned to a task: {test}")
    visiting=set(); visited=set()
    def visit(tid: str) -> None:
        if tid in visiting:
            errors.append(f"Dependency cycle at {tid}"); return
        if tid in visited: return
        visiting.add(tid)
        for dep in tasks[tid].get("depends_on",[]):
            if dep in tasks: visit(dep)
        visiting.remove(tid); visited.add(tid)
    for tid in tasks: visit(tid)
    required=["README.md","START_HERE.md","AGENTS.md","CLAUDE.md","HANDOFF_TO_YELLOW.md", "state/STATUS.md","state/OPEN_QUESTIONS.md","state/DEBT.md","state/LEARNINGS.md", "docs/PRODUCT.md","docs/ARCHITECTURE.md","docs/PROTOCOL.md","docs/RECOVERY.md","docs/ADAPTERS.md", "docs/PERFORMANCE.md","docs/UX.md","docs/ROADMAP.md","docs/ACCEPTANCE.md","docs/RESEARCH.md", "docs/DECISIONS.md","docs/HANDOFF.md","docs/SECURITY_OPERATIONS.md"]
    for doc in required:
        if not (root/doc).is_file(): errors.append(f"Missing required file: {doc}")
    research=(root/"docs/RESEARCH.md").read_text(encoding="utf-8") if (root/"docs/RESEARCH.md").is_file() else ""
    known_sources=set(re.findall(r"^### (S\d+)\b",research,re.M))
    for md in root.rglob("*.md"):
        for source in re.findall(r"\bS\d{2}\b",md.read_text(encoding="utf-8")):
            if source not in known_sources: errors.append(f"{md.relative_to(root)}: unknown source {source}")
    if {a.get("harness") for a in adapters}!={"claude","codex","opencode"}:
        errors.append("Adapter set must be Claude, Codex and OpenCode only")
    if errors:
        print("PLAN CHECK FAILED")
        for error in errors: print(f"- {error}")
        return 1
    print(f"PLAN CHECK PASSED: {len(reqs)} requirements, {len(tests)} acceptance scenarios, {len(tasks)} tickets, {len(adapters)} native adapters.")
    print("Dependency graph is acyclic; cross-references and required files are valid.")
    print("This is plan validation only. No application or live-provider tests are claimed.")
    return 0

if __name__ == "__main__":
    sys.exit(main())
