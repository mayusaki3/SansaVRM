"""P1B-02-04-B1: 既存の契約を改変せず、接続済み段階だけを検証する。"""
import json
import sys
from collections import Counter

from p1b02_contract import contract, contains
from p1b02_runner import ROOT, catalog, evaluate, execute_probe, fingerprint


def main(command):
    """全契約のうち早期拒否30件を評価し、他は全契約未実施として扱う。"""
    counts = Counter()
    partial_counts = Counter()
    for case, request in catalog(ROOT):
        expected = case["expected"]
        if expected.get("stage") in {"container", "json"}:
            result = evaluate(case, request, lambda req: execute_probe(command, req))
        elif request["operation"] == "inspect":
            # 構造取得・Schema・原本不変・ゲート閉鎖のみ。全契約の合格にはしない。
            observed = execute_probe(command, request)
            repeat = execute_probe(command, request)
            facts, diagnostics, _ = contract(case, request)
            subset = {key: facts[key] for key in ("parsed", "source_json", "source_sha256",
                                                 "chunks", "input_after_sha256") if key in facts}
            subset.update(gate=False, full_model_status="BLOCKED", full_model_returned=False,
                          external_reads=0)
            differences = [key for key, value in subset.items()
                           if not contains(observed.get(key), value)]
            if observed != repeat:
                differences.append("repeated observation differs")
            if observed["source_json"] != facts.get("source_json"):
                differences.append("source_json/exact")
            for name in ("container", "json"):
                if observed["stages"][name] != "PASS":
                    differences.append(name)
            if "svrm_schema" in facts["stages"]:
                if observed["stages"]["svrm_schema"] != facts["stages"]["svrm_schema"]:
                    differences.append("svrm_schema")
            for wanted in diagnostics:
                if wanted.get("stage") == "svrm_schema" and not any(
                        contains(item, wanted) and item.get("schema_path", "").startswith("/")
                        for item in observed["diagnostics"]):
                    differences.append(str(wanted))
            partial = "FAIL" if differences else "PASS"
            partial_counts[partial] += 1
            result = {"status": "NOT_RUN", "partial": partial,
                      "differences": differences, "observed": observed}
        else:
            result = {"status": "NOT_RUN", "reason": "operation not connected"}
        counts[result["status"]] += 1
        print(json.dumps({"id": case["id"], "input_sha256": fingerprint(request), **result}))
    print(json.dumps({"counts": counts, "partial_counts": partial_counts}))
    return int(bool(counts["FAIL"] or partial_counts["FAIL"]))


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
