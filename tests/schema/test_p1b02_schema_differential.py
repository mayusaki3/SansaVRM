"""番号付き B5 対照ランナー単体試験。製品Schema判定とは独立。"""

import unittest

from p1b02_schema_differential import compare_case, normalize, validate_response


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
