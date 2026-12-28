"""Numbered integration checks for the two Demo1 example assets.

Run from any directory with Python 3.12 and requirements-phase1a.txt installed:
    python tests/validator/test_demo1_svrm.py

This is an example-specific file checker, not a general GLB/glTF or product
SansaVRM Validator. It leaves the source files unchanged.
"""

import json
import math
from pathlib import Path
import struct

from jsonschema import Draft202012Validator
from referencing import Registry, Resource

ROOT = Path(__file__).resolve().parents[2]
CONTENT = ROOT / "examples" / "sansaxr" / "demo1"
DIMENSIONS = {"floor": (10.0, 0.1, 10.0), "cube": (0.5, 0.5, 0.5)}
PREFIX = "model/mayusaki3/sansavrm/examples/sansaxr/demo1/"
REQUIRED = {
    "SansaVRM_model", "SansaVRM_modules", "SansaVRM_slots", "SansaVRM_geometry"
}
USED = REQUIRED | {"SansaVRM_rights"}
EPSILON = 1e-6


class Rejected(Exception):
    """Expected rejection of invalid example data, with a test-local stage."""

    def __init__(self, stage, detail):
        super().__init__(f"{stage}: {detail}")
        self.stage = stage


def require(condition, stage, detail):
    """Fail at a named check stage; do not accept arbitrary exceptions."""
    if not condition:
        raise Rejected(stage, detail)


def parse_glb(data):
    """Return the JSON object and BIN bytes of the two-chunk example profile."""
    require(len(data) >= 12, "length", "missing header")
    magic, version, size = struct.unpack_from("<4sII", data)
    require(magic == b"glTF", "magic", "invalid magic")
    require(version == 2, "version", "version must be 2")
    require(size == len(data), "length", "header length differs from actual length")
    chunks = []
    offset = 12
    while offset < len(data):
        require(offset + 8 <= len(data), "chunk_length", "truncated chunk header")
        length, kind = struct.unpack_from("<I4s", data, offset)
        offset += 8
        require(length % 4 == 0 and offset + length <= len(data),
                "chunk_length", "unaligned or truncated chunk")
        chunks.append((kind, data[offset:offset + length]))
        offset += length
    require(len(chunks) == 2 and chunks[0][0] == b"JSON",
            "json_chunk", "expected JSON first and exactly two chunks")
    require(chunks[1][0] == b"BIN\0", "bin_chunk", "expected BIN second")
    try:
        obj = json.loads(chunks[0][1].decode("utf-8"))
    except (UnicodeError, json.JSONDecodeError) as error:
        raise Rejected("json_decode", str(error)) from error
    require(isinstance(obj, dict), "json_decode", "root must be an object")
    return obj, chunks[1][1]


def schema_validator():
    """Resolve all current local schema references without network access."""
    schemas = [json.loads(path.read_text(encoding="utf-8"))
               for path in sorted((ROOT / "schemas").glob("*.schema.json"))]
    registry = Registry().with_resources(
        (schema["$id"], Resource.from_contents(schema)) for schema in schemas
    )
    root = next(schema for schema in schemas
                if schema["$id"].endswith("/root.schema.json"))
    return Draft202012Validator(root, registry=registry)


