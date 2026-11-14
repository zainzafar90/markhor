use base64ct::{Base64, Encoding};

pub const MAX_TOOL_IMAGES: usize = 4;
pub const MAX_TOOL_IMAGE_BYTES: usize = 8 * 1024 * 1024;
pub const MAX_CHAT_TOOL_IMAGE_BYTES: u64 = 256 * 1024 * 1024;

/* an image a tool result carried; never sniffed here */
#[derive(Clone, PartialEq, Eq)]
pub struct ToolImage {
    pub media_type: String,
    pub data: Vec<u8>,
}

impl std::fmt::Debug for ToolImage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "ToolImage({}, {} bytes)",
            self.media_type,
            self.data.len()
        )
    }
}

impl ToolImage {
    /* none when oversized or not base64 */
    pub fn from_base64(media_type: &str, encoded: &str) -> Option<Self> {
        let limit = MAX_TOOL_IMAGE_BYTES.div_ceil(3) * 4;

        if encoded.len() > limit {
            return None;
        }

        let data = Base64::decode_vec(encoded).ok()?;

        (data.len() <= MAX_TOOL_IMAGE_BYTES).then(|| Self {
            media_type: media_type.to_owned(),
            data,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_base64_decodes() {
        let image = ToolImage::from_base64("image/png", "aGk=").unwrap();

        assert_eq!(image.data, b"hi");
        assert_eq!(image.media_type, "image/png");
    }

    #[test]
    fn bad_base64_is_refused() {
        assert_eq!(ToolImage::from_base64("image/png", "not base64!"), None);
    }

    #[test]
    fn oversized_input_is_refused_before_decoding() {
        let huge = "A".repeat(MAX_TOOL_IMAGE_BYTES.div_ceil(3) * 4 + 4);

        assert_eq!(ToolImage::from_base64("image/png", &huge), None);
    }

    #[test]
    fn debug_hides_the_bytes() {
        let image = ToolImage::from_base64("image/png", "aGk=").unwrap();

        assert_eq!(format!("{image:?}"), "ToolImage(image/png, 2 bytes)");
    }
}
