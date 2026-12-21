//! Python's difflib, as far as the engine uses it: how alike two texts are, what changed between two lists, and the names
//! nearest a wrong one.

use std::collections::HashMap;
use std::hash::Hash;

/// SequenceMatcher(None, a, b): autojunk leaves elements of b out that make up more than 1 % of a b of 200 or more.
pub struct Matcher<'a, T> {
    a: &'a [T],
    b: &'a [T],
    at: HashMap<&'a T, Vec<usize>>,
}

/// What get_opcodes() calls a stretch: equal, replace, delete (only in a) or insert (only in b).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
    Equal,
    Replace,
    Delete,
    Insert,
}

impl<'a, T: Eq + Hash> Matcher<'a, T> {
    pub fn new(a: &'a [T], b: &'a [T], autojunk: bool) -> Matcher<'a, T> {
        let mut at: HashMap<&T, Vec<usize>> = HashMap::new();
        for (j, x) in b.iter().enumerate() {
            at.entry(x).or_default().push(j);
        }
        if autojunk && b.len() >= 200 {
            let most = b.len() / 100 + 1;
            at.retain(|_, v| v.len() <= most);
        }
        Matcher { a, b, at }
    }

    fn longest(&self, alo: usize, ahi: usize, blo: usize, bhi: usize) -> (usize, usize, usize) {
        let (mut bi, mut bj, mut size) = (alo, blo, 0);
        let mut runs: HashMap<usize, usize> = HashMap::new();
        for i in alo..ahi {
            let mut now = HashMap::new();
            for &j in self.at.get(&self.a[i]).into_iter().flatten().filter(|&&j| j >= blo && j < bhi) {
                let k = j.checked_sub(1).and_then(|p| runs.get(&p)).copied().unwrap_or(0) + 1;
                now.insert(j, k);
                if k > size {
                    (bi, bj, size) = (i + 1 - k, j + 1 - k, k);
                }
            }
            runs = now;
        }
        while bi > alo && bj > blo && self.a[bi - 1] == self.b[bj - 1] {
            (bi, bj, size) = (bi - 1, bj - 1, size + 1);
        }
        while bi + size < ahi && bj + size < bhi && self.a[bi + size] == self.b[bj + size] {
            size += 1;
        }
        (bi, bj, size)
    }

    /// (start in a, start in b, length) of each stretch the two share, in order.
    fn blocks(&self) -> Vec<(usize, usize, usize)> {
        let mut todo = vec![(0, self.a.len(), 0, self.b.len())];
        let mut found = Vec::new();
        while let Some((alo, ahi, blo, bhi)) = todo.pop() {
            let (i, j, k) = self.longest(alo, ahi, blo, bhi);
            if k > 0 {
                found.push((i, j, k));
                if alo < i && blo < j {
                    todo.push((alo, i, blo, j));
                }
                if i + k < ahi && j + k < bhi {
                    todo.push((i + k, ahi, j + k, bhi));
                }
            }
        }
        found.sort_unstable();
        let mut out: Vec<(usize, usize, usize)> = Vec::new();
        for (i, j, k) in found {
            match out.last_mut() {
                Some(l) if l.0 + l.2 == i && l.1 + l.2 == j => l.2 += k,
                _ => out.push((i, j, k)),
            }
        }
        out
    }

    /// 0..1: twice what they share over what both have.
    pub fn ratio(&self) -> f64 {
        let n = self.a.len() + self.b.len();
        if n == 0 { 1.0 } else { 2.0 * self.blocks().iter().map(|b| b.2).sum::<usize>() as f64 / n as f64 }
    }

    /// (what, i1, i2, j1, j2): a[i1..i2] becomes b[j1..j2].
    pub fn opcodes(&self) -> Vec<(Op, usize, usize, usize, usize)> {
        let (mut i, mut j) = (0, 0);
        let mut out = Vec::new();
        for (ai, bj, size) in self.blocks().into_iter().chain([(self.a.len(), self.b.len(), 0)]) {
            let op = match (i < ai, j < bj) {
                (true, true) => Some(Op::Replace),
                (true, false) => Some(Op::Delete),
                (false, true) => Some(Op::Insert),
                _ => None,
            };
            out.extend(op.map(|op| (op, i, ai, j, bj)));
            (i, j) = (ai + size, bj + size);
            if size > 0 {
                out.push((Op::Equal, ai, i, bj, j));
            }
        }
        out
    }
}

/// SequenceMatcher(None, a, b).ratio() of two texts.
pub fn alike(a: &str, b: &str) -> f64 {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    Matcher::new(&a, &b, true).ratio()
}

/// get_close_matches(word, names, n=3): the names most like it, the likest first, none less than 0.6 alike.
pub fn close<'a>(word: &str, names: impl IntoIterator<Item = &'a str>) -> Vec<&'a str> {
    let mut near: Vec<(f64, &str)> = names.into_iter().map(|n| (alike(n, word), n)).filter(|n| n.0 >= 0.6).collect();
    near.sort_by(|a, b| b.0.total_cmp(&a.0).then(b.1.cmp(a.1)));
    near.into_iter().take(3).map(|n| n.1).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    // Python's answers
    #[test]
    fn as_python_compares() {
        assert_eq!(alike("sea", "see"), 0.6666666666666666);
        assert_eq!(alike("unstoppable", "unstopable"), 0.9523809523809523);
        assert_eq!(alike("", ""), 1.0);
        assert_eq!(alike("abxcd", "abcd"), 0.8888888888888888);
        assert_eq!(close("nebla", ["nebula", "ocean", "nova", "abla"]), ["nebula", "abla"]);
        let (a, b): (Vec<char>, Vec<char>) = ("qabxcd".chars().collect(), "abycdf".chars().collect());
        let ops = Matcher::new(&a, &b, false).opcodes();
        assert_eq!(ops, [(Op::Delete, 0, 1, 0, 0), (Op::Equal, 1, 3, 0, 2), (Op::Replace, 3, 4, 2, 3), (Op::Equal, 4, 6, 3, 5), (Op::Insert, 6, 6, 5, 6)]);
    }
}
