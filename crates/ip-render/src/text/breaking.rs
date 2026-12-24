//! `TextBlock.BreakLines`: where the runs are cut into lines.

use super::FontLibrary;
use super::block::Block;
use super::breaks::{Break, mandatory, opportunities};
use super::classes::is_space;
use super::run::GlyphRun;
use crate::RenderError;

/// Where the best break of the line so far is.
#[derive(Default)]
struct Scan {
    next_break: usize,
    split_run: Option<usize>,
    split_at: Option<usize>,
    wrap_at: usize,
}

impl FontLibrary {
    pub(super) fn break_lines(&mut self, block: &mut Block) -> Result<(), RenderError> {
        let breaks = match block.max_width {
            Some(_) => opportunities(&block.characters),
            None => mandatory(&block.characters),
        };
        let mut scan = Scan::default();
        let (mut index, mut consumed) = (0, 0.0);
        while let Some(run) = block.runs.get_mut(index) {
            run.x = consumed;
            consumed += run.width;
            let last = index + 1 == block.runs.len();
            let max = block.max_width.unwrap_or(f32::MAX);
            let (full, required) = block.scan(&mut scan, index, &breaks);
            if !(full || last && consumed > max) {
                index += 1;
                continue;
            }
            let (split, end) = block.cut(&mut scan, index, required);
            block.build_line(split, end);
            scan.split_run = None;
            (index, consumed) = (0, 0.0);
            if !self.has_room(block)? {
                return Ok(());
            }
        }
        if !block.runs.is_empty() {
            let count = block.runs.len();
            block.build_line(count, count);
            self.has_room(block)?;
        }
        Ok(())
    }

    /// `CheckHeightConstraints`, without a maximum height: false after the only line of
    /// a text that may have one, which gets the ellipsis.
    fn has_room(&mut self, block: &mut Block) -> Result<bool, RenderError> {
        if !block.one_line || block.lines.is_empty() {
            return Ok(true);
        }
        self.add_ellipsis(block)?;
        Ok(false)
    }
}

impl Block {
    /// Takes the breaks that fall in the run while they fit. Returns whether the line
    /// is full, and whether a newline filled it.
    fn scan(&self, scan: &mut Scan, index: usize, breaks: &[Break]) -> (bool, bool) {
        let run = &self.runs[index];
        let max = self.max_width.unwrap_or(f32::MAX);
        while let Some(found) = breaks.get(scan.next_break) {
            if found.measure >= run.end() {
                break;
            }
            if found.measure >= run.start {
                let total = run.x + run.leading_width(found.measure);
                if total > max {
                    return (true, false);
                }
                if total > 0.0 || found.wrap > found.measure {
                    scan.split_run = Some(index);
                    scan.split_at = Some(found.measure);
                    scan.wrap_at = found.wrap;
                }
                if found.required {
                    scan.next_break += 1;
                    return (true, true);
                }
            }
            scan.next_break += 1;
        }
        (false, false)
    }

    /// Without a break that fits, and always on the only line, cuts between characters.
    fn force(&self, scan: &mut Scan, mut index: usize, required: bool) {
        let max = self.max_width.unwrap_or(f32::MAX);
        while index > 0 && self.runs[index].x > max {
            index -= 1;
        }
        let run = &self.runs[index];
        scan.split_run = Some(index);
        let valid = scan
            .split_at
            .filter(|&at| at >= run.start && at <= run.end());
        if required && valid.is_some() {
            return;
        }
        let position = run.break_position(max - run.x, index == 0);
        if valid.is_none_or(|at| position > at) {
            let spaces = self.characters.iter().skip(position);
            scan.split_at = Some(position);
            scan.wrap_at = position + spaces.take_while(|&&c| is_space(c)).count();
        }
    }

    fn split_run(&mut self, index: usize, at: usize) {
        let rest = self.runs[index].split_off(at);
        self.runs.insert(index + 1, rest);
    }

    /// Splits the runs where the line ends. Returns how many runs hold its text and how
    /// many it takes, trailing spaces included.
    fn cut(&mut self, scan: &mut Scan, index: usize, required: bool) -> (usize, usize) {
        if scan.split_run.is_none() || self.one_line {
            self.force(scan, index, required);
        }
        let mut split = scan.split_run.unwrap_or(index);
        let at = scan.split_at.unwrap_or(0);
        let run = &self.runs[split];
        if at >= run.end() {
            split += 1;
        } else if at > run.start {
            self.split_run(split, at);
            split += 1;
        }
        let mut end = split;
        while let Some(run) = self.runs.get(end)
            && run.start < scan.wrap_at
        {
            if scan.wrap_at < run.end() {
                self.split_run(end, scan.wrap_at);
            }
            end += 1;
        }
        (split, end)
    }

    fn build_line(&mut self, split: usize, end: usize) {
        let runs: Vec<GlyphRun> = self.runs.drain(..end.min(self.runs.len())).collect();
        self.add_line(runs, split);
    }
}
