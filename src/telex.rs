//! One word being typed, rebuilt after every key.
//!
//! `tests/windows-telex.tsv` holds what the Windows keyboard makes of a few hundred key
//! sequences; this has to agree with all of them.

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mark {
    None,
    Hat,
    Breve,
    Horn,
    Bar,
}

#[derive(Clone, Copy)]
struct Letter {
    /// Lower-case ASCII, without its mark.
    base: char,
    mark: Mark,
    upper: bool,
    /// A `ư` that came from a lone `w`, so undoing it gives back `w` and not `uw`.
    from_w: bool,
}

impl Letter {
    fn plain(&self) -> char {
        match (self.base, self.mark) {
            ('a', Mark::Hat) => 'â',
            ('a', Mark::Breve) => 'ă',
            ('e', Mark::Hat) => 'ê',
            ('o', Mark::Hat) => 'ô',
            ('o', Mark::Horn) => 'ơ',
            ('u', Mark::Horn) => 'ư',
            ('d', Mark::Bar) => 'đ',
            (base, _) => base,
        }
    }
}

/// Where the parts of a syllable are, as ranges of letters.
struct Syllable {
    vowels: std::ops::Range<usize>,
}

const INITIALS: &[&str] = &[
    "", "b", "c", "ch", "d", "đ", "g", "gh", "gi", "h", "k", "kh", "l", "m", "n", "ng", "ngh",
    "nh", "p", "ph", "q", "qu", "r", "s", "t", "th", "tr", "v", "x",
];

/// Vowels that a final consonant may follow.
const OPEN: &[&str] = &[
    "a", "ă", "â", "e", "ê", "i", "o", "ô", "ơ", "u", "ư", "y", "oa", "oă", "oe", "oo", "ie", "iê",
    "ye", "yê", "ua", "uâ", "ue", "uê", "uo", "uô", "uơ", "ưo", "ươ", "uy", "uye", "uyê",
];

/// Vowels that end the syllable.
const CLOSED: &[&str] = &[
    "ai", "ao", "au", "ay", "âu", "ây", "eo", "eu", "êu", "ia", "iu", "oi", "ôi", "ơi", "ui", "ưa",
    "ưi", "ưu", "oai", "oay", "oao", "oeo", "uay", "uây", "uya", "uyu", "ieu", "iêu", "yeu", "yêu",
    "uoi", "uôi", "ươi", "uou", "uơu", "ươu", // On the way to "ươi" and "ươu".
    "uơi", "ưoi", "ưou",
];

const FINALS: &[&str] = &["", "c", "ch", "m", "n", "ng", "nh", "p", "t"];

fn is_vowel(c: char) -> bool {
    matches!(c, 'a' | 'e' | 'i' | 'o' | 'u' | 'y')
}

/// The word under the caret: what was typed and how it reads.
#[derive(Default)]
pub struct Word {
    letters: Vec<Letter>,
    /// The tone key and the letter that carries it.
    tone: Option<(char, usize)>,
    /// A mark was taken back by typing its key again, so further ones are plain letters.
    marks_off: bool,
}

impl Word {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn is_empty(&self) -> bool {
        self.letters.is_empty()
    }

    /// Adds an ASCII letter.
    pub fn push(&mut self, key: char) {
        let lower = key.to_ascii_lowercase();
        let upper = key.is_ascii_uppercase();
        let used = match lower {
            's' | 'f' | 'r' | 'x' | 'j' | 'z' => self.tone_key(lower),
            'a' | 'e' | 'o' => self.hat_key(lower),
            'w' => self.horn_key(upper),
            'd' => self.bar_key(),
            _ => false,
        };
        if !used {
            self.letters.push(Letter {
                base: lower,
                mark: Mark::None,
                upper,
                from_w: false,
            });
        }
        self.join_uo();
        self.place_tone();
    }

    /// Takes the last letter away, with its marks.
    pub fn pop(&mut self) {
        self.letters.pop();
        if self.tone.is_some_and(|(_, at)| at >= self.letters.len()) {
            self.tone = None;
        }
        if self.letters.is_empty() {
            self.clear();
        }
        self.place_tone();
    }

