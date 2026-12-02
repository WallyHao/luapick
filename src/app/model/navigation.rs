use super::App;
impl App {
    pub(crate) fn rank(&mut self) {
        let len = self.view.rows.len();

        self.visible.clear();
        self.visible.extend(0..len);

        if self.query.is_empty() {
            if self.cursor.is_none() {
                self.cursor = self
                    .visible
                    .iter()
                    .copied()
                    .find(|&index| self.view.rows[index].selectable());
            }
            return;
        }

        // Score every row exactly once: the same tuple drives both the sort
        // and the cursor decision below.
        let query = self.query.to_lowercase();
        let scores: Vec<(u8, usize)> = self.view.rows.iter().map(|row| row.score(&query)).collect();
        // Stable sort keeps equal scores in row order, matching the previous
        // `sort_by_cached_key(Reverse(score))`.
        self.visible.sort_by(|&a, &b| scores[b].cmp(&scores[a]));
        let first = self
            .visible
            .iter()
            .copied()
            .find(|&index| self.view.rows[index].selectable());
        if self.cursor.is_none()
            || (self.cursor.is_some_and(|index| scores[index].0 == 0)
                && first.is_some_and(|index| scores[index].0 > 0))
        {
            self.cursor = first;
        }
    }

    pub(crate) fn move_by(&mut self, delta: isize) {
        // Locate the cursor among the selectable rows without materialising a
        // `Vec` of them, then jump to the clamped target position.
        let mut position = None;
        let mut selectable = 0usize;
        for &index in &self.visible {
            if self.view.rows[index].selectable() {
                if Some(index) == self.cursor {
                    position = Some(selectable);
                }
                selectable += 1;
            }
        }
        let Some(position) = position else {
            return;
        };
        let target = position.saturating_add_signed(delta).min(selectable - 1);
        self.cursor = self
            .visible
            .iter()
            .copied()
            .filter(|&index| self.view.rows[index].selectable())
            .nth(target);
    }
}
