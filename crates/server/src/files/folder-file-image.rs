use std::io::Read;
use std::path::Path;

use zenro_contract::file_image::{IMAGE_READ_CAP_BYTES, ImageType};
use zenro_contract::reply::ErrorCode;

use crate::files::image_sniff::sniff_image;
use crate::files::read::resolve_regular_file;
use crate::op_error::OpError;

#[derive(Debug, PartialEq, Eq)]
pub struct ReadImage {
    pub size: u64,
    pub media_type: ImageType,
    pub bytes: Vec<u8>,
}

fn too_big() -> OpError {
    OpError::rejected(ErrorCode::Unsupported, "the image is over the 8 MiB limit")
}

/* the real bytes decide, never the declared size */
fn read_capped(reader: impl Read, cap: u64) -> Result<Vec<u8>, OpError> {
    let mut bytes = Vec::new();

    reader
        .take(cap + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| OpError::Persistence(format!("cannot read the image: {error}")))?;

    if bytes.len() as u64 > cap {
        return Err(too_big());
    }

    Ok(bytes)
}

/* same path rules as the text read; over the cap is refused */
pub fn read_image(root: &Path, relative: &Path) -> Result<ReadImage, OpError> {
    let (target, metadata) = resolve_regular_file(root, relative)?;

    if metadata.len() > IMAGE_READ_CAP_BYTES {
        return Err(too_big());
    }

    let file = std::fs::File::open(&target)
        .map_err(|_| OpError::rejected(ErrorCode::PathNotFound, "no file at that path"))?;
    let bytes = read_capped(file, IMAGE_READ_CAP_BYTES)?;
    let media_type = sniff_image(&bytes).ok_or_else(|| {
        OpError::rejected(ErrorCode::Unsupported, "that file is not a supported image")
    })?;

    Ok(ReadImage {
        size: bytes.len() as u64,
        media_type,
        bytes,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::files::read::relative_file;

    const PNG: [u8; 12] = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0, 0, 0, 0];

    fn read(root: &Path, name: &str) -> Result<ReadImage, OpError> {
        read_image(root, &relative_file(name)?)
    }

    #[test]
    fn a_stream_longer_than_its_declared_size_is_refused_at_the_cap() {
        let cap = 16;
        let long = std::io::repeat(1).take(cap + 40);
        let exact = std::io::repeat(1).take(cap);

        assert_eq!(
            read_capped(long, cap).unwrap_err().code(),
            ErrorCode::Unsupported
        );
        assert_eq!(read_capped(exact, cap).unwrap().len() as u64, cap);
    }

    #[test]
    fn the_type_comes_from_the_bytes_not_the_name() {
        let dir = tempfile::tempdir().unwrap();

        std::fs::write(dir.path().join("photo.txt"), PNG).unwrap();
        std::fs::write(dir.path().join("logo.png"), "<svg><script>x</script></svg>").unwrap();

        let photo = read(dir.path(), "photo.txt").unwrap();
        let logo = read(dir.path(), "logo.png").unwrap();

        assert_eq!((photo.media_type, photo.size), (ImageType::Png, 12));
        assert_eq!(photo.bytes, PNG);
        assert_eq!(logo.media_type, ImageType::Svg);
        assert_eq!(logo.bytes, b"<svg><script>x</script></svg>");
    }

    #[test]
    fn a_text_file_named_png_is_refused_as_unsupported() {
        let dir = tempfile::tempdir().unwrap();

        std::fs::write(dir.path().join("notes.png"), "just words").unwrap();

        assert_eq!(
            read(dir.path(), "notes.png").unwrap_err().code(),
            ErrorCode::Unsupported
        );
    }

    #[test]
    fn the_cap_is_inclusive_and_one_byte_over_is_refused_not_cut() {
        let dir = tempfile::tempdir().unwrap();
        let cap = usize::try_from(IMAGE_READ_CAP_BYTES).unwrap();
        let mut exact = PNG.to_vec();

        exact.resize(cap, 0);
        std::fs::write(dir.path().join("exact.png"), &exact).unwrap();
        exact.push(0);
        std::fs::write(dir.path().join("over.png"), &exact).unwrap();

        assert_eq!(
            read(dir.path(), "exact.png").unwrap().size,
            IMAGE_READ_CAP_BYTES
        );
        assert_eq!(
            read(dir.path(), "over.png").unwrap_err().code(),
            ErrorCode::Unsupported
        );
    }

    #[test]
    fn symlink_escapes_dot_dot_and_directories_are_refused() {
        let outside = tempfile::tempdir().unwrap();
        let dir = tempfile::tempdir().unwrap();

        std::fs::write(outside.path().join("secret.png"), PNG).unwrap();
        std::fs::create_dir(dir.path().join("pics")).unwrap();
        std::os::unix::fs::symlink(
            outside.path().join("secret.png"),
            dir.path().join("link.png"),
        )
        .unwrap();

        assert_eq!(
            read(dir.path(), "link.png").unwrap_err().code(),
            ErrorCode::PathOutsideHome
        );
        assert_eq!(
            read(dir.path(), "../x.png").unwrap_err().code(),
            ErrorCode::Invalid
        );
        assert_eq!(
            read(dir.path(), "pics").unwrap_err().code(),
            ErrorCode::Invalid
        );
        assert_eq!(
            read(dir.path(), "missing.png").unwrap_err().code(),
            ErrorCode::PathNotFound
        );
    }
}
