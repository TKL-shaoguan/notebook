//! 文档模型：文本内容、编码、换行符与磁盘读写。

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// 记事本支持的文件编码。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum Encoding {
    #[default]
    Utf8,
    Utf8Bom,
    Utf16Le,
    Utf16Be,
    /// Windows 的 ANSI 代码页。在中文环境下即 GBK/CP936。
    Ansi,
}

impl Encoding {
    /// 状态栏上显示的名称，与 Windows 记事本一致。
    pub fn label(self) -> &'static str {
        match self {
            Self::Utf8 => "UTF-8",
            Self::Utf8Bom => "带 BOM 的 UTF-8",
            Self::Utf16Le => "UTF-16 LE",
            Self::Utf16Be => "UTF-16 BE",
            Self::Ansi => "ANSI",
        }
    }

    pub const ALL: [Self; 5] = [
        Self::Utf8,
        Self::Utf8Bom,
        Self::Utf16Le,
        Self::Utf16Be,
        Self::Ansi,
    ];

    /// 按编码把字节解码成字符串；无法解码的字节按替换字符处理。
    pub fn decode(self, bytes: &[u8]) -> String {
        let body = match self {
            Self::Utf8Bom => bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes),
            Self::Utf16Le => bytes.strip_prefix(&[0xFF, 0xFE]).unwrap_or(bytes),
            Self::Utf16Be => bytes.strip_prefix(&[0xFE, 0xFF]).unwrap_or(bytes),
            Self::Utf8 | Self::Ansi => bytes,
        };
        match self {
            Self::Utf8 | Self::Utf8Bom => String::from_utf8_lossy(body).into_owned(),
            Self::Utf16Le => decode_utf16(body, u16::from_le_bytes),
            Self::Utf16Be => decode_utf16(body, u16::from_be_bytes),
            Self::Ansi => encoding_rs::GBK.decode(body).0.into_owned(),
        }
    }

    /// 把字符串编码成字节，包含 BOM（如有）。
    pub fn encode(self, text: &str) -> Vec<u8> {
        match self {
            Self::Utf8 => text.as_bytes().to_vec(),
            Self::Utf8Bom => {
                let mut out = vec![0xEF, 0xBB, 0xBF];
                out.extend_from_slice(text.as_bytes());
                out
            }
            Self::Utf16Le => {
                let mut out = vec![0xFF, 0xFE];
                out.extend(encode_utf16(text, u16::to_le_bytes));
                out
            }
            Self::Utf16Be => {
                let mut out = vec![0xFE, 0xFF];
                out.extend(encode_utf16(text, u16::to_be_bytes));
                out
            }
            Self::Ansi => encoding_rs::GBK.encode(text).0.into_owned(),
        }
    }

    /// 依据 BOM 与内容猜测编码。
    pub fn detect(bytes: &[u8]) -> Self {
        if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) {
            Self::Utf8Bom
        } else if bytes.starts_with(&[0xFF, 0xFE]) {
            Self::Utf16Le
        } else if bytes.starts_with(&[0xFE, 0xFF]) {
            Self::Utf16Be
        } else if std::str::from_utf8(bytes).is_ok() {
            Self::Utf8
        } else {
            Self::Ansi
        }
    }
}

fn decode_utf16(bytes: &[u8], to_u16: fn([u8; 2]) -> u16) -> String {
    let units: Vec<u16> = bytes
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| to_u16(*pair))
        .collect();
    String::from_utf16_lossy(&units)
}

fn encode_utf16(text: &str, from_u16: fn(u16) -> [u8; 2]) -> Vec<u8> {
    text.encode_utf16().flat_map(from_u16).collect()
}

/// 换行符风格，对应记事本状态栏的三种取值。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum LineEnding {
    #[default]
    CrLf,
    Lf,
    Cr,
}