def validate_binary(obj, binary):
    """Check external dependencies, buffer/accessor bounds, and decode attributes.

    Only the tightly packed float VEC3 and ushort SCALAR example profile is
    supported. Return decoded position, normal and index arrays.
    """
    buffers = obj["buffers"]
    require(not any("uri" in x for x in buffers + obj.get("images", [])),
            "external_reference", "a URI is not part of these self-contained samples")
    require(len(buffers) == 1 and buffers[0]["byteLength"] == len(binary),
            "buffer_range", "BIN length must equal buffer length")
    views = obj["bufferViews"]
    accessors = obj["accessors"]
    primitive = obj["meshes"][0]["primitives"][0]
    for index in [*primitive["attributes"].values(), primitive["indices"]]:
        require(isinstance(index, int) and 0 <= index < len(accessors),
                "accessor_index", "primitive accessor reference out of range")
    for view in views:
        start = view.get("byteOffset", 0)
        length = view["byteLength"]
        require(view["buffer"] == 0 and start >= 0 and length > 0
                and start % 4 == 0 and start + length <= len(binary),
                "buffer_view_range", "bufferView exceeds the BIN")
        require("byteStride" not in view, "profile", "interleaved data not expected")
    decoded = []
    for accessor in accessors:
        view_index = accessor["bufferView"]
        require(isinstance(view_index, int) and 0 <= view_index < len(views),
                "buffer_view_index", "accessor bufferView out of range")
        view = views[view_index]
        type_pair = accessor["componentType"], accessor["type"]
        formats = {(5126, "VEC3"): ("<3f", 4), (5123, "SCALAR"): ("<H", 2)}
        require(type_pair in formats, "profile", "unexpected accessor type")
        fmt, alignment = formats[type_pair]
        size = struct.calcsize(fmt)
        start = accessor.get("byteOffset", 0)
        count = accessor["count"]
        base = view.get("byteOffset", 0) + start
        require(start >= 0 and count > 0 and start % alignment == 0
                and base % alignment == 0
                and start + count * size <= view["byteLength"],
                "accessor_range", "accessor elements exceed their bufferView")
        decoded.append([struct.unpack_from(fmt, binary, base + i * size)
                        for i in range(count)])
    require(len(views) == 3 and len(accessors) == 3 and len(binary) == 648,
            "profile", "unexpected count or BIN size")
    require([(v.get("byteOffset", 0), v["byteLength"], v.get("target"))
             for v in views] == [(0, 288, 34962), (288, 288, 34962), (576, 72, 34963)],
            "profile", "unexpected bufferView layout")
    require([a["bufferView"] for a in accessors] == [0, 1, 2]
            and [(a["componentType"], a["type"], a["count"]) for a in accessors]
            == [(5126, "VEC3", 24), (5126, "VEC3", 24), (5123, "SCALAR", 36)],
            "profile", "unexpected accessor layout")
    require(primitive["attributes"] == {"POSITION": 0, "NORMAL": 1}
            and primitive["indices"] == 2 and primitive.get("mode", 4) == 4,
            "profile", "unexpected triangle primitive layout")
    positions, normals, raw_indices = decoded
    indices = [value[0] for value in raw_indices]
    require(all(0 <= index < len(positions) for index in indices),
            "index_range", "triangle index exceeds vertex array")
    return positions, normals, indices


def validate_metadata(obj, name, validator):
    """Verify the schema and the exact expected sample-level references."""
    errors = list(validator.iter_errors(obj))
    require(not errors, "schema", "; ".join(error.message for error in errors))
    exts = obj["extensions"]
    require(set(exts) == USED and set(obj["extensionsUsed"]) == USED
            and set(obj["extensionsRequired"]) == REQUIRED,
            "metadata", "extension lists do not match the design")
    model, modules, slots, geometry, rights = (
        exts["SansaVRM_model"], exts["SansaVRM_modules"], exts["SansaVRM_slots"],
        exts["SansaVRM_geometry"], exts["SansaVRM_rights"]
    )
    model_id = PREFIX + name
    module_id = "module/" + name
    rights_id = "rights/" + name
    require(model["model_id"] == model_id and model["format_version"] == "1.0"
            and model["modules"] == [module_id]
            and model["nodes"] == [{"node_id": "node/" + name, "node_index": 0,
                                    "owner_module_id": module_id}]
            and model["rights_ref"] == rights_id and not model.get("slots")
            and not model.get("connections"),
            "metadata", "Model/Node references do not match the design")
    require(modules == {"modules": [{"module_id": module_id, "type": "WorldObject"}]}
            and slots == {"slots": []}, "metadata", "unexpected module or slot")
    require(geometry == {"geometry_id": "geometry/" + name, "mesh_list": [{
        "mesh_id": "mesh/" + name, "mesh_index": 0, "primitive_list": [{
            "primitive_id": "primitive/" + name, "primitive_index": 0,
            "usage": "visual"}]}]}, "metadata", "incorrect geometry mapping")
    require(len(rights["rights"]) == 1, "metadata", "expected one Rights entry")
    entry = rights["rights"][0]
    normalized = entry["normalized"]
    require(entry["rights_id"] == rights_id and entry["owner_id"] == model_id
            and normalized["authors"] == ["TEST DATA"]
            and normalized["license_name"] == "TEST ONLY - NOT A LICENSE"
            and normalized["additional_notes"] ==
            "SYNTHETIC TEST DATA; NOT ACTUAL RIGHTS OR PERMISSION."
            and all(value is False for value in normalized.values()
                    if isinstance(value, bool))
            and entry["source_raw"] == {"format_type": "custom", "raw": {"test_only": True}},
            "metadata", "Rights must be clearly marked synthetic test data")
    require(obj["scene"] == 0 and len(obj["scenes"]) == 1
            and obj["scenes"][0]["nodes"] == [0]
            and obj["nodes"] == [{"name": name.capitalize(), "mesh": 0}]
            and len(obj["meshes"]) == 1 and len(obj["meshes"][0]["primitives"]) == 1,
            "metadata", "expected one untransformed object in the default scene")
    require(not any(key in obj for key in (
        "materials", "textures", "images", "samplers", "cameras", "animations", "skins"
    )) and "material" not in obj["meshes"][0]["primitives"][0],
            "metadata", "unexpected material, external scene data, or animation")


