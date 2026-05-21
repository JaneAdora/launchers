//! Generic selection state over a filtered list of items.

pub struct ListState {
    pub selected: usize,
    pub len: usize,
}
impl ListState {
    pub fn new(len: usize) -> Self { Self { selected: 0, len } }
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
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn clamps_navigation() {
        let mut s = ListState::new(3);
        s.up(); assert_eq!(s.selected, 0);
        s.down(); s.down(); s.down(); s.down(); assert_eq!(s.selected, 2);
        s.set_len(1); assert_eq!(s.selected, 0);
    }
}
