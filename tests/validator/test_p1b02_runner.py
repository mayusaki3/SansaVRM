"""P1B-02-04-A。ランナーの観測照合、異常系とCLIの番号付き単体テスト。"""

from collections import Counter
from contextlib import redirect_stdout
from copy import deepcopy
import io
import json
from pathlib import Path
import runpy
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

import p1b02_runner as runner
from p1b02_contract import STAGES, compare, contains, contract, digest


def simulated(case, request):
    """照合器の網羅テスト専用。製品プローブには接続せず人工観測を返す。"""
    actual, diagnostics, bounds = deepcopy(contract(case, request))
    actual.update(diagnostics=diagnostics, tool="harness-selftest/1")
    for diagnostic in diagnostics:
        diagnostic.setdefault("severity", "error")
        if diagnostic.get("code") == "READ_SVRM_SCHEMA":
            diagnostic["schema_path"] = "/properties/fixture/type"
    if request["operation"] == "inspect":
        for stage in STAGES:
            actual["stages"].setdefault(stage, "NOT_RUN")
    if case["id"].endswith("GLTF-045"):
        diagnostics[0]["location"] = {"json_pointer": "/skins/0"}
    if "measured_value" in bounds:
        actual["measured_value"] = bounds["measured_value"][0]
    return actual