    pub fn text(&self) -> String {
        let mut text = String::new();
        for (index, letter) in self.letters.iter().enumerate() {
            let tone = self
                .tone
                .filter(|&(_, at)| at == index)
                .map(|(tone, _)| tone);
            let c = with_tone(letter.plain(), tone);
            if letter.upper {
                text.extend(c.to_uppercase());
            } else {
                text.push(c);
            }
        }
        text
    }

    /// `None` when the letters cannot be a Vietnamese syllable.
    fn syllable(&self) -> Option<Syllable> {
        let plain: Vec<char> = self.letters.iter().map(Letter::plain).collect();
        let vowel = |index: usize| self.letters.get(index).is_some_and(|l| is_vowel(l.base));
        let mut start = (0..plain.len()).find(|&i| vowel(i)).unwrap_or(plain.len());
        // The u of "qu" always, and the i of "gi" before another vowel, belong to the initial.
        let first = |c: char| start == 1 && plain[0] == c;
        if (first('q') && plain.get(1) == Some(&'u'))
            || (first('g') && plain.get(1) == Some(&'i') && vowel(2))
        {
            start = 2;
        }
        let end = (start..plain.len())
            .find(|&i| !vowel(i))
            .unwrap_or(plain.len());
        let text = |range: std::ops::Range<usize>| plain[range].iter().collect::<String>();
        let (initial, vowels, last) = (text(0..start), text(start..end), text(end..plain.len()));
        let rhyme = if vowels.is_empty() {
            last.is_empty()
        } else if last.is_empty() {
            OPEN.contains(&&*vowels) || CLOSED.contains(&&*vowels)
        } else {
            OPEN.contains(&&*vowels) && FINALS.contains(&&*last)
        };
        (rhyme && INITIALS.contains(&&*initial)).then_some(Syllable { vowels: start..end })
    }

    fn tone_key(&mut self, key: char) -> bool {
        if self.syllable().is_none_or(|s| s.vowels.is_empty()) {
            return false;
        }
        match self.tone {
            Some(_) if key == 'z' => self.tone = None,
            None if key == 'z' => return false,
            Some((tone, _)) if tone == key => {
                self.tone = None;
                return false;
            }
            // place_tone finds the letter.
            _ => self.tone = Some((key, 0)),
        }
        true
    }

    fn hat_key(&mut self, key: char) -> bool {
        let Some(syllable) = self.syllable().filter(|_| !self.marks_off) else {
            return false;
        };
        let Some(at) = syllable
            .vowels
            .clone()
            .rev()
            .find(|&i| self.letters[i].base == key)
        else {
            return false;
        };
        let before = self.letters.clone();
        if before[at].mark == Mark::Hat {
            self.letters[at].mark = Mark::None;
            self.marks_off = true;
            return false;
        }
        self.letters[at].mark = Mark::Hat;
        // "uơ" and "ươ" both become "uô".
        if key == 'o' && at > syllable.vowels.start && self.letters[at - 1].base == 'u' {
            self.letters[at - 1].mark = Mark::None;
        }
        self.keep_if_valid(before, &syllable)
    }

    fn horn_key(&mut self, upper: bool) -> bool {
        let Some(syllable) = self.syllable().filter(|_| !self.marks_off) else {
            return false;
        };
        let vowels = syllable.vowels.clone();
        if vowels.is_empty() {
            self.letters.push(Letter {
                base: 'u',
                mark: Mark::Horn,
                upper,
                from_w: true,
            });
            return true;
        }
        let before = self.letters.clone();
        let base = |i: usize| before[i].base;
        let find = |c: char| vowels.clone().find(|&i| base(i) == c);
        // The letter that takes the mark: the o of "uo", the u of "ua", else the only candidate.
        let target = match (find('u'), find('o'), find('a')) {
            (_, Some(o), None) => o,
            (Some(u), None, Some(a)) if u + 1 == a && syllable.vowels.end == self.letters.len() => {
                u
            }
            (_, _, Some(a)) => a,
            (Some(u), None, None) => u,
            _ => return false,
        };
        let mark = if base(target) == 'a' {
            Mark::Breve
        } else {
            Mark::Horn
        };
        if before[target].mark == mark {
            self.marks_off = true;
            if before[target].from_w {
                self.letters[target].base = 'w';
                self.letters[target].mark = Mark::None;
                self.letters[target].from_w = false;
                self.tone = self.tone.filter(|&(_, at)| at != target);
                return target + 1 == self.letters.len();
            }
            for i in vowels {
                self.letters[i].mark = Mark::None;
            }
            return false;
        }
        self.letters[target].mark = mark;
        // "ruou" + w is "rươu", while "huow" + u stays "huơu".
        if base(target) == 'o' && target > vowels.start && target + 1 < before.len() {
            self.letters[target - 1].mark = Mark::Horn;
        }
        self.keep_if_valid(before, &syllable)
    }

