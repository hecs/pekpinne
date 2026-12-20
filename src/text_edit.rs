//! Caret handling for typing into a text figure. Pure logic, unit tested.
//!
//! Selection is all or nothing: Ctrl+A selects the whole text, and the next
//! edit replaces it.

#[derive(Clone, Debug, Default, PartialEq)]
pub struct TextEdit {
    /// Caret position, counted in characters from the start.
    pub caret: usize,
    pub all_selected: bool,
}

impl TextEdit {
    pub fn at_end(text: &str) -> Self {
        Self {
            caret: text.chars().count(),
            all_selected: false,
        }
    }

    pub fn select_all(&mut self, text: &str) {
        self.all_selected = !text.is_empty();
        self.caret = text.chars().count();
    }

    pub fn insert(&mut self, text: &mut String, typed: &str) {
        self.delete_selection(text);
        // Text figures are a single line.
        let typed: String = typed.chars().filter(|c| !c.is_control()).collect();
        text.insert_str(byte_index(text, self.caret), &typed);
        self.caret += typed.chars().count();
    }

    pub fn backspace(&mut self, text: &mut String) {
        if self.delete_selection(text) || self.caret == 0 {
            return;
        }
        self.caret -= 1;
        text.remove(byte_index(text, self.caret));
    }

    pub fn delete(&mut self, text: &mut String) {
        if self.delete_selection(text) || self.caret >= text.chars().count() {
            return;
        }
        text.remove(byte_index(text, self.caret));
    }

    pub fn left(&mut self) {
        if self.all_selected {
            self.home();
        } else {
            self.caret = self.caret.saturating_sub(1);
        }
    }

    pub fn right(&mut self, text: &str) {
        if self.all_selected {
            self.end(text);
        } else {
            self.caret = (self.caret + 1).min(text.chars().count());
        }
    }

    pub fn home(&mut self) {
        self.all_selected = false;
        self.caret = 0;
    }

    pub fn end(&mut self, text: &str) {
        self.all_selected = false;
        self.caret = text.chars().count();
    }

    /// The text before and after the caret.
    pub fn split<'a>(&self, text: &'a str) -> (&'a str, &'a str) {
        text.split_at(byte_index(text, self.caret))
    }

    fn delete_selection(&mut self, text: &mut String) -> bool {
        if !self.all_selected {
            return false;
        }
        text.clear();
        self.caret = 0;
        self.all_selected = false;
        true
    }
}

fn byte_index(text: &str, chars: usize) -> usize {
    text.char_indices()
        .nth(chars)
        .map_or(text.len(), |(index, _)| index)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inserts_at_the_caret_with_multibyte_characters() {
        let mut text = String::from("åö");
        let mut edit = TextEdit::at_end(&text);
        edit.left();
        edit.insert(&mut text, "ä");
        assert_eq!(text, "åäö");
        assert_eq!(edit.split(&text), ("åä", "ö"));
    }

    #[test]
    fn backspace_and_delete_remove_on_each_side_of_the_caret() {
        let mut text = String::from("abcd");
        let mut edit = TextEdit {
            caret: 2,
            all_selected: false,
        };
        edit.backspace(&mut text);
        assert_eq!((text.as_str(), edit.caret), ("acd", 1));
        edit.delete(&mut text);
        assert_eq!((text.as_str(), edit.caret), ("ad", 1));
    }

    #[test]
    fn edges_are_safe() {
        let mut text = String::from("a");
        let mut edit = TextEdit::default();
        edit.backspace(&mut text);
        edit.left();
        edit.end(&text);
        edit.delete(&mut text);
        edit.right(&text);
        assert_eq!((text.as_str(), edit.caret), ("a", 1));
    }

    #[test]
    fn typing_replaces_a_full_selection() {
        let mut text = String::from("old");
        let mut edit = TextEdit::at_end(&text);
        edit.select_all(&text);
        edit.insert(&mut text, "new");
        assert_eq!(
            (text.as_str(), edit.caret, edit.all_selected),
            ("new", 3, false)
        );
    }

    #[test]
    fn arrows_collapse_a_full_selection_to_that_end() {
        let text = "abc";
        let mut edit = TextEdit::at_end(text);
        edit.select_all(text);
        edit.left();
        assert_eq!((edit.caret, edit.all_selected), (0, false));
    }

    #[test]
    fn pasted_newlines_are_dropped() {
        let mut text = String::new();
        let mut edit = TextEdit::default();
        edit.insert(&mut text, "one\ntwo");
        assert_eq!(text, "onetwo");
    }
}
