//! Compares the engine with what the Windows keyboard produced for the same keys.

use vietnamese_fix::Word;

#[test]
fn agrees_with_the_windows_keyboard() {
    let mut wrong = Vec::new();
    for line in include_str!("windows-telex.tsv").lines() {
        let (keys, windows) = line.split_once('\t').expect("keys, tab, text");
        let mut word = Word::default();
        for key in keys.chars() {
            // `<` stands for Backspace.
            if key == '<' {
                word.pop()
            } else {
                word.push(key)
            }
        }
        if word.text() != windows {
            wrong.push(format!("{keys}: {} instead of {windows}", word.text()));
        }
    }
    assert!(
        wrong.is_empty(),
        "{} differ\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}
