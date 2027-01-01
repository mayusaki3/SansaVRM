//! GLB 2.0 の安全な境界検査。未知chunkを含む原本範囲を返す。
use super::{Chunk, SvrmReadLimits, report::*};
pub(super) type Failure = (StageOutcome, SvrmReadDiagnostic);

fn invalid(code: &'static str, offset: usize, detail: &'static str) -> Failure {
    (
        StageOutcome::Fail,
        SvrmReadDiagnostic::new(Stage::Container, code, Location::byte(offset), detail),
    )
}
fn limit(name: &'static str, cap: usize, measured: usize) -> Failure {
    (
        StageOutcome::LimitExceeded,
        SvrmReadDiagnostic::limited(Stage::Container, name, cap, measured),
    )
}

/// GLBヘッダーと各chunkの順序・長さ・4バイト境界を検査する。
pub(super) fn chunks(input: &[u8], limits: &SvrmReadLimits) -> Result<Vec<Chunk>, Failure> {
    if input.len() > limits.max_file_bytes {
        return Err(limit("max_file_bytes", limits.max_file_bytes, input.len()));
    }
    if input.len() < 12 {
        return Err(invalid("READ_GLB_LENGTH", 0, "incomplete GLB header"));
    }
    if &input[..4] != b"glTF" {
        return Err(invalid("READ_GLB_MAGIC", 0, "invalid GLB magic"));
    }
    if u32::from_le_bytes(input[4..8].try_into().expect("validated header")) != 2 {
        return Err(invalid("READ_GLB_VERSION", 4, "unsupported GLB version"));
    }
    if u32::from_le_bytes(input[8..12].try_into().expect("validated header")) as usize
        != input.len()
    {
        return Err(invalid(
            "READ_GLB_LENGTH",
            8,
            "declared and actual GLB lengths differ",
        ));
    }
    let mut offset = 12usize;
    let mut chunks = Vec::new();
    while offset < input.len() {
        let count = chunks.len() + 1;
        if count > limits.max_chunks {
            return Err(limit("max_chunks", limits.max_chunks, count));
        }
        let header_end = offset
            .checked_add(8)
            .filter(|end| *end <= input.len())
            .ok_or_else(|| invalid("READ_GLB_CHUNK_RANGE", offset, "incomplete chunk header"))?;
        let length = u32::from_le_bytes(
            input[offset..offset + 4]
                .try_into()
                .expect("validated chunk header"),
        ) as usize;
        let tag: [u8; 4] = input[offset + 4..header_end]
            .try_into()
            .expect("validated chunk header");
        let end = header_end
            .checked_add(length)
            .filter(|end| *end <= input.len() && length % 4 == 0)
            .ok_or_else(|| {
                invalid(
                    "READ_GLB_CHUNK_RANGE",
                    offset,
                    "invalid chunk length or alignment",
                )
            })?;
        let order_ok = match &tag {
            b"JSON" => chunks.is_empty(),
            b"BIN\0" => chunks.len() == 1,
            _ => !chunks.is_empty(),
        };
        if !order_ok {
            return Err(invalid(
                "READ_GLB_CHUNK_ORDER",
                offset,
                "invalid chunk order",
            ));
        }
        if &tag == b"JSON" && length > limits.max_json_bytes {
            return Err(limit("max_json_bytes", limits.max_json_bytes, length));
        }
        chunks.push(Chunk {
            tag,
            offset: header_end,
            length,
        });
        offset = end;
    }
    if chunks.is_empty() {
        return Err(invalid("READ_GLB_CHUNK_ORDER", 12, "JSON chunk missing"));
    }
    Ok(chunks)
}
