use markhor_contract::question::AnswerItem;
use serde_json::{Map, Value, json};

use crate::form::{FieldKind, FormField};

/* Form.Reply: {answer: {key: Form.Value}} */
pub fn reply_body(fields: &[FormField], answers: &[AnswerItem]) -> Result<Value, String> {
    let mut answer = Map::new();

    for item in answers {
        let field = fields
            .iter()
            .find(|field| field.key == item.question_id)
            .ok_or_else(|| format!("no form field {:.40}", item.question_id))?;

        if let Some(value) = field_value(field, item)? {
            answer.insert(field.key.clone(), value);
        }
    }

    Ok(json!({ "answer": answer }))
}

fn field_value(field: &FormField, item: &AnswerItem) -> Result<Option<Value>, String> {
    let other = item.other.as_deref().filter(|text| !text.is_empty());

    if other.is_some() && field.kind != FieldKind::Text && !field.custom {
        return Err(format!("form field {:.40} takes no other text", field.key));
    }

    let mut values = option_values(field, &item.labels)?;

    values.extend(other.map(str::to_owned));

    match (field.kind, values.len()) {
        (_, 0) => Ok(None),
        (FieldKind::Multi, _) => Ok(Some(json!(values))),
        (_, 1) => Ok(values.pop().map(Value::String)),
        _ => Err(format!("form field {:.40} takes one answer", field.key)),
    }
}

fn option_values(field: &FormField, labels: &[String]) -> Result<Vec<String>, String> {
    labels
        .iter()
        .map(|label| {
            field
                .options
                .iter()
                .find(|option| &option.label == label)
                .map(|option| option.value.clone())
                .ok_or_else(|| format!("form field {:.40} has no option {label:.40}", field.key))
        })
        .collect()
}
