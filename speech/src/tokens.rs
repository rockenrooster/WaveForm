//! Whisper's tokens: text to numbers and back (the model's tokenizer.json: GPT-2's byte pairs, as Hugging Face's tokenizers
//! does them), and words made of them (faster-whisper's tokenizer.py).

use std::collections::{BTreeSet, HashMap};
use std::path::Path;
use std::sync::LazyLock;

use regex::Regex;
use serde_json::Value;
use waveform_core::py;

/// GPT-2's words: a contraction, letters, digits or other signs, each with the space before it; then white space. Without its
/// "\s+(?!\S)", which split() does by hand.
static WORDS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"'s|'t|'re|'ve|'m|'ll|'d| ?\p{L}+| ?\p{N}+| ?[^\s\p{L}\p{N}]+|\s+").unwrap());
const PUNCTUATION: &str = "!\"#$%&'()*+,-./:;<=>?@[\\]^_`{|}~";

/// The sign each byte is written with in the vocabulary.
static SIGNS: LazyLock<[char; 256]> = LazyLock::new(|| {
    let plain = |b: u32| (0x21..=0x7e).contains(&b) || (0xa1..=0xac).contains(&b) || (0xae..=0xff).contains(&b);
    let mut others = 256..;
    std::array::from_fn(|b| char::from_u32(if plain(b as u32) { b as u32 } else { others.next().unwrap() }).unwrap())
});
static BYTES: LazyLock<HashMap<char, u8>> = LazyLock::new(|| SIGNS.iter().enumerate().map(|(b, c)| (*c, b as u8)).collect());

pub struct Tokens {
    ids: HashMap<String, usize>,
    texts: HashMap<usize, String>,
    /// (left, right) -> how early it is joined, and what it gives
    pairs: HashMap<(usize, usize), (usize, usize)>,
    /// the first token that is no text
    pub end: usize,
    /// <|0.00|>
    pub moments: usize,
    language: String,
    /// what a stretch of sound starts with: transcript, language, task
    pub start: Vec<usize>,
}

/// A word: its text (with its space before it) and its tokens.
pub type Word = (String, Vec<usize>);

/// White space that ends a text belongs to it; before a word, its last sign belongs to that word.
fn split(text: &str) -> Vec<&str> {
    let (mut out, mut at) = (Vec::new(), 0);
    while let Some(m) = WORDS.find_at(text, at) {
        let mut end = m.end();
        if m.as_str().starts_with(char::is_whitespace) && m.as_str().trim().is_empty() && end < text.len() && m.as_str().chars().count() > 1 {
            end -= m.as_str().chars().next_back().unwrap().len_utf8();
        }
        out.push(&text[m.start()..end]);
        at = end;
    }
    out
}

impl Tokens {
    pub fn read(model: &Path) -> Result<Tokens, String> {
        let path = model.join("tokenizer.json");
        let failed = |e: String| format!("{}: {e}", path.display());
        let text = std::fs::read_to_string(&path).map_err(|e| failed(e.to_string()))?;
        let all: Value = serde_json::from_str(&text).map_err(|e| failed(e.to_string()))?;
        let mut ids = HashMap::new();
        for (text, id) in all["model"]["vocab"].as_object().ok_or_else(|| failed("no vocabulary".into()))? {
            ids.insert(text.clone(), id.as_u64().unwrap_or(0) as usize);
        }
        let mut pairs = HashMap::new();
        for (rank, m) in all["model"]["merges"].as_array().into_iter().flatten().enumerate() {
            let (a, b) = match m {
                Value::String(s) => s.split_once(' '),
                m => m[0].as_str().zip(m[1].as_str()),
            }
            .ok_or_else(|| failed("a pair of the vocabulary is not two texts".into()))?;
            if let (Some(&x), Some(&y), Some(&z)) = (ids.get(a), ids.get(b), ids.get(&format!("{a}{b}"))) {
                pairs.entry((x, y)).or_insert((rank, z));
            }
        }
        for t in all["added_tokens"].as_array().into_iter().flatten() {
            ids.insert(t["content"].as_str().unwrap_or("").to_owned(), t["id"].as_u64().unwrap_or(0) as usize);
        }
        let texts = ids.iter().map(|(t, i)| (*i, t.clone())).collect();
        let mut t = Tokens { ids, texts, pairs, end: 0, moments: 0, language: String::new(), start: Vec::new() };
        t.end = t.id("<|endoftext|>")?;
        t.moments = t.id("<|notimestamps|>")? + 1;
        Ok(t)
    }

    fn id(&self, text: &str) -> Result<usize, String> {
        self.ids.get(text).copied().ok_or_else(|| format!("the speech model has no {text}"))
    }

    /// Listen for this language ("en").
    pub fn listen_for(&mut self, language: &str) -> Result<(), String> {
        self.start = vec![self.id("<|startoftranscript|>")?, self.id(&format!("<|{language}|>"))?, self.id("<|transcribe|>")?];
        language.clone_into(&mut self.language);
        Ok(())
    }