def near(actual, expected):
    """Tolerance for these example dimensions and normals, not a format rule."""
    return math.isclose(actual, expected, rel_tol=0.0, abs_tol=EPSILON)


def cross(a, b):
    """Cross product of two 3D vectors for the triangle orientation test."""
    return (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0])


def validate_geometry(obj, name, positions, normals, indices):
    """Check actual decoded box shape, outward normals, winding and coverage."""
    size = DIMENSIONS[name]
    half = [value / 2.0 for value in size]
    require(all(math.isfinite(value) for vertex in positions + normals
                for value in vertex), "geometry", "non-finite vertex component")
    for axis in range(3):
        low = min(vertex[axis] for vertex in positions)
        high = max(vertex[axis] for vertex in positions)
        accessor = obj["accessors"][0]
        require(near(low, -half[axis]) and near(high, half[axis])
                and near(high - low, size[axis])
                and near(accessor["min"][axis], low)
                and near(accessor["max"][axis], high),
                "geometry", "actual bounds or accessor bounds differ")
    face_vertices = {}
    for axis in range(3):
        for sign in (-1, 1):
            normal = tuple(float(sign if i == axis else 0) for i in range(3))
            vertex_ids = {i for i, n in enumerate(normals) if n == normal}
            require(len(vertex_ids) == 4, "geometry", "each face needs four vertices")
            others = [i for i in range(3) if i != axis]
            corners = set()
            for i in vertex_ids:
                point = positions[i]
                require(near(point[axis], sign * half[axis])
                        and all(near(abs(point[j]), half[j]) for j in others),
                        "geometry", "face point does not match a box corner")
                corners.add(tuple(point[j] > 0 for j in others))
            require(len(corners) == 4, "geometry", "duplicate face corners")
            face_vertices[(axis, sign)] = vertex_ids
    for (axis, sign), vertex_ids in face_vertices.items():
        triangles = [indices[i:i + 3] for i in range(0, len(indices), 3)
                     if set(indices[i:i + 3]) <= vertex_ids]
        require(len(triangles) == 2 and set(triangles[0]) | set(triangles[1]) == vertex_ids,
                "geometry", "face must contain exactly two covering triangles")
        shared = set(triangles[0]) & set(triangles[1])
        require(len(shared) == 2, "geometry", "triangles must share a diagonal")
        a, b = [positions[i] for i in shared]
        require(all(not near(a[j], b[j]) for j in range(3) if j != axis),
                "geometry", "shared edge is not the face diagonal")
        for tri in triangles:
            a, b, c = [positions[i] for i in tri]
            n = cross(tuple(b[i] - a[i] for i in range(3)),
                      tuple(c[i] - a[i] for i in range(3)))
            require(n[axis] * sign > 0
                    and all(near(n[j], 0) for j in range(3) if j != axis),
                    "geometry", "triangle winding must face outward")


