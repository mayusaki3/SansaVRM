"""Phase 1A JSON Schema 構造テストの実行器。

実ファイルのみを使用し、製品 Validator や MuJoCo の PoC とは独立する。
FAIL は期待不一致、ERROR はテスト実行不能。いずれも非ゼロ終了となる。
"""

from __future__ import annotations

import argparse
import json
import re
import sys
from copy import deepcopy
from pathlib import Path
from typing import Any, NamedTuple, TextIO

from jsonschema import Draft202012Validator
from referencing import Registry, Resource

# Phase 1A ケース実行とテスト仕様の追跡。
# @hldocs.ref doc-20260504-000402Z-SV0P#sec_mkpmwikadu86
# @hldocs.ref doc-20260504-000402Z-SV0P#sec_jr8qh37w8bp7
# @hldocs.ref doc-20260504-000402Z-SV0P#sec_vzlp63cs6ijf
# @hldocs.ref doc-20260504-000402Z-SV0P#sec_0fpvgz6ijt6v
# @hldocs.ref doc-20260504-000402Z-SV0P#sec_icplvysl7diw
# @hldocs.ref doc-20260504-000402Z-SV0P#sec_3epahm6f5ekm
# @hldocs.ref doc-20260504-000402Z-SV0P#sec_g92wmch96f7u
# @hldocs.ref doc-20260504-000402Z-SV0P#sec_e4y7z6v5
# @hldocs.ref doc-20260504-000402Z-SV0P#sec_f3a8b5w6

SCHEMA_BASE = "https://sansavrm.local/schema/sansavrm/v1/"
DRAFT = "https://json-schema.org/draft/2020-12/schema"
SCHEMA_FILES = (
    "compatibility.schema.json", "defs.schema.json", "diagnostics.schema.json",
    "extension-layer.schema.json", "geometry.schema.json", "model.schema.json",
    "modules.schema.json", "physics.schema.json", "revenue.schema.json",
    "rights.schema.json", "root.schema.json", "slots.schema.json",
    "states.schema.json",
)
CASE_DIR = "tests/schema/phase1a_cases"
FIXTURE_DIR = "tests/schema/valid/phase1a"
CASE_IDS = tuple(f"SCHEMA-P1A-{i:03d}" for i in range(1, 551))


class Result(NamedTuple):
    """個別のテスト結果（番号、状態、原因）。"""

    id: str
    status: str
    detail: str = ""


def reject_constant(value: str) -> Any:
    """JSON で定義されていない数値リテラルを拒否する。"""
    raise ValueError(f"invalid JSON constant: {value}")


def read_json(path: Path) -> Any:
    """UTF-8 JSON を読み込む（読込・構文エラーは呼出側へ伝播）。"""
    return json.loads(path.read_text(encoding="utf-8"), parse_constant=reject_constant)


def pointer_tokens(path: str) -> list[str]:
    """JSON Pointer をデコードする。空文字は根を示す。"""
    if path == "":
        return []
    if not isinstance(path, str) or not path.startswith("/") or re.search(r"~(?![01])", path):
        raise ValueError(f"invalid JSON pointer: {path!r}")
    return [token.replace("~1", "/").replace("~0", "~") for token in path[1:].split("/")]


def pointer_text(parts: Any) -> str:
    """エラーの絶対パスを RFC 6901 の文字列に変換する。"""
    return "".join("/" + str(part).replace("~", "~0").replace("/", "~1") for part in parts)


def array_index(token: str, size: int, add: bool = False) -> int:
    """配列の添字を厳密に検証する。add の場合だけ末尾指定を許容。"""
    if add and token == "-":
        return size
    if not re.fullmatch(r"0|[1-9][0-9]*", token):
        raise ValueError(f"invalid array index: {token!r}")
    index = int(token)
    if index >= size + int(add):
        raise ValueError(f"array index out of range: {index}")
    return index


