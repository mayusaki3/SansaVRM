"""番号付き B5 対照ランナー単体試験。製品Schema判定とは独立。"""

import contextlib
import io
import json
from pathlib import Path
import runpy
from types import SimpleNamespace
import unittest
from unittest.mock import patch

from jsonschema import Draft202012Validator
import p1b02_schema_differential as differential
from p1b02_schema_differential import compare_case, normalize, validate_response
from phase1a_runner import Result, load_cases, load_schemas

ROOT = Path(__file__).resolve().parents[2]


class DifferentialTests(unittest.TestCase):
    """観測値の照合・入力異常の検出。"""

    def test_p1b02_b5_har_001_expected_diagnostics(self):
        """P1B02-B5-HAR-001: 期待する合否・位置・keyword・欠落名を検査。"""
        expected = {"valid": False, "path": "/a", "keyword": "required", "missing": "name"}
        correct = {"valid": False, "diagnostics": [{"path": "/a", "keyword": "required",
                                                       "missing": "name"}], "input_unchanged": True}
        self.assertEqual(compare_case(expected, correct, correct), ([], set(), set()))
        for diff in (
            {"valid": True, "diagnostics": [], "input_unchanged": True},
            {"valid": False, "diagnostics": [{"path": "/b", "keyword": "required", "missing": "name"}],
             "input_unchanged": True},
            {"valid": False, "diagnostics": [{"path": "/a", "keyword": "type"}], "input_unchanged": True},
            {"valid": False, "diagnostics": [{"path": "/a", "keyword": "required", "missing": "other"}],
             "input_unchanged": True},
        ):
            self.assertTrue(compare_case(expected, correct, diff)[0])

    def test_p1b02_b5_har_002_diagnostic_set(self):
        """P1B02-B5-HAR-002: 順序・重複は差分とせず、異なる診断を区別する。"""
        a = {"path": "/a", "keyword": "type"}
        b = {"path": "/b", "keyword": "minLength"}
        self.assertEqual(normalize([a,b,a]), normalize([b,a]))
        expected = {"valid": False, **a}
        left = {"valid": False, "diagnostics": [a,b], "input_unchanged": True}
        right = {"valid": False, "diagnostics": [a], "input_unchanged": True}
        self.assertEqual(compare_case(expected,left,right), ([], {("/b","minLength",None)}, set()))

    def test_p1b02_b5_har_003_response_validation(self):
        """P1B02-B5-HAR-003: 件数・meta・取得要求・形式不整合は実行失敗にする。"""
        valid = {"valid": True, "diagnostics": [], "input_unchanged": True}
        response = {"meta": ["a"], "meta_checks_passed": 1, "denied_retrieval_attempts": 0,
                    "observations": [valid]}
        validate_response(response, {"a"}, 1)
        for change in (
            {"meta": ["a","a"]}, {"meta_checks_passed": 0}, {"denied_retrieval_attempts": 1},
            {"observations": []}, {"observations": [{**valid,"valid": "true"}]},
            {"observations": [{**valid,"input_unchanged": False}]},
            {"observations": [{**valid,"valid": False}]},
            {"observations": [{**valid,"diagnostics": [None]}]},
        ):
            with self.assertRaises(ValueError):
                validate_response({**response,**change},{"a"},1)


