//! 自己完結GLBのバッファ・bufferView・画像資源を、原本を変更せず解決する。
use super::{Location, Stage, StageOutcome, SvrmReadDiagnostic, SvrmReadLimits};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde_json::Value;
use std::borrow::Cow;

pub(super) type Failure = (StageOutcome, SvrmReadDiagnostic);
pub(super) type Result<T> = std::result::Result<T, Failure>;

/// 検査済みバッファ内の範囲。元GLBのpaddingを含めない。
#[derive(Debug, Clone, Copy)]
pub(super) struct View {
    pub buffer: usize,
    pub offset: usize,
    pub length: usize,
}

/// 画像は復号済URIバイト列または解決済bufferViewへの参照。
#[derive(Debug)]
enum Image {
    Embedded(Vec<u8>),
    View(usize),
}

/// 解決済み資源。現段階では画像の完全デコードを行わない。
#[derive(Debug, Default)]
pub(super) struct Resources<'a> {
    pub buffers: Vec<Cow<'a, [u8]>>,
    pub views: Vec<View>,
    images: Vec<Image>,
}
impl Resources<'_> {
    /// 解決済みバッファの宣言範囲内のデータ。
    pub fn buffer(&self, index: usize) -> Option<&[u8]> {
        self.buffers.get(index).map(|data| data.as_ref())
    }

    /// 宣言範囲検査を通過したViewのバイト列。
    pub fn view(&self, index: usize) -> Option<&[u8]> {
        let view = self.views.get(index)?;
        self.buffer(view.buffer)?
            .get(view.offset..view.offset.checked_add(view.length)?)
    }

    /// 基本シグネチャ確認済みの画像バイト列。完全デコード結果ではない。
    pub fn image(&self, index: usize) -> Option<&[u8]> {
        match self.images.get(index)? {
            Image::Embedded(data) => Some(data),
            Image::View(index) => self.view(*index),
        }
    }
}

fn problem(outcome: StageOutcome, code: &'static str, path: &str, message: &str) -> Failure {
    (
        outcome,
        SvrmReadDiagnostic::new(Stage::GltfStandard, code, Location::json(path), message),
    )
}
pub(super) fn fail(code: &'static str, path: &str, message: &str) -> Failure {
    problem(StageOutcome::Fail, code, path, message)
}
pub(super) fn unsupported(path: &str, message: &str) -> Failure {
    problem(
        StageOutcome::Unsupported,
        "READ_PROFILE_UNSUPPORTED",
        path,
        message,
    )
}

/// 任意の配列は欠落のみを空配列とする。nullや異型を補完しない。
pub(super) fn array<'a>(document: &'a Value, key: &str) -> Result<&'a [Value]> {
    match document.get(key) {
        None => Ok(&[]),
        Some(value) => value
            .as_array()
            .map(Vec::as_slice)
            .ok_or_else(|| fail("READ_GLTF_STRUCTURE", &format!("/{key}"), "expected array")),
    }
}

pub(super) fn object(value: &Value, path: &str) -> Result<()> {
    if value.is_object() {
        Ok(())
    } else {
        Err(fail("READ_GLTF_STRUCTURE", path, "expected object"))
    }
}

/// 確実に表現できる非負整数だけを変換。指数・小数点表現の整数相当値は未対応。
fn integer(value: &Value, max: u64, code: &'static str, path: &str) -> Result<u64> {
    if let Some(n) = value.as_u64() {
        if n <= max {
            return Ok(n);
        }
    } else if let Some(n) = value.as_f64() {
        if n >= 0.0 && n.fract() == 0.0 && n <= max as f64 {
            return Err(unsupported(
                path,
                "integer-valued floating point representation",
            ));
        }
    }
    Err(fail(code, path, "invalid unsigned integer or range"))
}

/// 参照は元JSONの値で検査。狭い型への切り詰めは禁止。
pub(super) fn index(value: &Value, count: usize, path: &str) -> Result<usize> {
    let n = integer(value, u32::MAX as u64, "READ_GLTF_INDEX", path)?;
    let n =
        usize::try_from(n).map_err(|_| fail("READ_GLTF_INDEX", path, "index conversion failed"))?;
    if n >= count {
        return Err(fail("READ_GLTF_INDEX", path, "index out of range"));
    }
    Ok(n)
}

/// 長さとoffsetを対象のusize範囲内で取得。
pub(super) fn size(value: &Value, code: &'static str, path: &str) -> Result<usize> {
    let n = integer(value, usize::MAX as u64, code, path)?;
    usize::try_from(n).map_err(|_| fail(code, path, "size conversion failed"))
}

fn offset(value: &Value, code: &'static str, path: &str) -> Result<usize> {
    value
        .get("byteOffset")
        .map_or(Ok(0), |n| size(n, code, path))
}

