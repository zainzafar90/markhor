use std::fs::File;

use markhor_contract::adapter::{AdapterError, TurnImage};
use serde_json::{Value, json};

use crate::http::encode_directory;

/* OpenCode rejects a prompt missing a file */
pub fn image_files(images: &[TurnImage]) -> Result<Vec<Value>, AdapterError> {
    images.iter().map(image_file).collect()
}

fn image_file(image: &TurnImage) -> Result<Value, AdapterError> {
    let refuse =
        |reason: String| AdapterError::InvalidRequest(format!("image \"{}\" {reason}", image.name));

    let path = image
        .path
        .to_str()
        .filter(|_| image.path.is_absolute())
        .ok_or_else(|| refuse("has no absolute UTF-8 path".to_owned()))?;

    let is_file = File::open(path)
        .and_then(|file| file.metadata())
        .map_err(|error| refuse(format!("cannot be read: {error}")))?
        .is_file();

    if !is_file {
        return Err(refuse("is not a file".to_owned()));
    }

    Ok(json!({ "uri": file_url(path), "name": image.name }))
}

/* what Node's fileURLToPath maps back */
fn file_url(path: &str) -> String {
    format!("file://{}", encode_directory(path))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_urls_percent_encode_everything_but_unreserved_and_slashes() {
        assert_eq!(
            file_url("/tmp/a b/#1?%é.png"),
            "file:///tmp/a%20b/%231%3F%25%C3%A9.png"
        );
        assert_eq!(file_url("/x/shot-1_a.~png"), "file:///x/shot-1_a.~png");
    }

    #[test]
    fn a_missing_or_relative_image_is_refused_by_name() {
        let image = |path: &str| TurnImage {
            path: path.into(),
            mime: "image/png".to_owned(),
            name: "shot.png".to_owned(),
        };

        for path in ["/nonexistent/markhor/shot.png", "shot.png", "/"] {
            match image_files(&[image(path)]) {
                Err(AdapterError::InvalidRequest(reason)) => {
                    assert!(reason.contains("\"shot.png\""), "{reason}");
                }
                other => panic!("{path}: {other:?}"),
            }
        }
    }
}