# B6 追加単体: Python自身の判定を実行し、プロセス境界のみ制御する。
class CoverageTests(unittest.TestCase):
    """P1B-02 B6 の追加分岐・CLI制御テスト。"""

    def test_p1b02_b6_har_001_diagnostic_forms(self):
        """複合子診断と必須名を実ライブラリから取得し、不正観測を拒否。"""
        validator = Draft202012Validator({"anyOf":[
            {"type":"object","required":["present","missing"]},
            {"type":"array"},
        ]})
        result = normalize(differential.python_diagnostics(
            validator.iter_errors({"present":1})))
        self.assertEqual(result, {("","anyOf",None),("","required","missing"),("","type",None)})
        self.assertEqual(compare_case({"valid":True},
            {"valid":True,"diagnostics":[],"input_unchanged":True},
            {"valid":True,"diagnostics":[],"input_unchanged":True}), ([],set(),set()))
        for invalid in (None, [{"path":False,"keyword":"type"}],
                        [{"path":"","keyword":"type","missing":"x"}],
                        [{"path":"","keyword":"required","missing":1}]):
            with self.assertRaises(ValueError):
                normalize(invalid)
        with self.assertRaises(ValueError):
            validate_response([],set(),0)

    def test_p1b02_b6_har_002_execute_pass_and_fail(self):
        """実Pythonで正常・異常を評価し、プローブ出力の一致/不一致を確認する。"""
        cases = load_cases(ROOT)
        cases = [cases[0],cases[3]]
        ids = [case["id"] for case in cases]
        names = list(differential.SCHEMA_FILES)
        valid = {"valid":True,"diagnostics":[],"input_unchanged":True}
        invalid = {"valid":False,"diagnostics":[{"path":"","keyword":"required","missing":"asset"}],
                   "input_unchanged":True}
        result = {"meta":names,"meta_checks_passed":len(names),"denied_retrieval_attempts":0}
        for observations, expected, original_fail in (
            ([valid,invalid],0,False), ([valid,valid],1,False), ([valid,invalid],1,True),
        ):
            with self.subTest(expected=expected, original_fail=original_fail):
                response = {**result,"observations":observations}
                stdout = io.StringIO()
                real_evaluate = differential.evaluate_case

                def original(root,case,registry,meta):
                    if original_fail and case["id"] == ids[0]:
                        return Result(case["id"],"FAIL","synthetic original mismatch")
                    return real_evaluate(root,case,registry,meta)

                with patch.object(differential,"load_cases",return_value=cases), \
                     patch.object(differential,"CASE_IDS",ids), \
                     patch.object(differential,"evaluate_case",side_effect=original), \
                     patch.object(differential.subprocess,"check_output",return_value="test-revision\n"), \
                     patch.object(differential.subprocess,"run",return_value=SimpleNamespace(stdout=json.dumps(response))) as run, \
                     contextlib.redirect_stdout(stdout):
                    self.assertEqual(differential.execute(ROOT,["mock-probe"]),expected)
                request = json.loads(run.call_args.kwargs["input"])
                self.assertEqual(len(request["cases"]),2)
                self.assertTrue(all(set(case)=={"schema","document"} for case in request["cases"]))
                report = [json.loads(line) for line in stdout.getvalue().splitlines()]
                self.assertEqual(report[-1]["counts"].get("FAIL",0),expected)
                self.assertEqual(report[-1]["counts"].get("PASS",0),2-expected)

    def test_p1b02_b6_har_003_execute_validation_errors(self):
        """登録・元ランナー・fixture境界・応答形式の不整合を拒否。"""
        case = load_cases(ROOT)[0]
        registry, meta = load_schemas(ROOT)
        for name, schema_state in (
            ("missing", {}), ("error", {**meta,next(iter(meta)):Result("bad","ERROR")}),
        ):
            with self.subTest(name=name), patch.object(differential,"load_cases",return_value=[case]), \
                 patch.object(differential,"load_schemas",return_value=(registry,schema_state)), \
                 self.assertRaisesRegex(ValueError,"registration failed"):
                differential.execute(ROOT,["mock-probe"])
        with patch.object(differential,"load_cases",return_value=[case]), \
             patch.object(differential,"evaluate_case",return_value=Result(case["id"],"ERROR","test")), \
             self.assertRaisesRegex(ValueError,"original runner error"):
            differential.execute(ROOT,["mock-probe"])
        with patch.object(differential,"load_cases",return_value=[{**case,"fixture":"Cargo.lock"}]), \
             patch.object(differential,"evaluate_case",return_value=Result(case["id"],"PASS")), \
             self.assertRaisesRegex(ValueError,"outside"):
            differential.execute(ROOT,["mock-probe"])

    def test_p1b02_b6_har_004_cli(self):
        """CLIが結果を返し、例外・空引数をERRORとして終了する。"""
        with patch.object(differential.sys,"argv",["runner","--probe","mock-probe"]), \
             patch.object(differential,"execute",return_value=0) as execute:
            self.assertEqual(differential.main(),0)
            self.assertEqual(execute.call_args.args[1],["mock-probe"])
        stdout = io.StringIO()
        with patch.object(differential.sys,"argv",["runner","--probe","mock-probe"]), \
             patch.object(differential,"execute",side_effect=OSError("launch failed")), \
             contextlib.redirect_stdout(stdout):
            self.assertEqual(differential.main(),2)
        self.assertEqual(json.loads(stdout.getvalue())["status"],"ERROR")
        with patch.object(differential.sys,"argv",["runner","--probe"]), \
             contextlib.redirect_stdout(io.StringIO()), self.assertRaises(SystemExit) as error:
            runpy.run_path(str(Path(differential.__file__)),run_name="__main__")
        self.assertEqual(error.exception.code,2)
