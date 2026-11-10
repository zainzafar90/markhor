#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum OptionField {
    FastMode,
    Thinking,
}

/* shown only when the model supports it */
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct OptionToggle {
    pub field: OptionField,
    pub label: String,
    pub on: bool,
}

/* set: the field is sent; none: unchanged */
#[derive(Debug, Clone, Default, PartialEq, Eq, uniffi::Record)]
pub struct OptionsChange {
    pub fast_mode: Option<bool>,
    pub thinking: Option<bool>,
}