/// MIMEの種類を検証し、復号前に累積予算を消費する。
fn data_uri<'a>(
    uri: &'a str,
    mime_types: &[&str],
    code: &'static str,
    path: &str,
    decoded: &mut usize,
    limits: &SvrmReadLimits,
) -> Result<(&'a str, Vec<u8>)> {
    if !uri
        .get(..5)
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case("data:"))
    {
        return Err(fail(
            "READ_EXTERNAL_RESOURCE",
            path,
            "external resources are not read",
        ));
    }
    let (header, body) = uri[5..]
        .split_once(',')
        .ok_or_else(|| fail(code, path, "missing data URI separator"))?;
    let (mime, encoding) = header
        .rsplit_once(';')
        .ok_or_else(|| unsupported(path, "non-base64 data URI representation"))?;
    if !encoding.eq_ignore_ascii_case("base64") || mime.contains(';') {
        return Err(unsupported(
            path,
            "data URI parameters or encoding not supported",
        ));
    }
    if !mime_types
        .iter()
        .any(|allowed| mime.eq_ignore_ascii_case(allowed))
    {
        return Err(unsupported(path, "data URI media type not supported"));
    }
    // percent表記は未対応。壊れたpercent escapeは入力不正。
    if body.contains('%') {
        let bytes = body.as_bytes();
        for (i, b) in bytes.iter().enumerate() {
            if *b == b'%'
                && !bytes
                    .get(i + 1..i + 3)
                    .is_some_and(|p| p.iter().all(u8::is_ascii_hexdigit))
            {
                return Err(fail(code, path, "invalid URI escape"));
            }
        }
        return Err(unsupported(path, "percent-encoded base64 not supported"));
    }
    if body.len() % 4 != 0 {
        return Err(fail(code, path, "base64 length is not aligned"));
    }
    // len / 4 * 3 cannot overflow; trailing padding determines decoded length.
    let padding = if body.ends_with("==") {
        2
    } else if body.ends_with('=') {
        1
    } else {
        0
    };
    let count = body.len() / 4 * 3 - padding;
    let total = decoded.saturating_add(count);
    if total > limits.max_decoded_data_uri_bytes {
        let mut diagnostic = SvrmReadDiagnostic::limited(
            Stage::GltfStandard,
            "max_decoded_data_uri_bytes",
            limits.max_decoded_data_uri_bytes,
            total,
        );
        diagnostic.location = Location::json(path);
        return Err((StageOutcome::LimitExceeded, diagnostic));
    }
    // STANDARD enforces alphabet, canonical padding and final bits.
    let bytes = STANDARD
        .decode(body)
        .map_err(|_| fail(code, path, "invalid base64 data"))?;
    if bytes.len() != count {
        return Err(fail(code, path, "decoded length mismatch"));
    }
    *decoded = total;
    Ok((mime, bytes))
}

fn buffer<'a>(
    item: &Value,
    i: usize,
    bin: Option<&'a [u8]>,
    decoded: &mut usize,
    limits: &SvrmReadLimits,
) -> Result<Cow<'a, [u8]>> {
    let path = format!("/buffers/{i}");
    object(item, &path)?;
    let length = size(&item["byteLength"], "READ_BUFFER_RANGE", &path)?;
    if length == 0 {
        return Err(fail("READ_BUFFER_RANGE", &path, "empty buffer"));
    }
    if let Some(uri) = item.get("uri") {
        let uri_path = format!("{path}/uri");
        let uri = uri
            .as_str()
            .ok_or_else(|| fail("READ_GLTF_STRUCTURE", &uri_path, "expected URI string"))?;
        let (_, mut data) = data_uri(
            uri,
            &["application/octet-stream", "application/gltf-buffer"],
            "READ_BUFFER_RANGE",
            &uri_path,
            decoded,
            limits,
        )?;
        if data.len() < length {
            return Err(fail(
                "READ_BUFFER_RANGE",
                &path,
                "decoded data shorter than declared byteLength",
            ));
        }
        // 超過分は宣言外であり、後段の参照に公開しない。
        data.truncate(length);
        return Ok(Cow::Owned(data));
    }
    if i != 0 {
        return Err(fail(
            "READ_BUFFER_RANGE",
            &path,
            "only the first buffer may reference BIN",
        ));
    }
    let bin = bin.ok_or_else(|| fail("READ_BUFFER_RANGE", &path, "BIN chunk missing"))?;
    let padding = bin
        .get(length..)
        .ok_or_else(|| fail("READ_BUFFER_RANGE", &path, "BIN shorter than byteLength"))?;
    if padding.len() > 3 || padding.iter().any(|byte| *byte != 0) {
        return Err(fail("READ_BUFFER_RANGE", &path, "invalid BIN padding"));
    }
    Ok(Cow::Borrowed(&bin[..length]))
}