def apply_changes(base: Any, changes: list[dict[str, Any]]) -> Any:
    """基準データの複製に厳密な add/remove/replace を順次適用する。

    Args:
        base: JSON 値。変更しない。
        changes: JSON Pointer で表した変更の順序付き配列。

    Returns:
        独立した変更済み JSON 値。失敗時は例外を送出する。
    """
    if not isinstance(changes, list):
        raise ValueError("changes must be an array")
    data = deepcopy(base)
    for change in changes:
        op = change["op"]
        parts = pointer_tokens(change["path"])
        if op not in ("add", "remove", "replace") or not parts:
            raise ValueError(f"unsupported change: {change!r}")
        parent = data
        for part in parts[:-1]:
            parent = parent[array_index(part, len(parent))] if isinstance(parent, list) else parent[part]
        key = parts[-1]
        if isinstance(parent, list):
            index = array_index(key, len(parent), add=op == "add")
            if op == "add":
                parent.insert(index, deepcopy(change["value"]))
            elif op == "remove":
                del parent[index]
            else:
                parent[index] = deepcopy(change["value"])
        elif isinstance(parent, dict):
            if (key in parent) == (op == "add"):
                raise ValueError(f"unexpected object member: {key!r} for {op}")
            if op == "remove":
                del parent[key]
            else:
                parent[key] = deepcopy(change["value"])
        else:
            raise ValueError(f"change parent is not a container: {change['path']}")
    return data


def load_cases(root: Path, ids: tuple[str, ...] = CASE_IDS) -> list[dict[str, Any]]:
    """マニフェスト全件を読み込み、ID の過不足・重複を拒否する。"""
    cases = []
    for path in sorted((root / CASE_DIR).glob("*.json")):
        records = read_json(path)
        if not isinstance(records, list):
            raise ValueError(f"case list must be an array: {path.name}")
        cases.extend(records)
    actual = sorted(case["id"] for case in cases)
    if actual != sorted(ids):
        raise ValueError(f"case ID set/count mismatch: expected {len(ids)}, got {len(actual)}")
    return sorted(cases, key=lambda case: case["id"])


def check_refs(resource: Resource, resolver: Any) -> None:
    """未使用分岐を含め、全サブスキーマの $ref をローカルで解決する。"""
    contents = resource.contents
    if isinstance(contents, dict) and "$ref" in contents:
        target = resolver.lookup(contents["$ref"]).contents
        if not isinstance(target, (dict, bool)):
            raise ValueError(f"$ref does not resolve to a schema: {contents['$ref']}")
    for sub in resource.subresources():
        check_refs(sub, resolver.in_subresource(sub))


def load_schemas(root: Path) -> tuple[Registry, dict[str, Result]]:
    """現行の共通スキーマを登録・メタ検証・参照検証する。

    Returns:
        ネットワーク取得を持たない Registry と、ファイル別結果。
        一部のスキーマが欠落していても他の検証を継続する。
    """
    registry = Registry()
    results = {}
    directory = root / "schemas"
    names = (*SCHEMA_FILES, *sorted({p.name for p in directory.glob("*.schema.json")}
                                    - set(SCHEMA_FILES)))
    numbers = {name: f"SCHEMA-META-{i:03d}" for i, name in enumerate(names, 1)}
    resources = {}
    for name in names:
        try:
            schema = read_json(directory / name)
            if schema["$id"] != SCHEMA_BASE + name or schema["$schema"] != DRAFT:
                raise ValueError("schema $id or $schema mismatch")
            Draft202012Validator.check_schema(schema)
            resource = Resource.from_contents(schema)
            resources[name] = resource
            registry = registry.with_resource(schema["$id"], resource)
        except Exception as error:  # 検証不能を正常な異常系と混同しない。
            results[name] = Result(numbers[name], "ERROR", f"{name}: {error}")
    registry = registry.crawl()
    for name, resource in resources.items():
        try:
            check_refs(resource, registry.resolver(SCHEMA_BASE + name))
            results[name] = Result(numbers[name], "PASS", name)
        except Exception as error:
            results[name] = Result(numbers[name], "ERROR", f"{name}: {error}")
    return registry, {name: results[name] for name in names}


def matches_error(error: Any, expected: dict[str, Any]) -> bool:
    """絶対位置・keyword・欠落名を比較し、複合エラーの子も探索する。"""
    if pointer_text(error.absolute_path) == expected["path"] and error.validator == expected["keyword"]:
        missing = expected.get("missing")
        if missing is None or (
            isinstance(error.instance, dict)
            and missing in error.validator_value
            and missing not in error.instance
        ):
            return True
    return any(matches_error(child, expected) for child in error.context)


