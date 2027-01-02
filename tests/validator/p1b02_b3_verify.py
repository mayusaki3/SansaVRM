"""P1B-02-04-B3: GLB118契約を実製品で照合し、残りの操作をNOT_RUNとして区別。"""
import json
import sys
from collections import Counter

from p1b02_runner import ROOT, catalog, evaluate, execute_probe, fingerprint


def main(command):
    """接続済みの全inspectケースを同一の正本契約で二度照合する。"""
    counts = Counter()
    for case, request in catalog(ROOT):
        if request["operation"] == "inspect":
            result = evaluate(case, request, lambda req: execute_probe(command, req))
        else:
            result = {"status": "NOT_RUN", "reason": "metadata or private unit operation not connected"}
        counts[result["status"]] += 1
        print(json.dumps({"id": case["id"], "input_sha256": fingerprint(request), **result}))
    print(json.dumps({"counts": counts}, sort_keys=True))
    # 全138件完了ではない。接続範囲の不一致・欠落を失敗とする。
    return int(counts["PASS"] != 118 or counts["FAIL"] != 0 or counts["NOT_RUN"] != 20)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
