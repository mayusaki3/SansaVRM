"""P1B-02 の138件を準備・実行するテスト専用CLI。stdoutは1行1 JSON。"""

import argparse
import base64
from collections import Counter
import json
from pathlib import Path
import platform
import subprocess
import sys

from p1b02_contract import compare, contract, digest

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tests/schema"))
from phase1a_runner import SCHEMA_FILES, apply_changes, read_json

COUNTS = {"glb": 23, "json": 12, "gltf": 55, "schema": 8,
          "extension": 10, "limit": 10, "meta": 6, "unit": 14}
IDS = {f"P1B02-{group.upper()}-{n:03}" for group, size in COUNTS.items()
       for n in range(1, size + 1)}


def prepare(root, case, vectors):
    """正本から一件のプローブ入力を作る。期待値を取り除き、原本は不変に保つ。"""
    source = case["input"]
    kind = source["kind"]
    if kind in {"embedded_glb", "repository_file"}:
        if kind == "repository_file":
            record = source
            data = (root / source["path"]).read_bytes()
        else:
            record = vectors[source["vector_id"]]
            if record["encoding"] != "base64":
                raise ValueError("unknown vector encoding")
            data = base64.b64decode(record["data"], validate=True)
        if len(data) != record["byte_count"] or digest(data) != record["sha256"]:
            raise ValueError("input byte count or SHA-256 mismatch")
        return {"operation": "inspect", "data": base64.b64encode(data).decode("ascii"),
                "limits": case.get("limits_override", {})}
    if kind == "existing_metadata_case":
        legacy, = [row for row in read_json(root / source["path"]) if row["id"] == source["case_id"]]
        if legacy["expected"] != case["expected"]["legacy"]:
            raise ValueError("legacy expectations changed")
        return {"operation": "metadata", "document": apply_changes(
            read_json(root / legacy["fixture"]), legacy["changes"])}
    if kind != "unit_scenario":
        raise ValueError(f"unknown input kind {kind}")
    request = dict(source["setup"])
    request.pop("expected", None)
    if request["operation"].startswith("initialize_registry"):
        schemas = {name: read_json(root / "schemas" / name) for name in SCHEMA_FILES}
        mutation = request.pop("mutation", None)
        if mutation:
            name = mutation["name"]
            if mutation["op"] == "remove_schema":
                del schemas[name]
            else:
                schemas[name] = apply_changes(schemas[name], [mutation])
        request.pop("sources")
        request["schemas"] = schemas
    return request


def catalog(root):
    """正本のケース群を読み、ID全集合と入力を確認した順序付き一覧を返す。"""
    rows = {}
    for path in sorted((root / "tests/validator/p1b02").glob("*.json")):
        group = read_json(path)
        if type(group["format_version"]) is not int or group["format_version"] != 1:
            raise ValueError(f"{path.name}: unexpected format version")
        for case in group["cases"]:
            key = case["id"]
            if key in rows or key.split("-")[1] != group["group"].upper():
                raise ValueError(f"duplicate ID or wrong group: {key}")
            request = prepare(root, case, group.get("vectors", {}))
            contract(case, request)
            rows[key] = case, request
    if rows.keys() != IDS:
        raise ValueError(f"case inventory mismatch: {sorted(rows.keys() ^ IDS)}")
    return [rows[key] for key in sorted(rows)]


def execute_probe(command, request):
    """シェルを介さず1ケースを送信。実行異常は呼出し側がERRORとして記録する。"""
    child = subprocess.run(command, input=json.dumps(request, ensure_ascii=False), encoding="utf-8",
                           capture_output=True, timeout=30, check=True)
    observation = json.loads(child.stdout)
    if not isinstance(observation["tool"], str) or not observation["tool"].strip():
        raise ValueError("tool name/version missing")
    return observation


def evaluate(case, request, probe):
    """一件を二度観測し、判定・差分・使用ツールを返す。"""
    first = probe(request)
    second = probe(request)
    differences = compare(case, request, first)
    if json.dumps(first, sort_keys=True) != json.dumps(second, sort_keys=True):
        differences.append("repeated observation differs")
    return {"status": "FAIL" if differences else "PASS", "differences": differences,
            "tool": first["tool"], "observed": first}


def fingerprint(request):
    """GLBでは元バイト列、それ以外では実際に送る入力の標準化JSONを識別する。"""
    if request["operation"] == "inspect":
        return digest(base64.b64decode(request["data"], validate=True))
    return digest(json.dumps(request, ensure_ascii=False, sort_keys=True, separators=(",", ":")).encode())


def main(argv=None, root=ROOT):
    """引数を処理し、準備成功/全合格は0、不一致は1、実行不能/未接続は2を返す。"""
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--prepare", action="store_true", help="検査済み入力を列挙する")
    mode.add_argument("--probe", nargs=argparse.REMAINDER, help="テストプローブ実行ファイルと引数")
    parser.add_argument("--revision", help="Gitメタデータのない正本コピーの基準SHA")
    args = parser.parse_args(argv)
    try:
        revision = args.revision or subprocess.check_output(
            ["git", "-C", str(root), "rev-parse", "HEAD"], text=True).strip()
        if args.probe == []:
            raise ValueError("--probe requires a command")
        rows = catalog(root)
    except (OSError, ValueError, KeyError, IndexError, subprocess.SubprocessError) as error:
        print(json.dumps({"status": "ERROR", "detail": str(error)}, ensure_ascii=True))
        return 2
    print(json.dumps({"revision": revision, "platform": platform.platform(),
                      "python": platform.python_version(), "cases": len(rows)}))
    counts = Counter()
    for case, request in rows:
        if args.prepare:
            result = {"status": "PREPARED"}
        elif args.probe is None:
            result = {"status": "NOT_RUN", "reason": "product probe required"}
        else:
            try:
                result = evaluate(case, request, lambda data: execute_probe(args.probe, data))
            except (OSError, ValueError, KeyError, TypeError, AttributeError, subprocess.SubprocessError) as error:
                result = {"status": "ERROR", "detail": str(error)}
        counts[result["status"]] += 1
        print(json.dumps({"id": case["id"], "input_sha256": fingerprint(request), **result},
                         ensure_ascii=True))
    print(json.dumps({"counts": counts}))
    if counts["NOT_RUN"] or counts["ERROR"]:
        return 2
    return int(counts["FAIL"] > 0)


if __name__ == "__main__":
    sys.exit(main())
