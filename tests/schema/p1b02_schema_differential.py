"""P1B-02 B5: 固定SchemaのPython/Rust独立対照。期待・入力ファイルは不変。

一度生成したJSONを両検証器へ供給する。標準出力は再現可能なJSON Lines。
不一致は終了1、実行不能は終了2とする。
"""
from __future__ import annotations

import argparse
from collections import Counter
import hashlib
from importlib.metadata import version
import json
from pathlib import Path
import platform
import subprocess
import sys
import tomllib

from jsonschema import Draft202012Validator
from phase1a_runner import (
    CASE_IDS, FIXTURE_DIR, SCHEMA_BASE, SCHEMA_FILES, apply_changes, evaluate_case,
    load_cases, load_schemas, pointer_text, read_json,
)


def normalize(diagnostics: list[dict]) -> set[tuple]:
    """実診断を位置・keyword・欠落名の集合に変換し、観測形式異常は拒否する。"""
    if not isinstance(diagnostics, list):
        raise ValueError("diagnostics must be an array")
    result = set()
    for item in diagnostics:
        if not isinstance(item, dict) or not isinstance(item.get("path"), str) or not isinstance(item.get("keyword"), str):
            raise ValueError("invalid diagnostic")
        missing = item.get("missing")
        if missing is not None and (not isinstance(missing, str) or item["keyword"] != "required"):
            raise ValueError("invalid missing property")
        result.add((item["path"], item["keyword"], missing))
    return result


def python_diagnostics(errors) -> list[dict]:
    """実Python診断を平坦化する。requiredは実instanceとrequired集合から欠落名を求める。"""
    result = []
    for error in errors:
        item = {"path": pointer_text(error.absolute_path), "keyword": error.validator}
        if error.validator == "required":
            for name in error.validator_value:
                if name not in error.instance:
                    result.append({**item, "missing": name})
        else:
            result.append(item)
        result.extend(python_diagnostics(error.context))
    return result


def validate_observation(observation: dict) -> set[tuple]:
    """観測が型・原本保持・判定と診断の整合条件を満たすか確認する。"""
    if not isinstance(observation, dict) or type(observation.get("valid")) is not bool:
        raise ValueError("invalid observed validity")
    if observation.get("input_unchanged") is not True:
        raise ValueError("input mutation or missing evidence")
    diagnostics = normalize(observation.get("diagnostics"))
    if observation["valid"] != (not diagnostics):
        raise ValueError("validity/diagnostic inconsistency")
    return diagnostics


def compare_case(expected: dict, python: dict, rust: dict) -> tuple[list, set, set]:
    """合否・既存診断条件を独立に評価し、両診断集合の非共通要素を返す。"""
    differences = []
    left, right = validate_observation(python), validate_observation(rust)
    for name, observation, diagnostics in (("python", python, left), ("rust", rust, right)):
        if observation["valid"] != expected["valid"]:
            differences.append(f"{name}:valid")
        if not expected["valid"] and not any(
            path == expected["path"] and keyword == expected["keyword"]
            and (expected.get("missing") is None or missing == expected["missing"])
            for path, keyword, missing in diagnostics
        ):
            differences.append(f"{name}:expected_diagnostic")
    if python["valid"] != rust["valid"]:
        differences.append("validity_difference")
    return differences, left - right, right - left


def validate_response(response: dict, names: set[str], count: int) -> None:
    """Rust側の実登録名・計数と結果の件数・形式を確認する。"""
    if not isinstance(response, dict):
        raise ValueError("invalid response")
    meta = response.get("meta")
    if not isinstance(meta, list) or sorted(meta) != sorted(names):
        raise ValueError("schema inventory mismatch")
    if type(response.get("meta_checks_passed")) is not int or response["meta_checks_passed"] != len(names):
        raise ValueError("meta check count mismatch")
    if type(response.get("denied_retrieval_attempts")) is not int or response["denied_retrieval_attempts"] != 0:
        raise ValueError("unexpected retrieval attempt")
    observations = response.get("observations")
    if not isinstance(observations, list) or len(observations) != count:
        raise ValueError("observation count mismatch")
    for observation in observations:
        validate_observation(observation)


def canonical(value) -> str:
    """入力・観測の識別に安定JSON表現を使用する。"""
    return json.dumps(value, sort_keys=True, ensure_ascii=False, allow_nan=False, separators=(",",":"))


def emit(value) -> None:
    """行単位の機械可読な結果を出力。"""
    print(canonical(value))


