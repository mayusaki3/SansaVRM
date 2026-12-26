"""番号付きランナー単体テスト。製品スキーマの合否とは独立する。"""

from __future__ import annotations

import io
import json
import runpy
import sys
import tempfile
import unittest
from copy import deepcopy
from pathlib import Path
from unittest.mock import patch

from jsonschema import Draft202012Validator

import phase1a_runner as runner


class RunnerTest(unittest.TestCase):
    """隔離ディレクトリを利用し、実リポジトリの入力を変更しない。"""

    def setUp(self) -> None:
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.schema_name = "test.schema.json"
        self.fixture = f"{runner.FIXTURE_DIR}/base.json"
        self.case_path = f"{runner.CASE_DIR}/cases.json"
        self.schema_file = f"schemas/{self.schema_name}"
        self.schema = {
            "$schema": runner.DRAFT,
            "$id": runner.SCHEMA_BASE + self.schema_name,
            "type": "object",
            "required": ["a"],
            "properties": {"a": {"oneOf": [{"type": "string"}, {"type": "integer"}]}},
            "$defs": {"second": {"type": "integer"}},
        }
        self.write(self.schema_file, self.schema)
        self.write(self.fixture, {"a": "ok"})
        self.case = {
            "id": "SCHEMA-P1A-001",
            "schema": self.schema_name,
            "fixture": self.fixture,
            "changes": [],
            "expected": {"valid": True},
        }
        self.write(self.case_path, [self.case])

    def write(self, name: str, value: object) -> None:
        """テスト専用の JSON を生成する。"""
        path = self.root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(json.dumps(value), encoding="utf-8")

    def registry(self):
        """最小スキーマだけを対象にして Registry を作成する。"""
        with patch.object(runner, "SCHEMA_FILES", (self.schema_name,)):
            return runner.load_schemas(self.root)

    def evaluate(self, **updates):
        """最小ケースを変更して個別結果を取得する。"""
        registry, results = self.registry()
        return runner.evaluate_case(self.root, dict(self.case, **updates), registry, results)

    def test_runner_001_pointers(self) -> None:
        """RUNNER-001: Pointer のエスケープ、根、不正構文。"""
        self.assertEqual(runner.pointer_tokens(""), [])
        self.assertEqual(runner.pointer_tokens("/a~1b/~0/0/"), ["a/b", "~", "0", ""])
        self.assertEqual(runner.pointer_text(["a/b", "~", 0, ""]), "/a~1b/~0/0/")
        self.assertEqual(runner.pointer_text([]), "")
        for invalid in (None, "a", "/~2", "/~"):
            with self.subTest(invalid=invalid), self.assertRaises(ValueError):
                runner.pointer_tokens(invalid)

    def test_runner_002_object_operations(self) -> None:
        """RUNNER-002: オブジェクト操作と基準・変更値の非破壊性。"""
        base = {"obj": {"a": 1}, "a/b": None}
        changes = [
            {"op": "add", "path": "/obj/b", "value": {"x": 2}},
            {"op": "replace", "path": "/obj/a", "value": 3},
            {"op": "remove", "path": "/a~1b"},
        ]
        result = runner.apply_changes(base, changes)
        self.assertEqual(result, {"obj": {"a": 3, "b": {"x": 2}}})
        result["obj"]["b"]["x"] = 5
        self.assertEqual(base, {"obj": {"a": 1}, "a/b": None})
        self.assertEqual(changes[0]["value"], {"x": 2})
        for change in [
            {"op": "add", "path": "/obj/a", "value": 2},
            {"op": "replace", "path": "/obj/c", "value": 2},
            {"op": "remove", "path": "/obj/c"},
        ]:
            with self.subTest(change=change), self.assertRaises(ValueError):
                runner.apply_changes(base, [change])

    def test_runner_003_array_operations(self) -> None:
        """RUNNER-003: 配列の挿入・末尾追加・置換・削除・境界。"""
        base = [{"a": [1, 2]}]
        changes = [
            {"op": "add", "path": "/0/a/1", "value": 3},
            {"op": "add", "path": "/0/a/3", "value": 4},
            {"op": "add", "path": "/0/a/-", "value": 5},
            {"op": "replace", "path": "/0/a/0", "value": 9},
            {"op": "remove", "path": "/0/a/2"},
        ]
        self.assertEqual(runner.apply_changes(base, changes), [{"a": [9, 3, 4, 5]}])
        for token in ("-1", "01", "1.0", "a", "-", "2"):
            with self.subTest(token=token), self.assertRaises(ValueError):
                runner.array_index(token, 2)
        with self.assertRaises(ValueError):
            runner.array_index("3", 2, add=True)

    def test_runner_004_invalid_data(self) -> None:
        """RUNNER-004: 不正操作・親不存在・読込失敗。"""
        for changes, exception in (
            (None, ValueError),
            ([{"op": "move", "path": "/a"}], ValueError),
            ([{"op": "replace", "path": "", "value": 1}], ValueError),
            ([{"op": "remove", "path": "/not_found/x"}], KeyError),
            ([{"op": "add", "path": "/a/x", "value": 1}], ValueError),
            ([{"op": "add", "path": "/b"}], KeyError),
        ):
            with self.subTest(changes=changes), self.assertRaises(exception):
                runner.apply_changes({"a": 1}, changes)
        with self.assertRaises(FileNotFoundError):
            runner.read_json(self.root / "absent.json")
        invalid = self.root / "invalid.json"
        invalid.write_text("{", encoding="utf-8")
        with self.assertRaises(json.JSONDecodeError):
            runner.read_json(invalid)
        for constant in ("NaN", "Infinity", "-Infinity"):
            invalid.write_text(constant, encoding="utf-8")
            with self.subTest(constant=constant), self.assertRaises(ValueError):
                runner.read_json(invalid)

    def test_runner_005_manifest(self) -> None:
        """RUNNER-005: IDの順序、欠落、重複、不正ファイル。"""
        other = dict(self.case, id="SCHEMA-P1A-002")
        ids = (self.case["id"], other["id"])
        self.write(self.case_path, [other, self.case])
        self.assertEqual([c["id"] for c in runner.load_cases(self.root, ids)], list(ids))
        for records in ([self.case], [self.case, self.case], {"bad": True}):
            with self.subTest(records=records), self.assertRaises(ValueError):
                self.write(self.case_path, records)
                runner.load_cases(self.root, ids)

    def test_runner_006_schema_registry(self) -> None:
        """RUNNER-006: schema・meta・参照の失敗/成功を分ける。"""
        registry, results = self.registry()
        self.assertEqual(results[self.schema_name].status, "PASS")
        self.assertIsNotNone(registry.resolver().lookup(self.schema["$id"] + "#/$defs/second"))
        for modification in (
            {"$id": "https://example.invalid/test"},
            {"$schema": "https://example.invalid/draft"},
            {"type": "bad"},
            {"$defs": {"unused": {"$ref": "https://example.invalid/missing"}}},
            {"$defs": {"unused": {"$ref": "#/$defs/missing"}}},
            {"$defs": {"unused": {"$ref": "#/type"}}},
        ):
            with self.subTest(modification=modification):
                self.write(self.schema_file, dict(self.schema, **modification))
                self.assertEqual(self.registry()[1][self.schema_name].status, "ERROR")
        # 追加スキーマと局所・相対参照。boolean schema は有効なサブスキーマ。
        self.write(self.schema_file, dict(self.schema, **{"$defs": {
            "local": {"$ref": "extra.schema.json#/$defs/item"}, "bool": True}}))
        self.write("schemas/extra.schema.json", {
            "$schema": runner.DRAFT, "$id": runner.SCHEMA_BASE + "extra.schema.json",
            "$defs": {"item": {"type": "integer"}},
        })
        results = self.registry()[1]
        self.assertEqual([result.status for result in results.values()], ["PASS", "PASS"])
        (self.root / self.schema_file).unlink()
        self.assertEqual(self.registry()[1][self.schema_name].status, "ERROR")

    def test_runner_007_expectations(self) -> None:
        """RUNNER-007: 正常/異常、子エラー、path・keyword・missing。"""
        self.assertEqual(self.evaluate().status, "PASS")
        replace = [{"op": "replace", "path": "/a", "value": None}]
        self.assertEqual(self.evaluate(changes=replace).status, "FAIL")
        expected = {"valid": False, "path": "/a", "keyword": "type"}
        self.assertEqual(self.evaluate(changes=replace, expected=expected).status, "PASS")
        self.assertEqual(self.evaluate(expected=expected).status, "FAIL")
        wrong = dict(expected, path="/b")
        self.assertEqual(self.evaluate(changes=replace, expected=wrong).status, "FAIL")
        wrong = dict(expected, keyword="minLength")
        self.assertEqual(self.evaluate(changes=replace, expected=wrong).status, "FAIL")
        remove = [{"op": "remove", "path": "/a"}]
        required = {"valid": False, "path": "", "keyword": "required", "missing": "a"}
        self.assertEqual(self.evaluate(changes=remove, expected=required).status, "PASS")
        self.assertEqual(self.evaluate(changes=remove, expected=dict(required, missing="b")).status, "FAIL")
        # required の指定があっても、実際に存在するキーの欠落を誤判定しない。
        errors = list(Draft202012Validator({"required": ["a", "b"]}).iter_errors({"a": 1}))
        self.assertFalse(runner.matches_error(errors[0], dict(required, missing="a")))
        # 仕様どおり個別 $defs を独立して検証できる。
        self.write(self.fixture, 2)
        self.assertEqual(self.evaluate(schema=self.schema_name + "#/$defs/second").status, "PASS")

    def test_runner_008_execution_errors(self) -> None:
        """RUNNER-008: 実行不能を期待異常の PASS にしない。"""
        expected = {"valid": False, "path": "", "keyword": "required"}
        for updates in (
            {"schema": "missing.schema.json"},
            {"schema": self.schema_name + "#/$defs/no_such"},
            {"fixture": "outside.json"},
            {"fixture": f"{runner.FIXTURE_DIR}/not_found.json"},
            {"changes": [{"op": "remove", "path": "/unknown"}]},
            {"expected": {"valid": 1}},
            {"expected": {"valid": False, "path": "", "keyword": ""}},
            {"expected": {"valid": False, "path": "", "keyword": 1}},
            {"expected": {"valid": False, "path": "", "keyword": "type", "missing": "x"}},
            {"expected": {"valid": False, "path": "", "keyword": "required", "missing": 1}},
        ):
            with self.subTest(updates=updates):
                self.assertEqual(self.evaluate(**({"expected": expected} | updates)).status, "ERROR")
        # 検証器が入力を書き換えたら ERROR。
        def mutate(_validator, data):
            data.clear()
            return iter(())
        # メタ検証も iter_errors を使用するため、先に registry は作る。
        registry, results = self.registry()
        with patch.object(runner.Draft202012Validator, "iter_errors", mutate):
            self.assertEqual(runner.evaluate_case(self.root, self.case, registry, results).status, "ERROR")
        self.assertEqual(runner.read_json(self.root / self.fixture), {"a": "ok"})
        (self.root / self.schema_file).unlink()
        self.assertEqual(self.evaluate(expected=expected).status, "ERROR")

    def test_runner_009_run(self) -> None:
        """RUNNER-009: 終了コード、結果集計、ケース継続。"""
        with patch.object(runner, "SCHEMA_FILES", (self.schema_name,)):
            output = io.StringIO()
            self.assertEqual(runner.run(self.root, output, (self.case["id"],)), 0)
            self.assertIn("CASES: total=1 PASS=1 FAIL=0 ERROR=0", output.getvalue())
            bad = dict(self.case, id="SCHEMA-P1A-002", expected={
                "valid": False, "path": "", "keyword": "required"})
            error = dict(self.case, id="SCHEMA-P1A-003", fixture="missing.json")
            cases = [error, bad, self.case]
            self.write(self.case_path, cases)
            output = io.StringIO()
            self.assertEqual(runner.run(self.root, output, tuple(c["id"] for c in cases)), 1)
            self.assertIn("CASES: total=3 PASS=1 FAIL=1 ERROR=1", output.getvalue())
            self.assertIn("SCHEMA-P1A-002 FAIL", output.getvalue())
            self.assertIn("SCHEMA-P1A-003 ERROR", output.getvalue())
            output = io.StringIO()
            self.assertEqual(runner.run(self.root, output, (self.case["id"],)), 2)
            self.assertIn("RUNNER-SETUP ERROR", output.getvalue())

    def test_runner_010_cli(self) -> None:
        """RUNNER-010: CLI 引数と既定ルート、実行エントリ。"""
        with patch.object(runner, "run", return_value=0) as run:
            self.assertEqual(runner.main([]), 0)
            self.assertEqual(run.call_args.args[0], Path(runner.__file__).resolve().parents[2])
            self.assertEqual(runner.main(["--root", str(self.root)]), 0)
            self.assertEqual(run.call_args.args[0], self.root.resolve())
        # 実際の CLI のメイン分岐も実行し、全550件がないと成功しないことを検査。
        with patch.object(sys, "argv", [str(runner.__file__), "--root", str(self.root)]), \
             patch.object(sys, "stdout", io.StringIO()), self.assertRaises(SystemExit) as exit_:
            runpy.run_path(runner.__file__, run_name="__main__")
        self.assertEqual(exit_.exception.code, 2)