    fn bar_key(&mut self) -> bool {
        if self.marks_off || self.syllable().is_none() {
            return false;
        }
        match self.letters.first_mut() {
            Some(first) if first.base == 'd' && first.mark == Mark::Bar => {
                first.mark = Mark::None;
                self.marks_off = true;
                false
            }
            Some(first) if first.base == 'd' => {
                first.mark = Mark::Bar;
                true
            }
            _ => false,
        }
    }

    /// Puts the letters back when the new mark does not make a syllable.
    fn keep_if_valid(&mut self, before: Vec<Letter>, syllable: &Syllable) -> bool {
        let last: String = self.letters[syllable.vowels.end..]
            .iter()
            .map(|l| l.base)
            .collect();
        // "ach" and "anh" exist, "âch" and "ănh" do not.
        let narrow = matches!(&*last, "ch" | "nh")
            && self.letters[syllable.vowels.clone()]
                .iter()
                .any(|l| l.base != 'e' && l.mark != Mark::None);
        if self.syllable().is_none() || narrow {
            self.letters = before;
            return false;
        }
        true
    }

    /// "uơ" stays as it is in "thuở" and turns into "ươ" once more letters follow; "ưo" does too.
    fn join_uo(&mut self) {
        let Some(vowels) = self.syllable().map(|s| s.vowels) else {
            return;
        };
        if vowels.len() < 2 || vowels.start + 2 >= self.letters.len() {
            return;
        }
        let (u, o) = (vowels.start, vowels.start + 1);
        if self.letters[u].base != 'u' || self.letters[o].base != 'o' {
            return;
        }
        let horns = (
            self.letters[u].mark == Mark::Horn,
            self.letters[o].mark == Mark::Horn,
        );
        // The Windows keyboard leaves "uơu" alone when the u comes last.
        let ends_in_u = self.letters[o + 1].base == 'u';
        if horns == (true, false) || (horns == (false, true) && !ends_in_u) {
            self.letters[u].mark = Mark::Horn;
            self.letters[o].mark = Mark::Horn;
        }
    }

    /// Moves the tone to the vowel that carries it. A word that stopped being Vietnamese keeps it
    /// where it was.
    fn place_tone(&mut self) {
        let (Some((tone, _)), Some(syllable)) = (self.tone, self.syllable()) else {
            return;
        };
        let vowels = syllable.vowels;
        if vowels.is_empty() {
            return;
        }
        let marked = vowels
            .clone()
            .rev()
            .find(|&i| self.letters[i].mark != Mark::None);
        let pair: String = self.letters[vowels.clone()]
            .iter()
            .map(|l| l.base)
            .collect();
        let at = if let Some(marked) = marked {
            marked
        } else if vowels.end < self.letters.len()
            || matches!(&*pair, "ue" | "uo" | "ie" | "ye" | "uye")
        {
            vowels.end - 1
        } else if vowels.len() == 3 {
            vowels.start + 1
        } else {
            vowels.start
        };
        self.tone = Some((tone, at));
    }
}

fn with_tone(c: char, tone: Option<char>) -> char {
    let Some(column) = tone.and_then(|tone| "sfrxj".find(tone)) else {
        return c;
    };
    let row = match c {
        'a' => "áàảãạ",
        'ă' => "ắằẳẵặ",
        'â' => "ấầẩẫậ",
        'e' => "éèẻẽẹ",
        'ê' => "ếềểễệ",
        'i' => "íìỉĩị",
        'o' => "óòỏõọ",
        'ô' => "ốồổỗộ",
        'ơ' => "ớờởỡợ",
        'u' => "úùủũụ",
        'ư' => "ứừửữự",
        'y' => "ýỳỷỹỵ",
        _ => return c,
    };
    row.chars().nth(column).unwrap_or(c)
}