    pub fn encode(&self, text: &str) -> Vec<usize> {
        let mut out = Vec::new();
        for word in split(text) {
            let mut parts: Vec<usize> = word.bytes().filter_map(|b| self.ids.get(SIGNS[b as usize].encode_utf8(&mut [0; 4]) as &str).copied()).collect();
            // the pair joined earliest first, the leftmost of equal ones
            while let Some((_, i, id)) = parts.windows(2).enumerate().filter_map(|(i, w)| self.pairs.get(&(w[0], w[1])).map(|p| (p.0, i, p.1))).min() {
                parts.splice(i..i + 2, [id]);
            }
            out.extend(parts);
        }
        out
    }

    /// The text of tokens; those that are no text say nothing. A sign cut in the middle is shown as \u{fffd}.
    pub fn decode(&self, ids: &[usize]) -> String {
        let mut bytes = Vec::new();
        for text in ids.iter().filter(|i| **i < self.end).filter_map(|i| self.texts.get(i)) {
            match text.chars().map(|c| BYTES.get(&c).copied()).collect::<Option<Vec<u8>>>() {
                Some(b) => bytes.extend(b),
                None => bytes.extend(text.bytes()),
            }
        }
        String::from_utf8_lossy(&bytes).into_owned()
    }

    /// The tokens never listened for: signs for music and speakers ("♪♪♪", "[DAVID]"), and those that are no text.
    pub fn suppressed(&self) -> Result<Vec<i32>, String> {
        const SINGLE: &str = "\"#()*+/:;<=>@[\\]^_`{|}~「」『』";
        const SEVERAL: &str = "<< >> <<< >>> -- --- -( -[ (' (\" (( )) ((( ))) [[ ]] {{ }} ♪♪ ♪♪♪";
        const MUSIC: &str = "♩♪♫♬♭♮♯";
        let mut out = BTreeSet::from([self.encode(" -")[0], self.encode(" '")[0]]); // allowed between words, not to begin one
        let signs = SINGLE.chars().map(String::from).chain(SEVERAL.split(' ').map(str::to_owned));
        for (sign, music) in signs.map(|s| (s, false)).chain(MUSIC.chars().map(|c| (c.to_string(), true))) {
            for ids in [self.encode(&sign), self.encode(&format!(" {sign}"))] {
                if ids.len() == 1 || music {
                    out.insert(ids[0]);
                }
            }
        }
        for t in ["<|transcribe|>", "<|translate|>", "<|startoftranscript|>", "<|startofprev|>", "<|startoflm|>"] {
            out.insert(self.id(t)?);
        }
        out.insert(self.id("<|nospeech|>").or_else(|_| self.id("<|nocaptions|>"))?);
        Ok(out.into_iter().map(|t| t as i32).collect())
    }

    /// Text tokens (and the end's after them) as words.
    pub fn words(&self, ids: &[usize]) -> Vec<Word> {
        let pieces = self.whole_signs(ids);
        if ["zh", "ja", "th", "lo", "my", "yue"].contains(&self.language.as_str()) {
            return pieces; // languages without spaces between words
        }
        let mut out: Vec<Word> = Vec::new();
        for (text, ids) in pieces {
            let alone = ids[0] >= self.end || text.starts_with(' ') || PUNCTUATION.contains(py::strip(&text));
            match out.last_mut() {
                Some(word) if !alone => {
                    word.0 += &text;
                    word.1.extend(ids);
                }
                _ => out.push((text, ids)),
            }
        }
        out
    }

    /// Tokens put together until they are whole signs.
    fn whole_signs(&self, ids: &[usize]) -> Vec<Word> {
        let whole: Vec<char> = self.decode(ids).chars().collect();
        let (mut out, mut held, mut at) = (Vec::new(), Vec::new(), 0);
        for &id in ids {
            held.push(id);
            let text = self.decode(&held);
            let cut = text.chars().position(|c| c == '\u{fffd}').map(|i| at + i);
            if cut.is_none_or(|i| whole.get(i) == Some(&'\u{fffd}')) {
                at += text.chars().count();
                out.push((text, std::mem::take(&mut held)));
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_split_as_gpt2_splits_them() {
        assert_eq!(split(" Don't stop  now\n\n"), [" Don", "'t", " stop", " ", " now", "\n\n"]);
        assert_eq!(split("Hey-ya! 42nd  "), ["Hey", "-", "ya", "!", " 42", "nd", "  "]);
        assert_eq!(split("   a"), ["  ", " a"]);
        assert!(split("").is_empty());
    }

    #[test]
    fn every_byte_has_its_own_sign() {
        assert_eq!(BYTES.len(), 256);
        assert_eq!((SIGNS[b' ' as usize], SIGNS[b'a' as usize], SIGNS[b'\n' as usize]), ('\u{120}', 'a', '\u{10a}'));
    }
}
