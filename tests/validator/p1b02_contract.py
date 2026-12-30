"""P1B-02 の番号付きケースから観測条件を構成し、テストプローブの実測と照合する。"""

import base64
import hashlib
import json
import struct

STAGES = ("container", "json", "gltf_standard", "svrm_schema",
          "semantic/extension_manifest", "capability", "semantic/model", "semantic/physics")
OUTCOMES = {"PASS", "FAIL", "NOT_RUN", "UNSUPPORTED", "LIMIT_EXCEEDED", "ERROR"}


def digest(data):
    """バイト列の SHA-256 を小文字 hex で返す。"""
    return hashlib.sha256(data).hexdigest()


def parsed_facts(data):
    """コンテナとJSONが成立する固定入力から、保存対象のオフセットと原本JSONを得る。"""
    offset = 12
    chunks = []
    while offset < len(data):
        length, tag = struct.unpack_from("<I4s", data, offset)
        offset += 8
        chunks.append({"type_hex": tag.hex(), "offset": offset, "length": length,
                       "sha256": digest(data[offset:offset + length])})
        offset += length
    first = chunks[0]
    root = json.loads(data[first["offset"]:first["offset"] + first["length"]])
    return {"chunks": chunks, "source_json": root, "source_sha256": digest(data)}


def diagnostic(check):
    """入力側期待から、同一の実診断に要求するフィールドを抽出する。"""
    fields = {key: check[key] for key in ("stage", "code", "location") if key in check}
    if check["outcome"] == "FAIL":
        fields["severity"] = "error"
    return fields


def contract(case, request):
    """個別の入力・期待を観測値、必須診断、数量境界の比較条件へ展開する。"""
    short = case["id"].removeprefix("P1B02-")
    exp = case["expected"]
    op = request["operation"]
    required = []
    bounds = {}
    facts = {"external_reads": 0, "full_model_returned": False}
    if op == "metadata":
        facts.update(legacy=exp["legacy"], glb_inspections=0, schema_valid=exp["independent_schema_oracle"])
    elif short.startswith("UNIT-"):
        facts.update(outcome=exp["outcome"], scenario_status=exp["scenario_status"])
        if "code" in exp:
            required.append(diagnostic(exp))
        if op.startswith("initialize_registry"):
            facts["reader_created"] = exp["outcome"] == "PASS"
            if facts["reader_created"]:
                facts.update(meta_checks_passed=13, unresolved_refs=0)
        elif op == "report_aggregator":
            facts.update(preflight_status="INVALID", truncated=True)
            bounds["diagnostic_count"] = (2, 2)
            required.append({"code": "READ_GLTF_INDEX", "severity": "error"})
        elif op == "inject_internal_error_private_seam":
            facts.update(preflight_status="ERROR", gate=False, full_model_status="BLOCKED",
                         stages={stage: "NOT_RUN" for stage in STAGES[4:]})
        else:
            facts["results"] = case["input"]["setup"]["expected"]
    else:
        data = base64.b64decode(request["data"], validate=True)
        parsed = exp.get("parsed", True)
        stages = dict(exp.get("stage_outcomes", {}))
        stages.update(dict.fromkeys(exp.get("downstream_not_run", []), "NOT_RUN"))
        if parsed:
            stages.update(container="PASS", json="PASS")
            facts.update(parsed_facts(data))
        facts.update(preflight_status=exp["preflight_status"], full_model_status=exp["full_model_status"],
                     gate=exp["gate"], parsed=parsed, stages=stages, input_after_sha256=digest(data))
        if "independent_schema_oracle" in exp:
            stages["svrm_schema"] = "PASS" if exp["independent_schema_oracle"] else "FAIL"
        checks = list(exp.get("additional_stage_checks", []))
        if "stage" in exp:
            checks.append(exp)
        for check in checks:
            stages[check["stage"]] = check["outcome"]
            required.append(diagnostic(check))
        if short in {"GLB-001", "GLB-002", "GLB-003"}:
            facts["bin_bytes"] = 0 if short == "GLB-003" else 648
        if short in {"GLB-006", "GLB-007", "GLB-008", "GLB-009"}:
            facts["resolved_buffer_lengths"] = [facts["source_json"]["buffers"][0]["byteLength"]]
        if short == "GLTF-001":
            uri = facts["source_json"]["buffers"][0]["uri"]
            facts["resolved_buffer_hashes"] = [digest(base64.b64decode(uri.split(",")[1], validate=True))]
        if short in {"GLTF-004", "GLTF-005"}:
            facts["image_decode_coverage"] = "NOT_RUN"
        if short == "GLTF-045":
            facts["matrix_values_read"] = 0
        if short == "EXTENSION-005":
            stages["semantic/extension_manifest"] = "PASS"
            facts["legacy"] = {"valid": False, "rule": "required_extension_unsupported"}
        if short == "EXTENSION-007":
            facts["unknown_extensions_executed"] = 0
            required.append({"code": "READ_OPTIONAL_EXTENSION_PRESERVED", "severity": "info"})
        if exp["preflight_status"] == "LIMIT_EXCEEDED":
            name, ceiling = next(iter(case["limits_override"].items()))
            facts.update(limit_name=name, limit_value=ceiling)
            bounds["measured_value"] = (ceiling + 1, None)
    return facts, required, bounds