class RunnerTests(unittest.TestCase):
    """製品結果と区別して報告する HAR 系ケース。"""

    @classmethod
    def setUpClass(cls):
        """138件の正本を一度だけ読み、各テストで変更時はコピーする。"""
        cls.rows = runner.catalog(runner.ROOT)
        cls.by_id = {c["id"][6:]: (c, r) for c, r in cls.rows}

    def cli(self, argv, **kwargs):
        """CLIの戻り値とJSONLレコードを返す。"""
        stream = io.StringIO()
        with redirect_stdout(stream):
            code = runner.main(argv, **kwargs)
        return code, [json.loads(line) for line in stream.getvalue().splitlines()]

    def test_HAR_001_inventory(self):
        """HAR-001 全件の一意性、操作・種類、入力だけの送信。"""
        self.assertEqual(len(self.by_id), 138)
        self.assertEqual(Counter(r["operation"] for _, r in self.rows)["inspect"], 118)
        self.assertEqual(Counter(r["operation"] for _, r in self.rows)["metadata"], 6)
        for _, request in self.rows:
            self.assertNotIn("expected", request)
            self.assertNotIn("id", request)
        self.assertEqual(runner.fingerprint(self.by_id["GLB-001"][1]),
                         digest((runner.ROOT / "examples/sansaxr/demo1/floor.svrm").read_bytes()))

    def test_HAR_002_inventory_failures(self):
        """HAR-002 空集合、形式版・種類・番号の破損を検出する。"""
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            folder = root / "tests/validator/p1b02"
            folder.mkdir(parents=True)
            case = self.by_id["UNIT-011"][0]
            for version, group, cases, reason in [
                (1, "unit", [], "inventory"), (True, "unit", [], "format"),
                (2, "unit", [], "format"), (1, "glb", [case], "wrong group"),
                (1, "unit", [case, case], "duplicate")]:
                (folder / "fixture.json").write_text(json.dumps(
                    {"format_version": version, "group": group, "cases": cases}), encoding="utf-8")
                with self.assertRaisesRegex(ValueError, reason):
                    runner.catalog(root)
        with self.assertRaisesRegex(ValueError, "unknown input kind"):
            runner.prepare(runner.ROOT, {"input": {"kind": "other"}}, {})

    def test_HAR_003_corrupt_vectors(self):
        """HAR-003 元バイトが同じでも宣言サイズ/ハッシュ異常は拒否する。"""
        case = self.by_id["GLB-003"][0]
        key = case["input"]["vector_id"]
        doc = runner.read_json(runner.ROOT / "tests/validator/p1b02/glb.json")
        for mutation in ({"byte_count": 0}, {"sha256": "00"}, {"encoding": "hex"}, {"data": "@@"}):
            vectors = {key: dict(doc["vectors"][key], **mutation)}
            with self.assertRaises(ValueError):
                runner.prepare(runner.ROOT, case, vectors)

    def test_HAR_004_fixture_mutations(self):
        """HAR-004 レガシー回帰の変異・初期化用Schema複製を具体値で確認する。"""
        case, request = self.by_id["META-001"]
        self.assertEqual(request["document"]["nodes"][1]["children"], [0])
        bad = deepcopy(case)
        bad["expected"]["legacy"]["valid"] = True
        with self.assertRaisesRegex(ValueError, "legacy"):
            runner.prepare(runner.ROOT, bad, {})
        original = self.by_id["UNIT-001"][1]["schemas"]
        self.assertEqual(len(original), 13)
        self.assertNotIn("defs.schema.json", self.by_id["UNIT-002"][1]["schemas"])
        self.assertNotEqual(original["model.schema.json"]["$id"],
                            self.by_id["UNIT-003"][1]["schemas"]["model.schema.json"]["$id"])

    def test_HAR_005_generated_contracts(self):
        """HAR-005 各ケースに要求値を与え、要求項目の欠落も個別に検出する。"""
        for case, request in self.rows:
            with self.subTest(case=case["id"]):
                actual = simulated(case, request)
                self.assertEqual(compare(case, request, actual), [])
                for key in contract(case, request)[0]:
                    partial = dict(actual)
                    del partial[key]
                    self.assertTrue(compare(case, request, partial), key)
        self.assertFalse(contains(True, 1))
        self.assertFalse(contains([1], [1, 2]))
        self.assertFalse(contains([1], [2]))

    def test_HAR_006_independent_witness(self):
        """HAR-006 手書きのmagic異常実測と、独立に作った誤答を比較する。"""
        case, request = self.by_id["GLB-011"]
        stage_map = dict.fromkeys(STAGES, "NOT_RUN")
        stage_map["container"] = "FAIL"
        error = {"code": "READ_GLB_MAGIC", "severity": "error", "stage": "container",
                 "location": {"byte_offset": 0}}
        actual = {"input_after_sha256":runner.fingerprint(request), "stages":stage_map,
                  "preflight_status":"INVALID", "parsed":False, "gate":False, "full_model_status":"BLOCKED",
                  "full_model_returned":False, "external_reads":0, "diagnostics":[error]}
        self.assertEqual(compare(case, request, actual), [])
        for wrong in (dict(error, severity="info"), dict(error, location={"byte_offset": 4}),
                      dict(error, code="READ_GLB_VERSION")):
            self.assertTrue(compare(case, request, dict(actual, diagnostics=[wrong])))
        self.assertTrue(compare(case, request, dict(actual, stages=dict(stage_map, json="UNKNOWN"))))
        with self.assertRaisesRegex(ValueError, "array"):
            compare(case, request, dict(actual, diagnostics={}))
        case, request = self.by_id["SCHEMA-008"]
        actual = simulated(case, request)
        broken = deepcopy(actual)
        del next(d for d in broken["diagnostics"] if d["code"] == "READ_SVRM_SCHEMA")["schema_path"]
        self.assertIn("schema_path", compare(case, request, broken))
        broken["stages"]["capability"] = "ERROR"
        self.assertIn("stage aggregate", compare(case, request, broken))
        self.assertEqual({d["stage"] for d in actual["diagnostics"]}, {"svrm_schema", "gltf_standard"})
        self.assertTrue(compare(case, request, dict(actual, diagnostics=actual["diagnostics"][:1])))

    def test_HAR_007_boundaries(self):
        """HAR-007 実測値・診断打切り・未対応箇所に不正な値を与える。"""
        case, request = self.by_id["LIMIT-001"]
        actual = simulated(case, request)
        for value in [actual["limit_value"], False, None]:
            self.assertIn("measured_value", compare(case, request, dict(actual, measured_value=value)))
        case, request = self.by_id["UNIT-010"]
        actual = simulated(case, request)
        actual["diagnostics"].append(actual["diagnostics"][0])
        self.assertIn("diagnostic_count", compare(case, request, actual))
        case, request = self.by_id["GLTF-045"]
        actual = simulated(case, request)
        actual["diagnostics"][0].pop("location")
        self.assertIn("unsupported feature location", compare(case, request, actual))

    def test_HAR_008_preservation_capability(self):
        """HAR-008 元JSONの勝手な補完、誤ゲート、バッファ、未実施範囲を検出する。"""
        for key, field, wrong in [("GLTF-001", "resolved_buffer_hashes", []),
                                  ("GLTF-004", "image_decode_coverage", "PASS"),
                                  ("GLB-008", "resolved_buffer_lengths", [4]),
                                  ("EXTENSION-007", "unknown_extensions_executed", 1),
                                  ("UNIT-012", "results", ["retain_standard_issue"])]:
            case, request = self.by_id[key]
            self.assertIn(field, compare(case, request, dict(simulated(case, request), **{field:wrong})))
        case, request = self.by_id["GLB-003"]
        actual = simulated(case, request)
        actual["source_json"]["inserted"] = 1
        actual["diagnostics"].append({"severity": "error"})
        issues = compare(case, request, actual)
        self.assertIn("source_json/exact", issues)
        self.assertIn("error diagnostic with open gate", issues)

    def test_HAR_009_process_and_repeat(self):
        """HAR-009 実プロセスのUTF-8入出力、異常終了、版欠落、非決定性。"""
        read = "import sys,json; q=json.load(sys.stdin); print(json.dumps(dict(q,tool='test/1')))"
        run = lambda script: runner.execute_probe([sys.executable, "-c", script], {"name":"テスト"})
        self.assertEqual(run(read)["name"], "テスト")
        with self.assertRaises(subprocess.CalledProcessError):
            run("raise SystemExit(3)")
        for tool in ("None", "' '"):
            with self.assertRaisesRegex(ValueError, "version"):
                run(f"import json; print(json.dumps(dict(tool={tool})))")
        case, request = self.by_id["META-001"]
        actual = simulated(case, request)
        seq = iter([actual, dict(actual, tool="different")])
        self.assertEqual(runner.evaluate(case, request, lambda _:next(seq))["status"], "FAIL")

    def test_HAR_010_cli_status(self):
        """HAR-010 通常入口、全件準備・未接続、観測のPASS/FAIL/ERRORを確認する。"""
        rev = ["--revision", "fixture"]
        status, output = self.cli([*rev, "--prepare"])
        self.assertEqual((status, output[-1]), (0, {"counts":{"PREPARED":138}}))
        status, output = self.cli(rev)
        self.assertEqual((status, output[-1]), (2, {"counts":{"NOT_RUN":138}}))
        self.assertEqual(self.cli([*rev, "--probe"])[0], 2)
        case, request = self.by_id["META-001"]
        actual = simulated(case, request)
        with patch.object(runner, "catalog", return_value=[(case, request)]):
            for status, record in [(0, actual), (1, dict(actual, glb_inspections=1)), (2, {})]:
                script = "import json; print(json.dumps(" + repr(record) + "))"
                code, output = self.cli([*rev, "--probe", sys.executable, "-c", script])
                self.assertEqual(code, status)
                self.assertEqual(output[1]["id"], case["id"])
        with patch.object(subprocess, "check_output", return_value="test-sha\n"), \
             patch.object(sys, "argv", ["runner", "--prepare"]), redirect_stdout(io.StringIO()), \
             self.assertRaises(SystemExit) as called:
            runpy.run_path(str(Path(runner.__file__)), run_name="__main__")
        self.assertEqual(called.exception.code, 0)
