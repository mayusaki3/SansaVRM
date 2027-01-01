"""P1B-02-04-B2: 既存契約の接続済み範囲を実測し、未接続を区別する。"""
import json
import sys
from collections import Counter

from p1b02_contract import contract, contains
from p1b02_runner import ROOT, catalog, evaluate, execute_probe, fingerprint


def main(command):
    """早期・標準・Schema拒否を全契約で、正常入力を前段4段階で照合する。"""
    counts = Counter()
    partial_counts = Counter()
    for case, request in catalog(ROOT):
        expected = case["expected"]
        group = case["id"].split("-")[1]
        if request["operation"] == "inspect" and expected.get("stage") in {
                "container", "json", "gltf_standard", "svrm_schema"}:
            result = evaluate(case, request, lambda req: execute_probe(command, req))
        elif request["operation"] == "inspect" and expected.get("gate") and group in {
                "GLB", "JSON", "GLTF", "LIMIT"}:
            observed = execute_probe(command, request)
            repeat = execute_probe(command, request)
            facts, _, _ = contract(case, request)
            subset = {key: facts[key] for key in (
                "parsed", "source_json", "source_sha256", "chunks", "input_after_sha256",
                "bin_bytes", "resolved_buffer_lengths", "resolved_buffer_hashes", "image_decode_coverage")
                if key in facts}
            subset.update(gate=False, preflight_status="UNSUPPORTED", full_model_status="BLOCKED",
                          full_model_returned=False, external_reads=0,
                          stages={"container": "PASS", "json": "PASS", "gltf_standard": "PASS",
                                  "svrm_schema": "PASS", "semantic/extension_manifest": "NOT_RUN",
                                  "capability": "NOT_RUN", "semantic/model": "NOT_RUN",
                                  "semantic/physics": "NOT_RUN"})
            differences = [key for key, value in subset.items()
                           if not contains(observed.get(key), value)]
            if not contains(facts["source_json"], observed.get("source_json")):
                differences.append("source_json/exact")
            if observed != repeat:
                differences.append("repeated observation differs")
            partial = "FAIL" if differences else "PASS"
            partial_counts[partial] += 1
            result = {"status": "NOT_RUN", "partial": partial,
                      "differences": differences, "observed": observed}
        else:
            result = {"status": "NOT_RUN", "reason": "remaining stage or operation not connected"}
        counts[result["status"]] += 1
        print(json.dumps({"id": case["id"], "input_sha256": fingerprint(request), **result}))
    print(json.dumps({"counts": counts, "partial_counts": partial_counts}))
    return int(bool(counts["FAIL"] or partial_counts["FAIL"]))


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
