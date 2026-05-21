//! Generic selection state over a filtered list of items.

pub struct Selection {
    pub selected: usize,
    pub len: usize,
    /// Index of the first visible row; maintained by `scroll_to_fit`.
    pub offset: usize,
}
impl Selection {
    pub fn new(len: usize) -> Self { Self { selected: 0, len, offset: 0 } }
    pub fn set_len(&mut self, len: usize) {
        self.len = len;
        if self.selected >= len { self.selected = len.saturating_sub(1); }
    }
    pub fn down(&mut self) {
        if self.len > 0 { self.selected = (self.selected + 1).min(self.len - 1); }
    }
    pub fn up(&mut self) { self.selected = self.selected.saturating_sub(1); }
    pub fn top(&mut self) { self.selected = 0; }
    pub fn bottom(&mut self) { self.selected = self.len.saturating_sub(1); }
    /// The selected index, or None when the list is empty.
    pub fn selected_index(&self) -> Option<usize> { (self.len > 0).then_some(self.selected) }

    /// Adjust the scroll offset so the selection stays within a viewport of
    /// `height` rows, scrolling the minimum amount, and return the offset
    /// (index of the first visible row). Call once per frame with the list
    /// area height; without it the selection walks off-screen on long lists.
    pub fn scroll_to_fit(&mut self, height: usize) -> usize {
        if height == 0 {
            return self.offset;
        }
        if self.selected < self.offset {
            self.offset = self.selected;
        } else if self.selected >= self.offset + height {
            self.offset = self.selected + 1 - height;
        }
        let max_offset = self.len.saturating_sub(height);
        if self.offset > max_offset {
            self.offset = max_offset;
        }
        self.offset
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn clamps_navigation() {
        let mut s = Selection::new(3);
        s.up(); assert_eq!(s.selected, 0);
        s.down(); s.down(); s.down(); s.down(); assert_eq!(s.selected, 2);
        s.set_len(1); assert_eq!(s.selected, 0);
    }

    #[test]
    fn selected_index_is_empty_safe() {
        let empty = Selection::new(0);
        assert_eq!(empty.selected_index(), None);
        let mut s = Selection::new(3);
        s.down();
        assert_eq!(s.selected_index(), Some(1));
    }

    #[test]
    fn scroll_keeps_selection_visible() {
        let mut s = Selection::new(100);
        assert_eq!(s.scroll_to_fit(10), 0);
        for _ in 0..15 { s.down(); }
        let off = s.scroll_to_fit(10);
        assert_eq!(off, 6);
        assert!(s.selected >= off && s.selected < off + 10);
        for _ in 0..12 { s.up(); }
        assert_eq!(s.scroll_to_fit(10), 3);
        s.set_len(5);
        assert_eq!(s.scroll_to_fit(10), 0);
    }
}