def execute(root: Path, probe: list[str]) -> int:
    """正本を読み、PythonとRustの実測・既存期待・診断集合を照合する。"""
    cases = load_cases(root)
    registry, meta = load_schemas(root)
    revision = subprocess.check_output(["git","-C",str(root),"rev-parse","HEAD"], text=True).strip()
    if set(meta) != set(SCHEMA_FILES) or any(result.status != "PASS" for result in meta.values()):
        raise ValueError("Python schema registration failed")
    prepared = []
    python_results = []
    validators = {}
    original_results = []
    for case in cases:
        original = evaluate_case(root, case, registry, meta)
        if original.status == "ERROR":
            raise ValueError(f"Python original runner error: {case['id']}: {original.detail}")
        original_results.append(original)
        fixture = (root / case["fixture"]).resolve()
        if not fixture.is_relative_to((root/FIXTURE_DIR).resolve()):
            raise ValueError("fixture outside expected directory")
        document = apply_changes(read_json(fixture), case["changes"])
        target = case["schema"]
        if target not in validators:
            registry.resolver().lookup(SCHEMA_BASE+target)
            validators[target] = Draft202012Validator({"$ref":SCHEMA_BASE+target},registry=registry)
        validator = validators[target]
        before = canonical(document)
        errors = list(validator.iter_errors(document))
        python_results.append({"valid":validator.is_valid(document),
                               "diagnostics":python_diagnostics(errors),
                               "input_unchanged":canonical(document)==before})
        prepared.append({"schema":target,"document":document})
    response = json.loads(subprocess.run(probe,input=canonical({"cases":prepared}),encoding="utf-8",
                                        capture_output=True,check=True,timeout=120).stdout)
    validate_response(response,set(SCHEMA_FILES),len(CASE_IDS))
    # テスト番号・期待はRustプロセスへのリクエストには含めない。
    with (root/"Cargo.lock").open("rb") as lock:
        rust_schema_versions = [
            item["version"] for item in tomllib.load(lock)["package"] if item["name"]=="jsonschema"
        ]
    emit({"revision":revision,"platform":platform.platform(),"python":platform.python_version(),
          "python_jsonschema":version("jsonschema"),"python_referencing":version("referencing"),
          "rust_jsonschema_lock":rust_schema_versions,"cases":len(cases)})
    for name,result in meta.items():
        emit({"id":result.id,"schema":name,"python":result.status,"rust":"PASS",
              "input_sha256":hashlib.sha256((root/"schemas"/name).read_bytes()).hexdigest(),"status":"PASS"})
    counts = Counter()
    for case,request,left,right,original in zip(cases,prepared,python_results,response["observations"],original_results,strict=True):
        differences, only_python, only_rust = compare_case(case["expected"],left,right)
        if original.status != "PASS":
            differences.append(f"python:original_runner:{original.detail}")
        status = "FAIL" if differences else "PASS"
        counts[status] += 1
        counts["DIAGNOSTIC_SET_DIFFERENCE"] += bool(only_python or only_rust)
        counts["VALIDITY_DIFFERENCE"] += left["valid"] != right["valid"]
        counts["VALID" if right["valid"] else "INVALID"] += 1
        emit({"id":case["id"],"schema":request["schema"],"status":status,
              "input_sha256":hashlib.sha256(canonical(request).encode("utf-8")).hexdigest(),
              "expected":case["expected"],"python_valid":left["valid"],"rust_valid":right["valid"],
              "differences":differences,
              "only_python":sorted(only_python,key=repr),"only_rust":sorted(only_rust,key=repr)})
    emit({"meta":len(meta),"meta_checks_passed":response["meta_checks_passed"],
          "retrieval_attempts":response["denied_retrieval_attempts"],"counts":dict(counts)})
    return int(counts["FAIL"]>0)


def main() -> int:
    """CLI: プローブ指定は必須。実行・登録・形式異常はERROR。"""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--probe",nargs=argparse.REMAINDER,required=True)
    args = parser.parse_args()
    try:
        if not args.probe:
            raise ValueError("probe command required")
        return execute(Path(__file__).resolve().parents[2],args.probe)
    except (OSError, ValueError, KeyError, TypeError, subprocess.SubprocessError) as error:
        emit({"status":"ERROR","detail":str(error),
              "stderr":getattr(error,"stderr",None)})
        return 2


if __name__ == "__main__":
    sys.exit(main())
