use markhor_contract::adapter::{AdapterError, TurnImage};
use markhor_contract::turn_input::IMAGE_MIMES;
use serde_json::{Value, json};

/* read before spawn: a bad file fails start */
pub fn prompt_images(images: &[TurnImage]) -> Result<Vec<Value>, AdapterError> {
    images.iter().map(prompt_image).collect()
}

fn prompt_image(image: &TurnImage) -> Result<Value, AdapterError> {
    if !IMAGE_MIMES.contains(&image.mime.as_str()) {
        return Err(AdapterError::InvalidRequest(format!(
            "image {:?} has unsupported type {:?}",
            image.name, image.mime
        )));
    }

    let data = image.base64().map_err(|error| {
        AdapterError::InvalidRequest(format!("cannot read image {:?}: {error}", image.name))
    })?;

    Ok(json!({ "type": "image", "data": data, "mimeType": image.mime }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_type_pi_cannot_take_is_refused_by_name() {
        let image = TurnImage {
            path: "/nonexistent/a.svg".into(),
            mime: "image/svg+xml".to_owned(),
            name: "a.svg".to_owned(),
        };

        let Err(AdapterError::InvalidRequest(error)) = prompt_images(&[image]) else {
            panic!("svg accepted");
        };

        assert!(error.contains("a.svg"), "{error}");
    }
}
