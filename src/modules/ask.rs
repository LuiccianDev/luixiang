//! Interactive Ask Luixiang prompt and answer state.

const MAX_DRAFT_CHARS: usize = 240;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AskLuixiangState {
    pub draft: String,
    pub loading: bool,
    pub last_prompt: Option<String>,
    pub last_response: Option<String>,
    pub last_error: Option<String>,
}

impl AskLuixiangState {
    pub fn push_char(&mut self, ch: char) {
        if self.loading || ch.is_control() {
            return;
        }
        if self.draft.chars().count() < MAX_DRAFT_CHARS {
            self.draft.push(ch);
        }
    }

    pub fn pop_char(&mut self) {
        if self.loading {
            return;
        }
        self.draft.pop();
    }

    pub fn submit_prompt(&mut self) -> Option<String> {
        if self.loading {
            return None;
        }
        let prompt = self.draft.trim().to_string();
        if prompt.is_empty() {
            return None;
        }
        self.loading = true;
        self.last_prompt = Some(prompt.clone());
        self.draft.clear();
        self.last_error = None;
        Some(prompt)
    }

    pub fn apply_result(&mut self, result: Result<String, String>) {
        self.loading = false;
        match result {
            Ok(answer) => {
                self.last_response = Some(answer);
                self.last_error = None;
            }
            Err(err) => {
                self.last_error = Some(err);
            }
        }
    }

    pub fn clear(&mut self) {
        self.draft.clear();
        self.loading = false;
        self.last_prompt = None;
        self.last_response = None;
        self.last_error = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ask_luixiang_state_transitions_through_input_submit_reply_and_clear() {
        let mut ask = AskLuixiangState::default();
        assert_eq!(ask.submit_prompt(), None);

        for ch in "What is Rust?".chars() {
            ask.push_char(ch);
        }
        ask.push_char('!');
        ask.pop_char();
        assert_eq!(ask.draft, "What is Rust?");

        let submitted = ask.submit_prompt();
        assert_eq!(submitted.as_deref(), Some("What is Rust?"));
        assert!(ask.loading);
        assert!(ask.draft.is_empty());
        assert_eq!(ask.last_prompt.as_deref(), Some("What is Rust?"));

        ask.push_char('x');
        assert!(ask.draft.is_empty());

        ask.apply_result(Ok("A systems language.".to_string()));
        assert!(!ask.loading);
        assert_eq!(ask.last_response.as_deref(), Some("A systems language."));
        assert_eq!(ask.last_error, None);

        ask.push_char('?');
        let _ = ask.submit_prompt();
        ask.apply_result(Err("Rate limited".to_string()));
        assert!(!ask.loading);
        assert_eq!(ask.last_error.as_deref(), Some("Rate limited"));

        ask.clear();
        assert_eq!(ask, AskLuixiangState::default());
    }
}