def evaluate_case(root: Path, case: dict[str, Any], registry: Registry,
                  schema_results: dict[str, Result]) -> Result:
    """1ケースを評価する。入力・解決エラーは ERROR として報告する。"""
    number = case["id"]
    try:
        target = case["schema"]
        name = target.split("#", 1)[0]
        if schema_results[name].status != "PASS":
            raise ValueError(f"schema unavailable: {name}: {schema_results[name].detail}")
        fixture_dir = (root / FIXTURE_DIR).resolve()
        fixture = (root / case["fixture"]).resolve()
        if not fixture.is_relative_to(fixture_dir):
            raise ValueError("fixture outside phase1a fixture directory")
        expected = case["expected"]
        if type(expected["valid"]) is not bool:
            raise ValueError("expected.valid must be boolean")
        if not expected["valid"]:
            pointer_tokens(expected["path"])
            if not isinstance(expected["keyword"], str) or not expected["keyword"]:
                raise ValueError("expected.keyword must be a nonempty string")
            if "missing" in expected and (
                expected["keyword"] != "required" or not isinstance(expected["missing"], str)
            ):
                raise ValueError("expected.missing requires a required keyword and string")
        base = read_json(fixture)
        input_data = apply_changes(base, case["changes"])
        snapshot = json.dumps(input_data, sort_keys=True)
        validator = Draft202012Validator({"$ref": SCHEMA_BASE + target}, registry=registry)
        # 明示的な lookup により入力に依存せず参照先を検査する。
        registry.resolver().lookup(SCHEMA_BASE + target)
        errors = list(validator.iter_errors(input_data))
        if json.dumps(input_data, sort_keys=True) != snapshot:
            raise ValueError("validator mutated input")
        if expected["valid"]:
            if not errors:
                return Result(number, "PASS")
            return Result(number, "FAIL", "unexpected rejection: " + error_summary(errors))
        if any(matches_error(error, expected) for error in errors):
            return Result(number, "PASS")
        return Result(number, "FAIL", "expected rejection not matched: "
                      + str(expected) + "; actual: " + error_summary(errors))
    except Exception as error:
        return Result(number, "ERROR", f"{type(error).__name__}: {error}")


def error_summary(errors: list[Any]) -> str:
    """代表的な検証エラーを位置・種類・メッセージで表示する。"""
    if not errors:
        return "no validation errors"
    return "; ".join(f"{pointer_text(e.absolute_path)!r} {e.validator}: {e.message}"
                     for e in errors[:3])


def run(root: Path, output: TextIO, ids: tuple[str, ...] = CASE_IDS) -> int:
    """全ケースとメタ検証の結果を出力し、成功0／失敗1／設定エラー2を返す。"""
    try:
        cases = load_cases(root, ids)
        registry, schema_results = load_schemas(root)
    except Exception as error:
        print(f"RUNNER-SETUP ERROR: {type(error).__name__}: {error}", file=output)
        return 2
    case_results = [evaluate_case(root, case, registry, schema_results) for case in cases]
    meta = list(schema_results.values())
    for label, results in (("META", meta), ("CASES", case_results)):
        for result in results:
            print(f"{result.id} {result.status} {result.detail}".rstrip(), file=output)
        counts = {status: sum(r.status == status for r in results)
                  for status in ("PASS", "FAIL", "ERROR")}
        print(f"{label}: total={len(results)} PASS={counts['PASS']} "
              f"FAIL={counts['FAIL']} ERROR={counts['ERROR']}", file=output)
    return int(any(result.status != "PASS" for result in meta + case_results))


def main(argv: list[str] | None = None) -> int:
    """CLI。既定ルートはこのファイル自身の位置から決定する。"""
    parser = argparse.ArgumentParser(description="Phase 1A JSON Schema tests")
    parser.add_argument("--root", type=Path, default=Path(__file__).resolve().parents[2])
    args = parser.parse_args(argv)
    return run(args.root.resolve(), sys.stdout)


if __name__ == "__main__":
    raise SystemExit(main())