def check(data, name, validator):
    """Run all targeted checks on a supplied in-memory GLB."""
    obj, binary = parse_glb(data)
    positions, normals, indices = validate_binary(obj, binary)
    validate_metadata(obj, name, validator)
    validate_geometry(obj, name, positions, normals, indices)


def patch_header(data, offset, value):
    """Return a byte-for-byte copy with only one header/chunk field changed."""
    return data[:offset] + value + data[offset + len(value):]


def mutate_json(data, update):
    """Edit JSON only and repack valid container lengths for a targeted failure."""
    obj, binary = parse_glb(data)
    update(obj)
    raw = json.dumps(obj, separators=(",", ":"), ensure_ascii=False).encode("utf-8")
    raw += b" " * (-len(raw) % 4)
    chunks = (struct.pack("<I4s", len(raw), b"JSON") + raw
              + struct.pack("<I4s", len(binary), b"BIN\0") + binary)
    return struct.pack("<4sII", b"glTF", 2, 12 + len(chunks)) + chunks


def case_inputs(data):
    """Create the numbered positive and negative inputs from the same baseline."""
    yield "001", data, None
    yield "002", patch_header(data, 0, b"FAIL"), "magic"
    yield "003", patch_header(data, 4, struct.pack("<I", 3)), "version"
    yield "004", patch_header(data, 8, struct.pack("<I", len(data) + 4)), "length"
    yield "005-01", patch_header(data, 16, b"FAIL"), "json_chunk"
    yield "005-02", patch_header(data, 12, struct.pack(
        "<I", struct.unpack_from("<I", data, 12)[0] - 1)), "chunk_length"
    yield "005-03", patch_header(data, 20, b"~"), "json_decode"
    cases = [
        ("006-01", lambda obj: obj["buffers"][0].update(uri="external.bin"),
         "external_reference"),
        ("006-02", lambda obj: obj.update(images=[{"uri": "external.png"}]),
         "external_reference"),
        ("007-01", lambda obj: obj["meshes"][0]["primitives"][0]["attributes"].update(
            POSITION=len(obj["accessors"])), "accessor_index"),
        ("007-02", lambda obj: obj["accessors"][0].update(
            bufferView=len(obj["bufferViews"])), "buffer_view_index"),
        ("007-03", lambda obj: obj["bufferViews"][0].update(
            byteLength=obj["buffers"][0]["byteLength"] + 4), "buffer_view_range"),
        ("007-04", lambda obj: obj["accessors"][0].update(count=25), "accessor_range"),
    ]
    for case_id, update, stage in cases:
        yield case_id, mutate_json(data, update), stage


def main():
    """Execute the 26 integration cases and report failure/skip separately."""
    validator = schema_validator()
    passed = failed = 0
    for name in DIMENSIONS:
        data = (CONTENT / f"{name}.svrm").read_bytes()
        for case_id, sample, expected in case_inputs(data):
            test_id = f"SVRM-FILE-{case_id}-{name[0].upper()}"
            try:
                check(sample, name, validator)
                actual = None
            except Rejected as error:
                actual = error.stage
                if expected != actual:
                    print(f"  {error}")
            except Exception as error:  # unexpected exceptions cannot pass
                actual = f"unexpected {type(error).__name__}: {error}"
            okay = actual == expected
            print(f"{test_id}: {'PASS' if okay else 'FAIL'} "
                  f"(expected={expected}, actual={actual})")
            passed += okay
            failed += not okay
    print(f"SVRM-FILE-008: NOT RUN (requires SansaXR Godot/O3DE demo integration)")
    print(f"PASS={passed} FAIL={failed}")
    return 1 if failed else 0


if __name__ == "__main__":
    raise SystemExit(main())
