use super::types::AutomationError;

pub const MAX_CHOICE_ITEMS: usize = 200;
pub const MAX_UI_TEXT_BYTES: usize = 8 * 1024;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChoiceItem {
    pub stable_id: String,
    pub label: String,
    pub detail: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UiRequest {
    Notice {
        message: String,
    },
    Confirm {
        title: String,
        message: String,
    },
    PromptText {
        title: String,
        message: String,
        initial: String,
    },
    Choose {
        title: String,
        items: Vec<ChoiceItem>,
    },
    Progress {
        title: String,
        completed: u64,
        total: Option<u64>,
    },
}

pub fn validate_request(request: &UiRequest) -> Result<(), AutomationError> {
    let mut texts = Vec::<&str>::new();
    match request {
        UiRequest::Notice { message } => texts.push(message),
        UiRequest::Confirm { title, message } => {
            texts.push(title);
            texts.push(message);
        }
        UiRequest::PromptText {
            title,
            message,
            initial,
        } => {
            texts.push(title);
            texts.push(message);
            texts.push(initial);
        }
        UiRequest::Choose { title, items } => {
            texts.push(title);
            if items.len() > MAX_CHOICE_ITEMS {
                return Err(AutomationError::Policy(format!(
                    "choose request has {} items; max is {MAX_CHOICE_ITEMS}",
                    items.len()
                )));
            }
            for item in items {
                texts.push(&item.stable_id);
                texts.push(&item.label);
                if let Some(detail) = item.detail.as_deref() {
                    texts.push(detail);
                }
            }
        }
        UiRequest::Progress { title, .. } => texts.push(title),
    }
    if texts.iter().any(|text| {
        text.len() > MAX_UI_TEXT_BYTES || text.chars().any(|ch| ch == '\0' || ch == '\r')
    }) {
        return Err(AutomationError::Policy(
            "UI request text is outside the bounded host-rendered policy".into(),
        ));
    }
    Ok(())
}
