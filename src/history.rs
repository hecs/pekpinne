//! Undo and redo as a stack of snapshots.

const LIMIT: usize = 200;

pub struct History<T> {
    undo: Vec<T>,
    redo: Vec<T>,
}

impl<T> Default for History<T> {
    fn default() -> Self {
        Self {
            undo: Vec::new(),
            redo: Vec::new(),
        }
    }
}

impl<T: Clone + PartialEq> History<T> {
    /// Remembers `current`. Call this just before changing it.
    pub fn checkpoint(&mut self, current: &T) {
        if self.undo.last() == Some(current) {
            return;
        }
        if self.undo.len() == LIMIT {
            self.undo.remove(0);
        }
        self.undo.push(current.clone());
        self.redo.clear();
    }

    /// Steps `current` back. Checkpoints that turned out to change nothing
    /// are skipped. Returns false when there is nothing to undo.
    pub fn undo(&mut self, current: &mut T) -> bool {
        Self::step(&mut self.undo, &mut self.redo, current)
    }

    pub fn redo(&mut self, current: &mut T) -> bool {
        Self::step(&mut self.redo, &mut self.undo, current)
    }

    fn step(from: &mut Vec<T>, to: &mut Vec<T>, current: &mut T) -> bool {
        while let Some(snapshot) = from.pop() {
            if snapshot != *current {
                to.push(std::mem::replace(current, snapshot));
                return true;
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn undo_then_redo_restores_each_state() {
        let mut history = History::default();
        let mut value = 1;
        history.checkpoint(&value);
        value = 2;
        history.checkpoint(&value);
        value = 3;

        assert!(history.undo(&mut value));
        assert_eq!(value, 2);
        assert!(history.undo(&mut value));
        assert_eq!(value, 1);
        assert!(!history.undo(&mut value));

        assert!(history.redo(&mut value));
        assert!(history.redo(&mut value));
        assert_eq!(value, 3);
        assert!(!history.redo(&mut value));
    }

    #[test]
    fn checkpoints_that_changed_nothing_are_skipped() {
        let mut history = History::default();
        let mut value = 1;
        history.checkpoint(&value);
        value = 2;
        history.checkpoint(&value); // followed by no change
        assert!(history.undo(&mut value));
        assert_eq!(value, 1);
    }

    #[test]
    fn a_new_change_discards_the_redo_stack() {
        let mut history = History::default();
        let mut value = 1;
        history.checkpoint(&value);
        value = 2;
        history.undo(&mut value);
        history.checkpoint(&value);
        value = 5;
        assert!(!history.redo(&mut value));
        assert_eq!(value, 5);
    }
}
