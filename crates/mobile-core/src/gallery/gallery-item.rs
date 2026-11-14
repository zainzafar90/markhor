/* where the full-size bytes come from */
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum GallerySource {
    Attachment { id: String },
    Project { path: String },
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct GalleryItem {
    pub key: String,
    pub name: String,
    pub source: GallerySource,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct GalleryOpening {
    pub items: Vec<GalleryItem>,
    pub start: u32,
}

#[uniffi::export]
pub fn gallery_attachment_key(id: &str) -> String {
    format!("att:{id}")
}

#[uniffi::export]
pub fn gallery_project_key(path: &str) -> String {
    format!("path:{path}")
}

#[uniffi::export]
pub fn gallery_attachment_item(id: &str, name: &str) -> GalleryItem {
    GalleryItem {
        key: gallery_attachment_key(id),
        name: name.to_owned(),
        source: GallerySource::Attachment { id: id.to_owned() },
    }
}

#[uniffi::export]
pub fn gallery_project_item(path: &str, name: &str) -> GalleryItem {
    GalleryItem {
        key: gallery_project_key(path),
        name: name.to_owned(),
        source: GallerySource::Project {
            path: path.to_owned(),
        },
    }
}