def contains(actual, expected):
    """辞書は指定フィールド、配列とスカラーは型を含めて値を照合する。"""
    if type(actual) is not type(expected):
        return False
    if isinstance(expected, dict):
        return all(key in actual and contains(actual[key], value) for key, value in expected.items())
    if isinstance(expected, list):
        return len(actual) == len(expected) and all(contains(a, e) for a, e in zip(actual, expected))
    return actual == expected


def compare(case, request, actual):
    """期待との相違箇所を返す。空リストなら全観測条件が成立。"""
    facts, required, bounds = contract(case, request)
    issues = [key for key, value in facts.items() if not contains(actual.get(key), value)]
    # 元JSONには追加・欠落・型変更も許容しない。
    if "source_json" in facts and not contains(facts["source_json"], actual.get("source_json")):
        issues.append("source_json/exact")
    diagnostics = actual["diagnostics"]
    if not isinstance(diagnostics, list):
        raise ValueError("diagnostics must be an array")
    for wanted in required:
        matches = [item for item in diagnostics if contains(item, wanted)]
        if not matches:
            issues.append(f"diagnostic {wanted}")
        elif wanted.get("code") == "READ_SVRM_SCHEMA" and not any(
                isinstance(item.get("schema_path"), str) and item["schema_path"].startswith("/")
                for item in matches):
            issues.append("schema_path")
        elif case["id"] == "P1B02-GLTF-045" and not any(
                isinstance(item.get("location", {}).get("json_pointer"), str)
                and item["location"]["json_pointer"].startswith("/") for item in matches):
            issues.append("unsupported feature location")
    if request["operation"] == "inspect":
        stages = actual.get("stages", {})
        if set(stages) != set(STAGES) or not all(value in OUTCOMES for value in stages.values()):
            issues.append("stage inventory")
        # 判定の優先順位は、各段階に実際に返された最も重い結果で決まる。
        priority = (("ERROR", "ERROR"), ("FAIL", "INVALID"), ("LIMIT_EXCEEDED", "LIMIT_EXCEEDED"),
                    ("UNSUPPORTED", "UNSUPPORTED"))
        aggregate = next((status for outcome, status in priority if outcome in stages.values()),
                         "READY_FOR_SEMANTIC")
        if aggregate != actual.get("preflight_status"):
            issues.append("stage aggregate")
        if facts["gate"] and any(item["severity"] == "error" for item in diagnostics):
            issues.append("error diagnostic with open gate")
    for name, (minimum, maximum) in bounds.items():
        count = len(diagnostics) if name == "diagnostic_count" else actual.get(name)
        if type(count) is not int or count < minimum or (maximum is not None and count > maximum):
            issues.append(name)
    return issues