impl LineEnding {
    pub fn label(self) -> &'static str {
        match self {
            Self::CrLf => "Windows (CRLF)",
            Self::Lf => "Unix (LF)",
            Self::Cr => "Macintosh (CR)",
        }
    }

    pub const ALL: [Self; 3] = [Self::CrLf, Self::Lf, Self::Cr];

    /// 编辑器内部统一使用 \n，写盘时再转换。
    pub fn apply(self, text: &str) -> String {
        match self {
            Self::Lf => text.to_owned(),
            Self::CrLf => text.replace('\n', "\r\n"),
            Self::Cr => text.replace('\n', "\r"),
        }
    }

    pub fn detect(text: &str) -> Self {
        if text.contains("\r\n") {
            Self::CrLf
        } else if text.contains('\r') {
            Self::Cr
        } else {
            Self::Lf
        }
    }
}

/// 一份打开的文档。
#[derive(Debug, Clone, Default)]
pub struct Document {
    pub path: Option<PathBuf>,
    /// 编辑器内文本，换行统一为 \n。
    pub text: String,
    pub encoding: Encoding,
    pub line_ending: LineEnding,
    pub modified: bool,
}

impl Document {
    pub fn from_path(path: impl AsRef<Path>) -> io::Result<Self> {
        let path = path.as_ref();
        let bytes = fs::read(path)?;
        let encoding = Encoding::detect(&bytes);
        let raw = encoding.decode(&bytes);
        let line_ending = LineEnding::detect(&raw);
        let text = normalize_newlines(&raw);
        Ok(Self {
            path: Some(path.to_path_buf()),
            text,
            encoding,
            line_ending,
            modified: false,
        })
    }

    /// 保存到指定路径；不指定则写回原路径。
    pub fn save(&mut self, path: Option<&Path>) -> io::Result<()> {
        let target = match path {
            Some(p) => p.to_path_buf(),
            None => self
                .path
                .clone()
                .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "尚未指定文件路径"))?,
        };
        let payload = self.encoding.encode(&self.line_ending.apply(&self.text));
        fs::write(&target, payload)?;
        self.path = Some(target);
        self.modified = false;
        Ok(())
    }

    /// 选项卡标题：文件名，未保存的新文档为「无标题」。
    pub fn title(&self) -> String {
        self.path
            .as_deref()
            .and_then(Path::file_name)
            .map_or_else(|| "无标题".to_owned(), |n| n.to_string_lossy().into_owned())
    }
}

/// 把 CRLF / CR 统一成 LF。
pub fn normalize_newlines(text: &str) -> String {
    if !text.contains('\r') {
        return text.to_owned();
    }
    text.replace("\r\n", "\n").replace('\r', "\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn utf8_with_bom_roundtrip() {
        let text = "你好\n世界";
        let bytes = Encoding::Utf8Bom.encode(text);
        assert_eq!(Encoding::detect(&bytes), Encoding::Utf8Bom);
        assert_eq!(Encoding::Utf8Bom.decode(&bytes), text);
    }

    #[test]
    fn utf16_roundtrip_both_endians() {
        for enc in [Encoding::Utf16Le, Encoding::Utf16Be] {
            let bytes = enc.encode("记事本 abc");
            assert_eq!(Encoding::detect(&bytes), enc);
            assert_eq!(enc.decode(&bytes), "记事本 abc");
        }
    }

    #[test]
    fn ansi_uses_gbk_when_not_utf8() {
        let bytes = encoding_rs::GBK.encode("中文内容").0.into_owned();
        assert_eq!(Encoding::detect(&bytes), Encoding::Ansi);
        assert_eq!(Encoding::Ansi.decode(&bytes), "中文内容");
    }

    #[test]
    fn newline_normalization_and_apply() {
        assert_eq!(normalize_newlines("a\r\nb\rc"), "a\nb\nc");
        assert_eq!(LineEnding::CrLf.apply("a\nb"), "a\r\nb");
        assert_eq!(LineEnding::detect("a\r\nb"), LineEnding::CrLf);
        assert_eq!(LineEnding::detect("a\nb"), LineEnding::Lf);
    }
}