fn buffer_view(item: &Value, i: usize, resources: &Resources<'_>) -> Result<View> {
    let path = format!("/bufferViews/{i}");
    object(item, &path)?;
    let buffer = index(
        &item["buffer"],
        resources.buffers.len(),
        &format!("{path}/buffer"),
    )?;
    let offset = offset(item, "READ_BUFFER_RANGE", &path)?;
    let length = size(&item["byteLength"], "READ_BUFFER_RANGE", &path)?;
    if length == 0
        || offset
            .checked_add(length)
            .is_none_or(|end| end > resources.buffers[buffer].len())
    {
        return Err(fail(
            "READ_BUFFER_RANGE",
            &path,
            "bufferView outside declared buffer length",
        ));
    }
    if let Some(stride) = item.get("byteStride") {
        let stride_path = format!("{path}/byteStride");
        let stride = size(stride, "READ_ACCESSOR_RANGE", &stride_path)?;
        if !(4..=252).contains(&stride) || stride % 4 != 0 {
            return Err(fail(
                "READ_ACCESSOR_RANGE",
                &stride_path,
                "invalid byteStride",
            ));
        }
    }
    if let Some(target) = item.get("target") {
        if !matches!(target.as_u64(), Some(34962 | 34963)) {
            return Err(fail(
                "READ_GLTF_VALUE",
                &format!("{path}/target"),
                "invalid bufferView target",
            ));
        }
    }
    Ok(View {
        buffer,
        offset,
        length,
    })
}

fn image_signature(mime: &str, data: &[u8], path: &str) -> Result<()> {
    let valid = if mime.eq_ignore_ascii_case("image/png") {
        data.starts_with(b"\x89PNG\r\n\x1a\n")
    } else if mime.eq_ignore_ascii_case("image/jpeg") {
        data.starts_with(&[0xff, 0xd8, 0xff])
    } else {
        return Err(unsupported(path, "image media type not supported"));
    };
    if !valid {
        return Err(fail(
            "READ_IMAGE_RESOURCE",
            path,
            "media type and image signature disagree",
        ));
    }
    Ok(())
}

fn image(
    item: &Value,
    i: usize,
    resources: &Resources<'_>,
    decoded: &mut usize,
    limits: &SvrmReadLimits,
) -> Result<Image> {
    let path = format!("/images/{i}");
    object(item, &path)?;
    let declared = item
        .get("mimeType")
        .map(|v| {
            v.as_str().ok_or_else(|| {
                fail(
                    "READ_GLTF_STRUCTURE",
                    &format!("{path}/mimeType"),
                    "expected media type string",
                )
            })
        })
        .transpose()?;
    match (item.get("uri"), item.get("bufferView")) {
        (Some(uri), None) => {
            let uri_path = format!("{path}/uri");
            let uri = uri
                .as_str()
                .ok_or_else(|| fail("READ_GLTF_STRUCTURE", &uri_path, "expected URI string"))?;
            let (mime, data) = data_uri(
                uri,
                &["image/png", "image/jpeg"],
                "READ_IMAGE_RESOURCE",
                &uri_path,
                decoded,
                limits,
            )?;
            if declared.is_some_and(|d| !d.eq_ignore_ascii_case(mime)) {
                return Err(fail(
                    "READ_IMAGE_RESOURCE",
                    &path,
                    "declared image media type and URI disagree",
                ));
            }
            image_signature(mime, &data, &path)?;
            Ok(Image::Embedded(data))
        }
        (None, Some(view)) => {
            let view = index(view, resources.views.len(), &format!("{path}/bufferView"))?;
            let mime = declared.ok_or_else(|| {
                fail(
                    "READ_GLTF_STRUCTURE",
                    &path,
                    "bufferView image requires mimeType",
                )
            })?;
            let data = resources
                .view(view)
                .ok_or_else(|| fail("READ_BUFFER_RANGE", &path, "unresolved image bufferView"))?;
            image_signature(mime, data, &path)?;
            Ok(Image::View(view))
        }
        _ => Err(fail(
            "READ_GLTF_STRUCTURE",
            &path,
            "image requires exactly one resource source",
        )),
    }
}

/// すべての標準埋込資源を一度だけ解決。失敗時は未検証データを公開しない。
pub(super) fn resolve<'a>(
    document: &Value,
    bin: Option<&'a [u8]>,
    limits: &SvrmReadLimits,
) -> Result<Resources<'a>> {
    let mut resources = Resources::default();
    let mut decoded = 0;
    let buffers = array(document, "buffers")?;
    if bin.is_some()
        && buffers
            .first()
            .is_none_or(|first| first.get("uri").is_some())
    {
        return Err(fail(
            "READ_BUFFER_RANGE",
            "/buffers",
            "BIN chunk has no first buffer reference",
        ));
    }
    for (i, item) in buffers.iter().enumerate() {
        resources
            .buffers
            .push(buffer(item, i, bin, &mut decoded, limits)?);
    }
    for (i, item) in array(document, "bufferViews")?.iter().enumerate() {
        resources.views.push(buffer_view(item, i, &resources)?);
    }
    for (i, item) in array(document, "images")?.iter().enumerate() {
        resources
            .images
            .push(image(item, i, &resources, &mut decoded, limits)?);
    }
    Ok(resources)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// P1B02-B2-UNIT-002: buffer宣言範囲とviewの安全性。
    #[test]
    fn p1b02_b2_unit_002_buffer_bounds() {
        let d = json!({"buffers":[{"byteLength":2}], "bufferViews":[{"buffer":0,"byteOffset":1,"byteLength":1}]});
        let limits = SvrmReadLimits::default();
        let r = resolve(&d, Some(&[1, 2, 0, 0]), &limits).unwrap();
        assert_eq!(r.buffer(0), Some(&[1, 2][..]));
        assert_eq!(r.view(0), Some(&[2][..]));
        assert!(r.view(1).is_none());
        assert!(r.buffer(1).is_none());
        assert!(resolve(&d, None, &limits).is_err());
        assert!(resolve(&d, Some(&[1, 2, 1, 0]), &limits).is_err());
        assert!(resolve(&json!({"buffers":[{"byteLength":2}],"bufferViews":[{"buffer":0,"byteOffset":1,"byteLength":2}]}),Some(&[1,2,0,0]),&limits).is_err());
    }

    /// P1B02-B2-UNIT-003: MIME・復号前予算・異常表記・画像signature。
    #[test]
    fn p1b02_b2_unit_003_uri_and_image() {
        let mut limits = SvrmReadLimits {
            max_decoded_data_uri_bytes: 2,
            ..Default::default()
        };
        let mut used = 0;
        let allowed = ["application/octet-stream"];
        let mut read = |uri: &str| {
            data_uri(
                uri,
                &allowed,
                "READ_BUFFER_RANGE",
                "/uri",
                &mut used,
                &limits,
            )
            .map(|(_, bytes)| bytes)
        };
        assert_eq!(
            read("data:application/octet-stream;base64,AQI=").unwrap(),
            vec![1, 2]
        );
        assert_eq!(
            read("data:application/octet-stream;base64,Aw==")
                .unwrap_err()
                .0,
            StageOutcome::LimitExceeded
        );
        assert_eq!(
            read("file:///never").unwrap_err().1.code,
            "READ_EXTERNAL_RESOURCE"
        );
        for uri in [
            "data:application/octet-stream;base64",
            "data:application/octet-stream;base64,%Q0",
            "data:application/octet-stream;base64,A",
            "data:application/octet-stream;base64,!!!!",
        ] {
            // Base64字数に対応する予算は十分確保し、入力構文を検査する。
            let mut n = 0;
            assert!(
                data_uri(
                    uri,
                    &allowed,
                    "READ_BUFFER_RANGE",
                    "/uri",
                    &mut n,
                    &SvrmReadLimits::default()
                )
                .is_err(),
                "{uri}"
            );
        }
        for uri in [
            "data:application/octet-stream,abc",
            "data:application/octet-stream;base64,%41",
            "data:image/png;base64,AAAA",
        ] {
            let mut n = 0;
            assert_eq!(
                data_uri(uri, &allowed, "READ_BUFFER_RANGE", "/uri", &mut n, &limits)
                    .unwrap_err()
                    .0,
                StageOutcome::Unsupported
            );
        }
        limits.max_decoded_data_uri_bytes = 8;
        let d = json!({"images":[{"uri":"data:image/png;base64,iVBORw0KGgo="}]});
        let r = resolve(&d, None, &limits).unwrap();
        assert_eq!(r.image(0), Some(&b"\x89PNG\r\n\x1a\n"[..]));
        assert!(r.image(1).is_none());
        assert!(resolve(&json!({"images":[{"uri":"data:image/png;base64,iVBORw0KGgo=","mimeType":"image/jpeg"}]}),None,&limits).is_err());
        assert!(image_signature("image/jpeg", &[0xff, 0xd8, 0xff], "/images/0").is_ok());
        assert!(image_signature("image/jpeg", b"BAD", "/images/0").is_err());
        assert_eq!(
            image_signature("image/webp", b"BAD", "/images/0")
                .unwrap_err()
                .0,
            StageOutcome::Unsupported
        );
    }
}
